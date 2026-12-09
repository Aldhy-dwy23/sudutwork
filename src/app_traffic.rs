use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, CloseTrace, ControlTraceW, EVENT_CONTROL_CODE_ENABLE_PROVIDER,
    EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW, EVENT_TRACE_LOGFILEW_0,
    EVENT_TRACE_LOGFILEW_1, EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE, EnableTraceEx2,
    OpenTraceW, PROCESS_TRACE_MODE_EVENT_RECORD, PROCESS_TRACE_MODE_REAL_TIME,
    PROCESSTRACE_HANDLE, ProcessTrace, StartTraceW, TRACE_LEVEL_INFORMATION,
    WNODE_FLAG_TRACED_GUID,
};
use windows::core::{GUID, PCWSTR, PWSTR, w};

use crate::connections::{AppConnSummary, query_top_active_apps, snapshot_pid_names};

/// Official Windows provider `Microsoft-Windows-Kernel-Network` ({7DD42A49-5329-4832-8DFD-43D979153A88}).
const KERNEL_NETWORK_GUID: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
/// Enable both IPv4 (0x10) and IPv6 (0x20) network traffic events.
const KERNEL_NETWORK_KEYWORDS: u64 = 0x30;
const SESSION_NAME: PCWSTR = w!("SudutWorkNetTrace");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetDirection {
    Download,
    Upload,
}

/// Parses `Microsoft-Windows-Kernel-Network` TCP/UDP IPv4 & IPv6 send/recv binary payload.
/// First 8 bytes of `UserData` are guaranteed `(pid: u32, size: u32)` little-endian.
pub fn parse_kernel_network_event(
    event_id: u16,
    user_data: &[u8],
) -> Option<(u32, u64, NetDirection)> {
    let dir = match event_id {
        10 | 26 | 42 | 58 => NetDirection::Upload,
        11 | 27 | 43 | 59 => NetDirection::Download,
        _ => return None,
    };
    if user_data.len() < 8 {
        return None;
    }
    let pid = u32::from_le_bytes([user_data[0], user_data[1], user_data[2], user_data[3]]);
    let size = u32::from_le_bytes([user_data[4], user_data[5], user_data[6], user_data[7]]) as u64;
    if size == 0 {
        return None;
    }
    Some((pid, size, dir))
}

struct TraceAccum {
    /// PID -> (rx_bytes, tx_bytes) accumulated since last UI sample.
    bytes_by_pid: Mutex<HashMap<u32, (u64, u64)>>,
}

unsafe extern "system" fn etw_event_callback(record: *mut EVENT_RECORD) {
    if record.is_null() {
        return;
    }
    // SAFETY: Valid ETW `EVENT_RECORD` pointer delivered by `ProcessTrace` while `TraceAccum` is alive.
    unsafe {
        let rec = &*record;
        if rec.UserContext.is_null() || rec.UserData.is_null() || rec.UserDataLength < 8 {
            return;
        }
        let event_id = rec.EventHeader.EventDescriptor.Id;
        let payload = std::slice::from_raw_parts(
            rec.UserData as *const u8,
            rec.UserDataLength as usize,
        );
        let Some((raw_pid, size, dir)) = parse_kernel_network_event(event_id, payload) else {
            return;
        };
        let pid = if raw_pid != 0 {
            raw_pid
        } else if rec.EventHeader.ProcessId != u32::MAX {
            rec.EventHeader.ProcessId
        } else {
            4
        };
        let accum = &*(rec.UserContext as *const TraceAccum);
        if let Ok(mut map) = accum.bytes_by_pid.lock() {
            let entry = map.entry(pid).or_insert((0, 0));
            match dir {
                NetDirection::Download => entry.0 = entry.0.saturating_add(size),
                NetDirection::Upload => entry.1 = entry.1.saturating_add(size),
            }
        }
    }
}

fn alloc_trace_properties() -> Vec<u8> {
    let props_sz = std::mem::size_of::<EVENT_TRACE_PROPERTIES>();
    let total_sz = props_sz + 256;
    let mut buf = vec![0u8; total_sz];
    // SAFETY: Buffer is zeroed and large enough for `EVENT_TRACE_PROPERTIES` + wide session name.
    unsafe {
        let p = &mut *(buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES);
        p.Wnode.BufferSize = total_sz as u32;
        p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        p.Wnode.ClientContext = 1; // QPC timestamps
        p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        p.BufferSize = 32; // compact 32 KB buffers
        p.MinimumBuffers = 2;
        p.MaximumBuffers = 8;
        p.FlushTimer = 1; // 1-second realtime flush
        p.LoggerNameOffset = props_sz as u32;
    }
    buf
}

fn stop_named_session() {
    let mut buf = alloc_trace_properties();
    // SAFETY: Stops any existing `"SudutWorkNetTrace"` session cleanly.
    unsafe {
        let _ = ControlTraceW(
            CONTROLTRACE_HANDLE { Value: 0 },
            SESSION_NAME,
            buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

/// On-demand real-time ETW per-application traffic monitor (TCP + UDP, IPv4 + IPv6).
/// Only runs while the History tab is open; automatically falls back when non-Admin.
pub struct AppTrafficMonitor {
    session_handle: CONTROLTRACE_HANDLE,
    accum: Arc<TraceAccum>,
    worker: Option<JoinHandle<()>>,
    last_sample: Instant,
    smoothed: HashMap<String, (f64, f64)>,
}

impl AppTrafficMonitor {
    /// Attempts to start a real-time `Microsoft-Windows-Kernel-Network` ETW session.
    /// Returns `None` cleanly (no error popup) if running without Administrator/service rights.
    pub fn try_start() -> Option<Self> {
        stop_named_session();
        let mut props_buf = alloc_trace_properties();
        let mut session_handle = CONTROLTRACE_HANDLE { Value: 0 };

        // SAFETY: Valid `EVENT_TRACE_PROPERTIES` buffer and null-terminated UTF-16 session name.
        let r_start = unsafe {
            StartTraceW(
                &mut session_handle,
                SESSION_NAME,
                props_buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            )
        };
        if r_start != ERROR_SUCCESS {
            return None;
        }

        // SAFETY: Enabling `Microsoft-Windows-Kernel-Network` on our active session handle.
        let r_enable = unsafe {
            EnableTraceEx2(
                session_handle,
                &KERNEL_NETWORK_GUID,
                EVENT_CONTROL_CODE_ENABLE_PROVIDER.0,
                TRACE_LEVEL_INFORMATION as u8,
                KERNEL_NETWORK_KEYWORDS,
                0,
                0,
                None,
            )
        };
        if r_enable != ERROR_SUCCESS {
            stop_named_session();
            return None;
        }

        let accum = Arc::new(TraceAccum {
            bytes_by_pid: Mutex::new(HashMap::new()),
        });
        let accum_bg = Arc::clone(&accum);

        let worker = thread::Builder::new()
            .name("sudutwork-etw".to_string())
            .spawn(move || run_etw_consumer(accum_bg))
            .ok()?;

        Some(Self {
            session_handle,
            accum,
            worker: Some(worker),
            last_sample: Instant::now(),
            smoothed: HashMap::new(),
        })
    }

    /// Samples current per-app Download/Upload speeds merged with active TCP/UDP connections.
    pub fn sample_top_apps(&mut self, limit: usize) -> Vec<AppConnSummary> {
        let now = Instant::now();
        let dt = now.duration_since(self.last_sample).as_secs_f64().max(0.25);
        self.last_sample = now;

        let raw_pid_bytes = if let Ok(mut map) = self.accum.bytes_by_pid.lock() {
            std::mem::take(&mut *map)
        } else {
            HashMap::new()
        };

        let pid_names = snapshot_pid_names();
        let mut raw_by_name: HashMap<String, (f64, f64)> = HashMap::new();
        for (pid, (rx, tx)) in raw_pid_bytes {
            let name = pid_names
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| format!("PID {pid}"));
            let e = raw_by_name.entry(name).or_insert((0.0, 0.0));
            e.0 += rx as f64 / dt;
            e.1 += tx as f64 / dt;
        }

        // Decay previous rates and blend new rates smoothly
        let mut next_smoothed: HashMap<String, (f64, f64)> = HashMap::new();
        for (name, (prev_dl, prev_ul)) in &self.smoothed {
            let (cur_dl, cur_ul) = raw_by_name.remove(name).unwrap_or((0.0, 0.0));
            let dl = prev_dl * 0.30 + cur_dl * 0.70;
            let ul = prev_ul * 0.30 + cur_ul * 0.70;
            if dl >= 64.0 || ul >= 64.0 {
                next_smoothed.insert(name.clone(), (dl, ul));
            }
        }
        for (name, (cur_dl, cur_ul)) in raw_by_name {
            if cur_dl >= 64.0 || cur_ul >= 64.0 {
                next_smoothed.insert(name, (cur_dl, cur_ul));
            }
        }
        self.smoothed = next_smoothed;

        let conns = query_top_active_apps(limit.max(12));
        merge_speeds_and_conns(&self.smoothed, conns, limit)
    }
}

impl Drop for AppTrafficMonitor {
    fn drop(&mut self) {
        let mut buf = alloc_trace_properties();
        // SAFETY: Stopping session unblocks `ProcessTrace` on the background thread cleanly.
        unsafe {
            let _ = ControlTraceW(
                self.session_handle,
                SESSION_NAME,
                buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
                EVENT_TRACE_CONTROL_STOP,
            );
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn run_etw_consumer(accum: Arc<TraceAccum>) {
    let mut name_w: Vec<u16> = "SudutWorkNetTrace\0".encode_utf16().collect();
    let ctx_ptr = Arc::as_ptr(&accum) as *mut c_void;

    let mut logfile = EVENT_TRACE_LOGFILEW {
        LoggerName: PWSTR(name_w.as_mut_ptr()),
        Anonymous1: EVENT_TRACE_LOGFILEW_0 {
            ProcessTraceMode: PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD,
        },
        Anonymous2: EVENT_TRACE_LOGFILEW_1 {
            EventRecordCallback: Some(etw_event_callback),
        },
        Context: ctx_ptr,
        ..Default::default()
    };

    // SAFETY: `logfile` and `accum` remain alive for the entire duration of `ProcessTrace`.
    unsafe {
        let trace_h: PROCESSTRACE_HANDLE = OpenTraceW(&mut logfile);
        if trace_h.Value == u64::MAX {
            return;
        }
        let handles = [trace_h];
        let _ = ProcessTrace(&handles, None, None);
        let _ = CloseTrace(trace_h);
    }
}

pub fn merge_speeds_and_conns(
    rates: &HashMap<String, (f64, f64)>,
    conns: Vec<AppConnSummary>,
    limit: usize,
) -> Vec<AppConnSummary> {
    let mut merged: HashMap<String, AppConnSummary> = HashMap::new();
    for c in conns {
        merged.insert(
            c.process_name.clone(),
            AppConnSummary {
                process_name: c.process_name,
                tcp_count: c.tcp_count,
                udp_count: c.udp_count,
                dl_bps: Some(0.0),
                ul_bps: Some(0.0),
            },
        );
    }
    for (name, &(dl, ul)) in rates {
        merged
            .entry(name.clone())
            .and_modify(|e| {
                e.dl_bps = Some(dl);
                e.ul_bps = Some(ul);
            })
            .or_insert(AppConnSummary {
                process_name: name.clone(),
                tcp_count: 0,
                udp_count: 0,
                dl_bps: Some(dl),
                ul_bps: Some(ul),
            });
    }

    let mut list: Vec<AppConnSummary> = merged.into_values().collect();
    list.sort_by(|a, b| {
        let sa = a.dl_bps.unwrap_or(0.0) + a.ul_bps.unwrap_or(0.0);
        let sb = b.dl_bps.unwrap_or(0.0) + b.ul_bps.unwrap_or(0.0);
        sb.total_cmp(&sa)
            .then_with(|| b.total().cmp(&a.total()))
            .then_with(|| a.process_name.cmp(&b.process_name))
    });
    list.truncate(limit);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tcp_and_udp_kernel_network_events() {
        let mut payload = [0u8; 16];
        payload[0..4].copy_from_slice(&4321u32.to_le_bytes());
        payload[4..8].copy_from_slice(&1460u32.to_le_bytes());

        assert_eq!(
            parse_kernel_network_event(11, &payload),
            Some((4321, 1460, NetDirection::Download))
        );
        assert_eq!(
            parse_kernel_network_event(42, &payload),
            Some((4321, 1460, NetDirection::Upload))
        );
        assert_eq!(parse_kernel_network_event(12, &payload), None);
        assert_eq!(parse_kernel_network_event(11, &[1, 2, 3]), None);
    }

    #[test]
    fn ranks_live_speed_above_idle_connections() {
        let mut rates = HashMap::new();
        rates.insert("steam.exe".to_string(), (5_000_000.0, 120_000.0));
        let conns = vec![
            AppConnSummary {
                process_name: "brave.exe".to_string(),
                tcp_count: 20,
                udp_count: 2,
                dl_bps: None,
                ul_bps: None,
            },
            AppConnSummary {
                process_name: "steam.exe".to_string(),
                tcp_count: 2,
                udp_count: 0,
                dl_bps: None,
                ul_bps: None,
            },
        ];

        let top = merge_speeds_and_conns(&rates, conns, 4);
        assert_eq!(top[0].process_name, "steam.exe");
        assert_eq!(top[0].dl_bps, Some(5_000_000.0));
        assert_eq!(top[1].process_name, "brave.exe");
    }
}
