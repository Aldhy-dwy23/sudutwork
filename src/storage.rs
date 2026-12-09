use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW,
    RegOpenKeyExW,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::w;

use crate::config::APP_NAME;
use crate::error::Result;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const MAX_USAGE_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB cap against tampered files

/// Returns `true` if `path` exists and is a symlink or NTFS reparse point (junction).
fn is_reparse_or_symlink(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(m) => {
            m.file_type().is_symlink() || (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
        }
        Err(_) => false,
    }
}

/// Hardened text reader: refuses symlinks/reparse points and enforces `max_bytes` ceiling.
pub fn safe_read_to_string(path: &Path, max_bytes: u64) -> Option<String> {
    if is_reparse_or_symlink(path) {
        return None;
    }
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > max_bytes {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// Hardened file writer: blocks NTFS symlink / junction overwrite attacks even when running elevated.
pub fn safe_write_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        if is_reparse_or_symlink(parent) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Refusing to write into symlink/reparse directory",
            )
            .into());
        }
        fs::create_dir_all(parent)?;
        if is_reparse_or_symlink(parent) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Refusing to write into symlink/reparse directory",
            )
            .into());
        }
    }
    if is_reparse_or_symlink(path) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Refusing to overwrite symlink/reparse target",
        )
        .into());
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    // Re-check opened handle metadata to close TOCTOU window
    if let Ok(m) = file.metadata()
        && (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Refusing to write to reparse point handle",
        )
        .into());
    }
    file.write_all(content.as_bytes())?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateKey {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl DateKey {
    pub fn today() -> Self {
        // SAFETY: Standard Win32 local system time query.
        let st = unsafe { GetLocalTime() };
        Self {
            year: st.wYear,
            month: st.wMonth as u8,
            day: st.wDay as u8,
        }
    }

    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn short_label(self) -> String {
        format!("{:02}/{:02}", self.day, self.month)
    }

    pub fn parse_iso(s: &str) -> Option<Self> {
        let mut parts = s.trim().split('-');
        let year = parts.next()?.parse::<u16>().ok()?;
        let month = parts.next()?.parse::<u8>().ok()?;
        let day = parts.next()?.parse::<u8>().ok()?;
        if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub fn prev_day(self) -> Self {
        if self.day > 1 {
            return Self {
                year: self.year,
                month: self.month,
                day: self.day - 1,
            };
        }
        let (y, m) = if self.month > 1 {
            (self.year, self.month - 1)
        } else {
            (self.year.saturating_sub(1), 12)
        };
        Self {
            year: y,
            month: m,
            day: days_in_month(y, m),
        }
    }
}

fn is_leap_year(y: u16) -> bool {
    (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400)
}

fn days_in_month(y: u16, m: u8) -> u8 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DailyTotals {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

impl DailyTotals {
    pub const fn total(self) -> u64 {
        self.rx_bytes.saturating_add(self.tx_bytes)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DayBar {
    pub date: Option<DateKey>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UsageSummary {
    pub today: DailyTotals,
    pub month: DailyTotals,
    /// Chronological order: index 0 is 6 days ago, index 6 is today.
    pub last_7_days: [DayBar; 7],
}

/// Ultra-lightweight persistent daily traffic log stored as `%APPDATA%\SudutWork\usage_daily.tsv`.
#[derive(Debug, Clone)]
pub struct UsageStore {
    path: PathBuf,
    entries: BTreeMap<DateKey, DailyTotals>,
    dirty: bool,
}

impl UsageStore {
    pub fn default_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(APP_NAME).join("usage_daily.tsv")
    }

    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        let mut entries = BTreeMap::new();
        if let Some(content) = safe_read_to_string(&path, MAX_USAGE_FILE_BYTES) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with("date") {
                    continue;
                }
                let mut cols = line.split('\t');
                let Some(date_str) = cols.next() else {
                    continue;
                };
                let Some(date) = DateKey::parse_iso(date_str) else {
                    continue;
                };
                let rx = cols
                    .next()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(0);
                let tx = cols
                    .next()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(0);
                entries.insert(
                    date,
                    DailyTotals {
                        rx_bytes: rx,
                        tx_bytes: tx,
                    },
                );
            }
        }
        Self {
            path,
            entries,
            dirty: false,
        }
    }

    pub fn add_delta(&mut self, date: DateKey, rx_delta: u64, tx_delta: u64) {
        if rx_delta == 0 && tx_delta == 0 {
            return;
        }
        let slot = self.entries.entry(date).or_default();
        slot.rx_bytes = slot.rx_bytes.saturating_add(rx_delta);
        slot.tx_bytes = slot.tx_bytes.saturating_add(tx_delta);
        self.dirty = true;
    }

    pub fn summary(&self, today: DateKey) -> UsageSummary {
        let today_totals = self.entries.get(&today).copied().unwrap_or_default();

        let mut month = DailyTotals::default();
        for (date, val) in &self.entries {
            if date.year == today.year && date.month == today.month {
                month.rx_bytes = month.rx_bytes.saturating_add(val.rx_bytes);
                month.tx_bytes = month.tx_bytes.saturating_add(val.tx_bytes);
            }
        }

        let mut last_7_days = [DayBar::default(); 7];
        let mut cursor = today;
        for idx in (0..7).rev() {
            let val = self.entries.get(&cursor).copied().unwrap_or_default();
            last_7_days[idx] = DayBar {
                date: Some(cursor),
                rx_bytes: val.rx_bytes,
                tx_bytes: val.tx_bytes,
            };
            cursor = cursor.prev_day();
        }

        UsageSummary {
            today: today_totals,
            month,
            last_7_days,
        }
    }

    pub fn flush_if_dirty(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.save_to(&self.path)?;
        self.dirty = false;
        Ok(())
    }

    fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = String::from("date\trx_bytes\ttx_bytes\n");
        for (date, val) in &self.entries {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                date.format_iso(),
                val.rx_bytes,
                val.tx_bytes
            ));
        }
        let tmp = path.with_extension("tsv.tmp");
        safe_write_file(&tmp, &out)?;
        if is_reparse_or_symlink(path) {
            let _ = fs::remove_file(&tmp);
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Refusing to replace symlink target",
            )
            .into());
        }
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Exports complete usage history to a clean Excel-friendly CSV file on the user's real Desktop
    /// (supports standard Desktop, OneDrive Desktop backup, and custom redirected Desktop folders).
    pub fn export_csv_to_desktop(&self) -> Result<PathBuf> {
        let desktop = resolve_desktop_dir();
        let target = desktop.join("SudutWork_Usage.csv");
        self.export_csv(&target)?;
        Ok(target)
    }

    pub fn export_csv(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out =
            String::from("Date,Download_Bytes,Upload_Bytes,Total_Bytes,Download_MB,Upload_MB\n");
        const MB: f64 = 1024.0 * 1024.0;
        for (date, val) in &self.entries {
            out.push_str(&format!(
                "{},{},{},{},{:.2},{:.2}\n",
                date.format_iso(),
                val.rx_bytes,
                val.tx_bytes,
                val.total(),
                val.rx_bytes as f64 / MB,
                val.tx_bytes as f64 / MB
            ));
        }
        safe_write_file(path, &out)?;
        Ok(())
    }
}

fn resolve_desktop_dir() -> PathBuf {
    // SAFETY: Read-only HKCU lookup of Windows User Shell Folders Desktop path (auto-expands %USERPROFILE%).
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let mut buf = [0u16; 320];
            let mut size = std::mem::size_of_val(&buf) as u32;
            let ok = RegGetValueW(
                hkey,
                None,
                w!("Desktop"),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                let raw = String::from_utf16_lossy(&buf[..len]);
                let p = PathBuf::from(raw.trim());
                if !p.as_os_str().is_empty() && !raw.contains('%') {
                    return p;
                }
            }
        }
    }
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Desktop")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_rollover_and_leap_year() {
        let mar1_leap = DateKey {
            year: 2024,
            month: 3,
            day: 1,
        };
        assert_eq!(
            mar1_leap.prev_day(),
            DateKey {
                year: 2024,
                month: 2,
                day: 29
            }
        );
        let jan1 = DateKey {
            year: 2026,
            month: 1,
            day: 1,
        };
        assert_eq!(
            jan1.prev_day(),
            DateKey {
                year: 2025,
                month: 12,
                day: 31
            }
        );
    }

    #[test]
    fn store_roundtrip_aggregation_and_csv() {
        let dir = std::env::temp_dir().join("sudutwork_storage_test");
        let tsv = dir.join("usage_daily.tsv");
        let csv = dir.join("export.csv");

        let d1 = DateKey {
            year: 2026,
            month: 12,
            day: 8,
        };
        let d2 = DateKey {
            year: 2026,
            month: 12,
            day: 9,
        };

        let mut store = UsageStore::load_from(tsv.clone());
        store.add_delta(d1, 1000, 500);
        store.add_delta(d2, 2000, 800);
        store.flush_if_dirty().expect("flush");

        let reloaded = UsageStore::load_from(tsv);
        let sum = reloaded.summary(d2);
        assert_eq!(sum.today.rx_bytes, 2000);
        assert_eq!(sum.today.tx_bytes, 800);
        assert_eq!(sum.month.rx_bytes, 3000);
        assert_eq!(sum.month.tx_bytes, 1300);
        assert_eq!(sum.last_7_days[6].rx_bytes, 2000);
        assert_eq!(sum.last_7_days[5].rx_bytes, 1000);

        reloaded.export_csv(&csv).expect("csv export");
        let csv_text = fs::read_to_string(&csv).expect("read csv");
        assert!(csv_text.contains("2026-12-09,2000,800,2800"));

        let _ = fs::remove_dir_all(&dir);
    }
}
