use crate::config::UnitMode;

const KB: f64 = 1024.0;
const MB: f64 = 1024.0 * 1024.0;
const GB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedSpeed {
    pub value: String,
    pub unit: &'static str,
}

impl FormattedSpeed {
    pub fn combined(&self) -> String {
        format!("{} {}", self.value, self.unit)
    }
}

/// Compact speed formatting for the taskbar widget (tabular numerals, steady width).
pub fn format_speed_compact(bytes_per_sec: f64, mode: UnitMode) -> FormattedSpeed {
    let bps = bytes_per_sec.max(0.0);
    match mode {
        UnitMode::MbPerSec => {
            if bps >= 1000.0 * MB {
                FormattedSpeed {
                    value: format!("{:.1}", bps / GB),
                    unit: "GB",
                }
            } else {
                let mb = bps / MB;
                let value = if mb >= 100.0 {
                    format!("{:.0}", mb)
                } else {
                    format!("{:.1}", mb)
                };
                FormattedSpeed { value, unit: "MB" }
            }
        }
        UnitMode::AutoBytes => {
            if bps < 0.5 {
                FormattedSpeed {
                    value: "0.0".to_string(),
                    unit: "KB",
                }
            } else if bps < KB {
                FormattedSpeed {
                    value: format!("{:.0}", bps),
                    unit: "B",
                }
            } else if bps < MB {
                let kb = bps / KB;
                let value = if kb >= 100.0 {
                    format!("{:.0}", kb)
                } else {
                    format!("{:.1}", kb)
                };
                FormattedSpeed { value, unit: "KB" }
            } else if bps < GB {
                let mb = bps / MB;
                let value = if mb >= 100.0 {
                    format!("{:.0}", mb)
                } else {
                    format!("{:.1}", mb)
                };
                FormattedSpeed { value, unit: "MB" }
            } else {
                FormattedSpeed {
                    value: format!("{:.2}", bps / GB),
                    unit: "GB",
                }
            }
        }
        UnitMode::AutoBits => {
            let bits = bps * 8.0;
            if bits < 1_000.0 {
                FormattedSpeed {
                    value: "0.0".to_string(),
                    unit: "Mb",
                }
            } else if bits < 1_000_000.0 {
                let kb = bits / 1_000.0;
                let value = if kb >= 100.0 {
                    format!("{:.0}", kb)
                } else {
                    format!("{:.1}", kb)
                };
                FormattedSpeed { value, unit: "Kb" }
            } else if bits < 1_000_000_000.0 {
                let mb = bits / 1_000_000.0;
                let value = if mb >= 100.0 {
                    format!("{:.0}", mb)
                } else {
                    format!("{:.1}", mb)
                };
                FormattedSpeed { value, unit: "Mb" }
            } else {
                FormattedSpeed {
                    value: format!("{:.2}", bits / 1_000_000_000.0),
                    unit: "Gb",
                }
            }
        }
    }
}

/// Detailed speed formatting for the Acrylic flyout panel (full `/s` or `bps` suffix + finer precision).
pub fn format_speed_detailed(bytes_per_sec: f64, mode: UnitMode) -> FormattedSpeed {
    let bps = bytes_per_sec.max(0.0);
    match mode {
        UnitMode::MbPerSec => {
            if bps >= 1000.0 * MB {
                FormattedSpeed {
                    value: format!("{:.2}", bps / GB),
                    unit: "GB/s",
                }
            } else {
                let mb = bps / MB;
                let value = if mb >= 100.0 {
                    format!("{:.1}", mb)
                } else {
                    format!("{:.2}", mb)
                };
                FormattedSpeed {
                    value,
                    unit: "MB/s",
                }
            }
        }
        UnitMode::AutoBytes => {
            if bps < 0.5 {
                FormattedSpeed {
                    value: "0.0".to_string(),
                    unit: "KB/s",
                }
            } else if bps < KB {
                FormattedSpeed {
                    value: format!("{:.0}", bps),
                    unit: "B/s",
                }
            } else if bps < MB {
                let kb = bps / KB;
                FormattedSpeed {
                    value: if kb >= 100.0 {
                        format!("{:.0}", kb)
                    } else {
                        format!("{:.1}", kb)
                    },
                    unit: "KB/s",
                }
            } else if bps < GB {
                let mb = bps / MB;
                FormattedSpeed {
                    value: if mb >= 100.0 {
                        format!("{:.1}", mb)
                    } else {
                        format!("{:.2}", mb)
                    },
                    unit: "MB/s",
                }
            } else {
                FormattedSpeed {
                    value: format!("{:.2}", bps / GB),
                    unit: "GB/s",
                }
            }
        }
        UnitMode::AutoBits => {
            let bits = bps * 8.0;
            if bits < 1_000.0 {
                FormattedSpeed {
                    value: "0.00".to_string(),
                    unit: "Mbps",
                }
            } else if bits < 1_000_000.0 {
                let kb = bits / 1_000.0;
                FormattedSpeed {
                    value: if kb >= 100.0 {
                        format!("{:.0}", kb)
                    } else {
                        format!("{:.1}", kb)
                    },
                    unit: "Kbps",
                }
            } else if bits < 1_000_000_000.0 {
                let mb = bits / 1_000_000.0;
                FormattedSpeed {
                    value: if mb >= 100.0 {
                        format!("{:.1}", mb)
                    } else {
                        format!("{:.2}", mb)
                    },
                    unit: "Mbps",
                }
            } else {
                FormattedSpeed {
                    value: format!("{:.2}", bits / 1_000_000_000.0),
                    unit: "Gbps",
                }
            }
        }
    }
}

/// Format graph top scale label cleanly (e.g., `4.0 MB`, `512 KB`, `20.0 Mb`).
pub fn format_scale_label(bytes_per_sec: f64, mode: UnitMode) -> String {
    let f = format_speed_compact(bytes_per_sec, mode);
    format!("{} {}", f.value, f.unit)
}

/// Format cumulative session bytes (e.g., `1.42 GB`, `184 MB`).
pub fn format_total_bytes(bytes: u64) -> String {
    let b = bytes as f64;
    if b < KB {
        format!("{bytes} B")
    } else if b < MB {
        format!("{:.1} KB", b / KB)
    } else if b < GB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_mb_default() {
        let z = format_speed_compact(0.0, UnitMode::MbPerSec);
        assert_eq!(z.value, "0.0");
        assert_eq!(z.unit, "MB");

        let two = format_speed_compact(2.2 * MB, UnitMode::MbPerSec);
        assert_eq!(two.value, "2.2");
        assert_eq!(two.unit, "MB");
    }

    #[test]
    fn auto_bytes_and_bits() {
        let kb = format_speed_detailed(512.0 * KB, UnitMode::AutoBytes);
        assert_eq!(kb.combined(), "512 KB/s");

        let mbps = format_speed_detailed(12.5 * 1_000_000.0 / 8.0, UnitMode::AutoBits);
        assert_eq!(mbps.combined(), "12.50 Mbps");
    }

    #[test]
    fn total_bytes_formatting() {
        assert_eq!(format_total_bytes(512), "512 B");
        assert_eq!(format_total_bytes(10 * 1024), "10.0 KB");
        assert_eq!(format_total_bytes(184 * 1024 * 1024), "184.0 MB");
    }
}
