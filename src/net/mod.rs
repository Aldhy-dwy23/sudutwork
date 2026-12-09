mod ifaces;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::config::AdapterSelection;
use crate::error::Result;
use crate::metrics::{AdapterInfo, MetricsEngine, NetworkSnapshot};
use crate::storage::{DateKey, UsageStore};

use ifaces::{CachedTarget, query_fast_octets, query_interfaces, resolve_target};

pub const WM_APP_NET_UPDATE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;

/// Full interface enumeration interval; between refreshes we use zero-alloc `GetIfEntry2` on stack.
const FULL_ENUM_INTERVAL_TICKS: u32 = 15;

/// Safe 64-bit octet delta calculation handling adapter counter resets gracefully.
pub fn compute_rate_delta(
    prev_in: u64,
    prev_out: u64,
    curr_in: u64,
    curr_out: u64,
    elapsed_secs: f64,
) -> (f64, f64, u64, u64) {
    if elapsed_secs <= 0.05 || curr_in < prev_in || curr_out < prev_out {
        return (0.0, 0.0, 0, 0);
    }
    let rx_delta = curr_in - prev_in;
    let tx_delta = curr_out - prev_out;
    (
        rx_delta as f64 / elapsed_secs,
        tx_delta as f64 / elapsed_secs,
        rx_delta,
        tx_delta,
    )
}

pub struct NetMonitorHandle {
    pub snapshot: Arc<Mutex<NetworkSnapshot>>,
    usage_store: Arc<Mutex<UsageStore>>,
    adapter_sel: Arc<Mutex<AdapterSelection>>,
    poll_interval_ms: Arc<AtomicU64>,
    reset_flag: Arc<AtomicBool>,
    refresh_flag: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
    target_hwnd: Arc<AtomicIsize>,
    flyout_hwnd: Arc<AtomicIsize>,
}

impl NetMonitorHandle {
    pub fn start(initial_adapter: AdapterSelection, poll_ms: u64) -> Self {
        let initial_store = UsageStore::load();
        let init_snap = NetworkSnapshot {
            usage: initial_store.summary(DateKey::today()),
            ..NetworkSnapshot::default()
        };

        let snapshot = Arc::new(Mutex::new(init_snap));
        let usage_store = Arc::new(Mutex::new(initial_store));
        let adapter_sel = Arc::new(Mutex::new(initial_adapter));
        let poll_interval_ms = Arc::new(AtomicU64::new(poll_ms.clamp(250, 5000)));
        let reset_flag = Arc::new(AtomicBool::new(false));
        let refresh_flag = Arc::new(AtomicBool::new(true));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let target_hwnd = Arc::new(AtomicIsize::new(0));
        let flyout_hwnd = Arc::new(AtomicIsize::new(0));

        let snap_bg = Arc::clone(&snapshot);
        let store_bg = Arc::clone(&usage_store);
        let sel_bg = Arc::clone(&adapter_sel);
        let poll_bg = Arc::clone(&poll_interval_ms);
        let reset_bg = Arc::clone(&reset_flag);
        let refresh_bg = Arc::clone(&refresh_flag);
        let stop_bg = Arc::clone(&stop_flag);
        let bar_bg = Arc::clone(&target_hwnd);
        let fly_bg = Arc::clone(&flyout_hwnd);

        thread::Builder::new()
            .name("sudutwork-net".to_string())
            .spawn(move || {
                run_sampler_loop(
                    snap_bg, store_bg, sel_bg, poll_bg, reset_bg, refresh_bg, stop_bg, bar_bg,
                    fly_bg,
                );
            })
            .ok();

        Self {
            snapshot,
            usage_store,
            adapter_sel,
            poll_interval_ms,
            reset_flag,
            refresh_flag,
            stop_flag,
            target_hwnd,
            flyout_hwnd,
        }
    }

    pub fn set_notify_hwnds(&self, bar: HWND, flyout: HWND) {
        self.target_hwnd.store(bar.0 as isize, Ordering::SeqCst);
        self.flyout_hwnd.store(flyout.0 as isize, Ordering::SeqCst);
    }

    pub fn set_adapter(&self, sel: AdapterSelection) {
        if let Ok(mut guard) = self.adapter_sel.lock() {
            *guard = sel;
        }
        self.refresh_flag.store(true, Ordering::SeqCst);
    }

    pub fn set_poll_interval_ms(&self, ms: u64) {
        self.poll_interval_ms
            .store(ms.clamp(250, 5000), Ordering::SeqCst);
    }

    pub fn flush_usage(&self) {
        if let Ok(mut store) = self.usage_store.lock() {
            let _ = store.flush_if_dirty();
        }
    }

    pub fn export_usage_csv(&self) -> Result<PathBuf> {
        if let Ok(mut store) = self.usage_store.lock() {
            let _ = store.flush_if_dirty();
            return store.export_csv_to_desktop();
        }
        Err(crate::error::AppError::Io(std::io::Error::other(
            "Usage store lock unavailable",
        )))
    }

    pub fn request_session_reset(&self) {
        self.reset_flag.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.flush_usage();
    }
}

#[allow(clippy::too_many_arguments)]
fn run_sampler_loop(
    snapshot: Arc<Mutex<NetworkSnapshot>>,
    usage_store: Arc<Mutex<UsageStore>>,
    adapter_sel: Arc<Mutex<AdapterSelection>>,
    poll_interval_ms: Arc<AtomicU64>,
    reset_flag: Arc<AtomicBool>,
    refresh_flag: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
    bar_hwnd: Arc<AtomicIsize>,
    flyout_hwnd: Arc<AtomicIsize>,
) {
    let mut engine = MetricsEngine::default();
    let mut prev: Option<(String, u64, u64, Instant)> = None;
    let mut cached: Option<CachedTarget> = None;
    let mut ticks_since_enum: u32 = FULL_ENUM_INTERVAL_TICKS;
    let mut last_flush = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        let now = Instant::now();
        if reset_flag.swap(false, Ordering::SeqCst) {
            engine.reset_session();
        }

        let sel = adapter_sel
            .lock()
            .map(|g| g.clone())
            .unwrap_or(AdapterSelection::Auto);

        let force_enum = refresh_flag.swap(false, Ordering::SeqCst)
            || ticks_since_enum >= FULL_ENUM_INTERVAL_TICKS
            || cached
                .as_ref()
                .is_none_or(|c| c.selection != sel || c.luids.is_empty());

        let mut updated_adapters: Option<Vec<AdapterInfo>> = None;
        let (is_online, curr_rx, curr_tx) = if !force_enum
            && let Some(target) = &cached
            && let Some((up, rx, tx)) = query_fast_octets(&target.luids)
            && up
        {
            ticks_since_enum += 1;
            (true, rx, tx)
        } else {
            // Full enumeration (only on startup, adapter change, disconnect, or every 15s)
            ticks_since_enum = 0;
            let raw = query_interfaces();
            let (target, online, rx, tx) = resolve_target(&raw, &sel);
            let mut adapters: Vec<AdapterInfo> = raw
                .iter()
                .map(|i| AdapterInfo {
                    name: i.alias.clone(),
                    description: i.description.clone(),
                    is_up: i.is_up,
                    link_speed_mbps: i.link_speed_mbps,
                })
                .collect();
            adapters.sort_by(|a, b| b.is_up.cmp(&a.is_up).then_with(|| a.name.cmp(&b.name)));
            updated_adapters = Some(adapters);
            cached = Some(target);
            (online, rx, tx)
        };

        let (track_key, active_name) = match &cached {
            Some(c) => (c.track_key.as_str(), c.active_name.as_str()),
            None => ("__OFFLINE__", "Offline"),
        };

        let (dl_bps, ul_bps, rx_delta, tx_delta) = match &prev {
            Some((prev_key, p_rx, p_tx, p_time)) if prev_key == track_key => {
                let dt = now.duration_since(*p_time).as_secs_f64();
                compute_rate_delta(*p_rx, *p_tx, curr_rx, curr_tx, dt)
            }
            _ => (0.0, 0.0, 0, 0),
        };
        if let Some((prev_key, p_rx, p_tx, p_time)) = &mut prev
            && prev_key == track_key
        {
            *p_rx = curr_rx;
            *p_tx = curr_tx;
            *p_time = now;
        } else {
            prev = Some((track_key.to_string(), curr_rx, curr_tx, now));
        }

        engine.push(dl_bps, ul_bps, rx_delta, tx_delta);

        // Accumulate into persistent daily/monthly store and flush every 60s
        let usage_summary = if let Ok(mut store) = usage_store.lock() {
            let today = DateKey::today();
            store.add_delta(today, rx_delta, tx_delta);
            if last_flush.elapsed() >= Duration::from_secs(60) {
                let _ = store.flush_if_dirty();
                last_flush = Instant::now();
            }
            Some(store.summary(today))
        } else {
            None
        };

        // Update snapshot strictly in-place (zero String/Vec allocation on fast-path ticks)
        if let Ok(mut guard) = snapshot.lock() {
            guard.download_bps = dl_bps.max(0.0);
            guard.upload_bps = ul_bps.max(0.0);
            let snap_nums =
                engine.to_snapshot(dl_bps, ul_bps, String::new(), is_online, Vec::new());
            guard.peak_download_bps = snap_nums.peak_download_bps;
            guard.peak_upload_bps = snap_nums.peak_upload_bps;
            guard.session_rx_bytes = snap_nums.session_rx_bytes;
            guard.session_tx_bytes = snap_nums.session_tx_bytes;
            guard.graph_scale_bps = snap_nums.graph_scale_bps;
            guard.is_online = is_online;
            guard.history = snap_nums.history;
            if let Some(u) = usage_summary {
                guard.usage = u;
            }
            if guard.active_adapter_name != active_name {
                guard.active_adapter_name.clear();
                guard.active_adapter_name.push_str(active_name);
            }
            if let Some(adapters) = updated_adapters
                && guard.adapters != adapters
            {
                guard.adapters = adapters;
            }
        }

        let bar_raw = bar_hwnd.load(Ordering::Relaxed);
        if bar_raw != 0 {
            // SAFETY: Posting custom WM_APP message to a valid window handle on the UI thread.
            unsafe {
                let _ = PostMessageW(
                    HWND(bar_raw as *mut _),
                    WM_APP_NET_UPDATE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
        let fly_raw = flyout_hwnd.load(Ordering::Relaxed);
        if fly_raw != 0 {
            // SAFETY: Posting custom WM_APP message to a valid window handle on the UI thread.
            unsafe {
                let _ = PostMessageW(
                    HWND(fly_raw as *mut _),
                    WM_APP_NET_UPDATE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }

        let interval = poll_interval_ms.load(Ordering::Relaxed);
        let target_end = now + Duration::from_millis(interval);
        while !stop_flag.load(Ordering::Relaxed) && Instant::now() < target_end {
            let remaining = target_end.saturating_duration_since(Instant::now());
            thread::sleep(remaining.min(Duration::from_millis(100)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_handles_normal_and_counter_reset() {
        let (dl, ul, rxd, txd) = compute_rate_delta(1000, 500, 3000, 1500, 2.0);
        assert!((dl - 1000.0).abs() < 1e-6);
        assert!((ul - 500.0).abs() < 1e-6);
        assert_eq!(rxd, 2000);
        assert_eq!(txd, 1000);

        let (dl2, ul2, rxd2, txd2) = compute_rate_delta(5000, 5000, 100, 200, 1.0);
        assert_eq!(dl2, 0.0);
        assert_eq!(ul2, 0.0);
        assert_eq!(rxd2, 0);
        assert_eq!(txd2, 0);
    }
}
