use crate::storage::UsageSummary;

pub const HISTORY_LEN: usize = 60;

#[derive(Debug, Clone, Copy, Default)]
pub struct SpeedSample {
    pub download_bps: f64,
    pub upload_bps: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    pub name: String,
    pub description: String,
    pub is_up: bool,
    pub link_speed_mbps: u64,
}

#[derive(Debug, Clone)]
pub struct NetworkSnapshot {
    pub download_bps: f64,
    pub upload_bps: f64,
    pub peak_download_bps: f64,
    pub peak_upload_bps: f64,
    pub session_rx_bytes: u64,
    pub session_tx_bytes: u64,
    pub graph_scale_bps: f64,
    pub active_adapter_name: String,
    pub is_online: bool,
    pub adapters: Vec<AdapterInfo>,
    pub usage: UsageSummary,
    /// Chronological order: index 0 is oldest, index HISTORY_LEN-1 is newest.
    pub history: [SpeedSample; HISTORY_LEN],
}

impl Default for NetworkSnapshot {
    fn default() -> Self {
        Self {
            download_bps: 0.0,
            upload_bps: 0.0,
            peak_download_bps: 0.0,
            peak_upload_bps: 0.0,
            session_rx_bytes: 0,
            session_tx_bytes: 0,
            graph_scale_bps: 1024.0 * 1024.0, // 1.0 MB/s baseline
            active_adapter_name: "Menghubungkan...".to_string(),
            is_online: false,
            adapters: Vec::new(),
            usage: UsageSummary::default(),
            history: [SpeedSample::default(); HISTORY_LEN],
        }
    }
}

/// Fixed-capacity ring buffer with smooth exponential auto-scaling for flicker-free sparklines.
#[derive(Debug, Clone)]
pub struct MetricsEngine {
    ring: [SpeedSample; HISTORY_LEN],
    head: usize,
    peak_download_bps: f64,
    peak_upload_bps: f64,
    session_rx_bytes: u64,
    session_tx_bytes: u64,
    smooth_scale_bps: f64,
}

impl Default for MetricsEngine {
    fn default() -> Self {
        Self {
            ring: [SpeedSample::default(); HISTORY_LEN],
            head: 0,
            peak_download_bps: 0.0,
            peak_upload_bps: 0.0,
            session_rx_bytes: 0,
            session_tx_bytes: 0,
            smooth_scale_bps: 1024.0 * 1024.0,
        }
    }
}

impl MetricsEngine {
    pub fn push(&mut self, download_bps: f64, upload_bps: f64, rx_delta: u64, tx_delta: u64) {
        let dl = download_bps.max(0.0);
        let ul = upload_bps.max(0.0);

        self.ring[self.head] = SpeedSample {
            download_bps: dl,
            upload_bps: ul,
        };
        self.head = (self.head + 1) % HISTORY_LEN;

        self.peak_download_bps = self.peak_download_bps.max(dl);
        self.peak_upload_bps = self.peak_upload_bps.max(ul);
        self.session_rx_bytes = self.session_rx_bytes.saturating_add(rx_delta);
        self.session_tx_bytes = self.session_tx_bytes.saturating_add(tx_delta);

        let window_max = self
            .ring
            .iter()
            .fold(0.0_f64, |acc, s| acc.max(s.download_bps).max(s.upload_bps));

        let target_scale = nice_scale_ceiling(window_max);
        if target_scale > self.smooth_scale_bps {
            // Fast rise when traffic spikes
            self.smooth_scale_bps = self.smooth_scale_bps * 0.35 + target_scale * 0.65;
            if (target_scale - self.smooth_scale_bps) / target_scale < 0.05 {
                self.smooth_scale_bps = target_scale;
            }
        } else {
            // Gentle decay so axis doesn't jitter nervously
            self.smooth_scale_bps = self.smooth_scale_bps * 0.85 + target_scale * 0.15;
            if (self.smooth_scale_bps - target_scale).abs() / target_scale.max(1.0) < 0.03 {
                self.smooth_scale_bps = target_scale;
            }
        }
    }

    pub fn reset_session(&mut self) {
        self.peak_download_bps = 0.0;
        self.peak_upload_bps = 0.0;
        self.session_rx_bytes = 0;
        self.session_tx_bytes = 0;
    }

    pub fn ordered_history(&self) -> [SpeedSample; HISTORY_LEN] {
        let mut out = [SpeedSample::default(); HISTORY_LEN];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.ring[(self.head + i) % HISTORY_LEN];
        }
        out
    }

    pub fn to_snapshot(
        &self,
        download_bps: f64,
        upload_bps: f64,
        active_adapter_name: String,
        is_online: bool,
        adapters: Vec<AdapterInfo>,
    ) -> NetworkSnapshot {
        NetworkSnapshot {
            download_bps: download_bps.max(0.0),
            upload_bps: upload_bps.max(0.0),
            peak_download_bps: self.peak_download_bps,
            peak_upload_bps: self.peak_upload_bps,
            session_rx_bytes: self.session_rx_bytes,
            session_tx_bytes: self.session_tx_bytes,
            graph_scale_bps: self.smooth_scale_bps.max(64.0 * 1024.0),
            active_adapter_name,
            is_online,
            adapters,
            usage: UsageSummary::default(),
            history: self.ordered_history(),
        }
    }
}

/// Choose clean human-readable ceiling steps (e.g., 128 KB, 512 KB, 1 MB, 2 MB, 4 MB, 10 MB, ...).
pub fn nice_scale_ceiling(max_bps: f64) -> f64 {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const STEPS: &[f64] = &[
        128.0 * KB,
        256.0 * KB,
        512.0 * KB,
        1.0 * MB,
        2.0 * MB,
        4.0 * MB,
        8.0 * MB,
        16.0 * MB,
        32.0 * MB,
        64.0 * MB,
        128.0 * MB,
        256.0 * MB,
        512.0 * MB,
        1024.0 * MB,
    ];
    let padded = max_bps * 1.15;
    for &step in STEPS {
        if padded <= step {
            return step;
        }
    }
    padded.ceil()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_ordering_and_session_totals() {
        let mut engine = MetricsEngine::default();
        for i in 1..=70 {
            engine.push(i as f64 * 1000.0, i as f64 * 500.0, 1000, 500);
        }
        let hist = engine.ordered_history();
        assert!((hist[0].download_bps - 11_000.0).abs() < 1e-6);
        assert!((hist[HISTORY_LEN - 1].download_bps - 70_000.0).abs() < 1e-6);
        assert_eq!(engine.session_rx_bytes, 70_000);
        assert_eq!(engine.session_tx_bytes, 35_000);
        assert!((engine.peak_download_bps - 70_000.0).abs() < 1e-6);
    }

    #[test]
    fn nice_scale_picks_clean_steps() {
        const MB: f64 = 1024.0 * 1024.0;
        assert!((nice_scale_ceiling(0.0) - 128.0 * 1024.0).abs() < 1.0);
        assert!((nice_scale_ceiling(2.2 * MB) - 4.0 * MB).abs() < 1.0);
    }
}
