use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey,
    RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
};
use windows::core::{PCWSTR, PWSTR, w};

use crate::error::Result;
use crate::i18n::Language;
use crate::ping::parse_ipv4_nbo;
use crate::storage::{safe_read_to_string, safe_write_file};
use crate::theme::{ColorPreset, Rgb};

const MAX_CONFIG_BYTES: u64 = 256 * 1024; // 256 KB ceiling against malformed config files

pub const APP_NAME: &str = "SudutWork";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UnitMode {
    /// Always show MB/s (scales to GB/s at >= 1000 MB/s). Default per user request.
    #[default]
    MbPerSec,
    /// Auto-scale Bytes/s (B/s, KB/s, MB/s, GB/s).
    AutoBytes,
    /// Auto-scale Bits/s (Kbps, Mbps, Gbps).
    AutoBits,
}

impl UnitMode {
    pub const ALL: [UnitMode; 3] = [UnitMode::MbPerSec, UnitMode::AutoBytes, UnitMode::AutoBits];

    pub const fn label(self) -> &'static str {
        match self {
            UnitMode::MbPerSec => "MB/s",
            UnitMode::AutoBytes => "Auto B/s",
            UnitMode::AutoBits => "Mbps",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            UnitMode::MbPerSec => UnitMode::AutoBytes,
            UnitMode::AutoBytes => UnitMode::AutoBits,
            UnitMode::AutoBits => UnitMode::MbPerSec,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DockPosition {
    #[default]
    TaskbarLeft,
    TaskbarRight,
    Floating,
}

impl DockPosition {
    pub const ALL: [DockPosition; 3] = [
        DockPosition::TaskbarLeft,
        DockPosition::TaskbarRight,
        DockPosition::Floating,
    ];

    pub fn tr_label(self, lang: Language) -> &'static str {
        let s = crate::i18n::tr(lang);
        match self {
            DockPosition::TaskbarLeft => s.pos_left,
            DockPosition::TaskbarRight => s.pos_right,
            DockPosition::Floating => s.pos_float,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            DockPosition::TaskbarLeft => DockPosition::TaskbarRight,
            DockPosition::TaskbarRight => DockPosition::Floating,
            DockPosition::Floating => DockPosition::TaskbarLeft,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    /// Follow Windows dark/light system theme.
    #[default]
    Auto,
    Dark,
    Light,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Auto, ThemeMode::Dark, ThemeMode::Light];

    pub fn tr_label(self, lang: Language) -> &'static str {
        let s = crate::i18n::tr(lang);
        match self {
            ThemeMode::Auto => s.theme_auto,
            ThemeMode::Dark => s.theme_dark,
            ThemeMode::Light => s.theme_light,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IndicatorStyle {
    #[default]
    Triangle,
    LetterDU,
    Both,
    Arrow,
    Dot,
}

impl IndicatorStyle {
    pub const ALL: [IndicatorStyle; 5] = [
        IndicatorStyle::Triangle,
        IndicatorStyle::LetterDU,
        IndicatorStyle::Both,
        IndicatorStyle::Arrow,
        IndicatorStyle::Dot,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            IndicatorStyle::Triangle => "▲ ▼",
            IndicatorStyle::LetterDU => "U: D:",
            IndicatorStyle::Both => "▲U: ▼D:",
            IndicatorStyle::Arrow => "↑ ↓",
            IndicatorStyle::Dot => "● ●",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TaskbarDisplayMode {
    /// Speed numbers (▲/▼) + realtime sparkline graph.
    #[default]
    Both,
    /// Speed numbers only (▲/▼).
    SpeedOnly,
    /// Realtime sparkline graph only.
    GraphOnly,
    /// Single-row download speed only (▼).
    DownloadOnly,
}

impl TaskbarDisplayMode {
    pub const ALL: [TaskbarDisplayMode; 4] = [
        TaskbarDisplayMode::Both,
        TaskbarDisplayMode::SpeedOnly,
        TaskbarDisplayMode::GraphOnly,
        TaskbarDisplayMode::DownloadOnly,
    ];

    pub fn tr_label(self, lang: Language) -> &'static str {
        let s = crate::i18n::tr(lang);
        match self {
            TaskbarDisplayMode::Both => s.disp_both,
            TaskbarDisplayMode::SpeedOnly => s.disp_speed,
            TaskbarDisplayMode::GraphOnly => s.disp_graph,
            TaskbarDisplayMode::DownloadOnly => s.disp_down,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            TaskbarDisplayMode::Both => TaskbarDisplayMode::SpeedOnly,
            TaskbarDisplayMode::SpeedOnly => TaskbarDisplayMode::GraphOnly,
            TaskbarDisplayMode::GraphOnly => TaskbarDisplayMode::DownloadOnly,
            TaskbarDisplayMode::DownloadOnly => TaskbarDisplayMode::Both,
        }
    }

    pub const fn has_graph(self) -> bool {
        matches!(
            self,
            TaskbarDisplayMode::Both | TaskbarDisplayMode::GraphOnly
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AdapterSelection {
    #[default]
    Auto,
    All,
    Named(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub unit_mode: UnitMode,
    pub language: Language,
    pub theme_mode: ThemeMode,
    pub show_taskbar_widget: bool,
    pub display_mode: TaskbarDisplayMode,
    pub indicator_style: IndicatorStyle,
    pub bar_opacity: u8,
    pub download_on_top: bool,
    pub show_graph_scale: bool,
    pub position: DockPosition,
    pub horizontal_offset: i32,
    pub floating_x: i32,
    pub floating_y: i32,
    pub adapter: AdapterSelection,
    pub color_preset: ColorPreset,
    pub custom_download_hex: String,
    pub custom_upload_hex: String,
    pub poll_interval_ms: u64,
    pub hide_on_fullscreen: bool,
    pub monitor_index: usize,
    pub ping_enabled: bool,
    pub ping_host: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            unit_mode: UnitMode::MbPerSec,
            language: Language::English,
            theme_mode: ThemeMode::Auto,
            show_taskbar_widget: true,
            display_mode: TaskbarDisplayMode::Both,
            indicator_style: IndicatorStyle::Triangle,
            bar_opacity: 100,
            download_on_top: false,
            show_graph_scale: true,
            position: DockPosition::TaskbarLeft,
            horizontal_offset: 0,
            floating_x: 24,
            floating_y: 24,
            adapter: AdapterSelection::Auto,
            color_preset: ColorPreset::FluentCyan,
            custom_download_hex: "#38BDF8".to_string(),
            custom_upload_hex: "#FBBF24".to_string(),
            poll_interval_ms: 1000,
            hide_on_fullscreen: true,
            monitor_index: 0,
            ping_enabled: true,
            ping_host: "1.1.1.1".to_string(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(APP_NAME).join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            return Self::load_from(&path);
        }
        Self {
            language: Language::detect_system_default(),
            position: if crate::taskbar::is_windows_11() {
                DockPosition::TaskbarLeft
            } else {
                DockPosition::TaskbarRight
            },
            ..Self::default()
        }
    }

    pub fn load_from(path: &Path) -> Self {
        let mut cfg = match safe_read_to_string(path, MAX_CONFIG_BYTES) {
            Some(content) => toml::from_str::<AppConfig>(&content).unwrap_or_default(),
            None => Self::default(),
        };
        cfg.sanitize();
        cfg
    }

    /// Clamps untrusted/edited config values into safe operational ranges.
    pub fn sanitize(&mut self) {
        self.bar_opacity = self.bar_opacity.clamp(20, 100);
        self.poll_interval_ms = self.poll_interval_ms.clamp(500, 5000);
        self.horizontal_offset = self.horizontal_offset.clamp(-400, 800);
        if parse_ipv4_nbo(&self.ping_host).is_none() {
            self.ping_host = "1.1.1.1".to_string();
        }
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::config_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        safe_write_file(path, &content)?;
        Ok(())
    }

    pub fn custom_download_rgb(&self) -> Rgb {
        Rgb::from_hex(&self.custom_download_hex).unwrap_or(Rgb::new(56, 189, 248))
    }

    pub fn custom_upload_rgb(&self) -> Rgb {
        Rgb::from_hex(&self.custom_upload_hex).unwrap_or(Rgb::new(251, 191, 36))
    }

    pub fn set_custom_download(&mut self, rgb: Rgb) {
        self.custom_download_hex = rgb.to_hex();
        self.color_preset = ColorPreset::Custom;
    }

    pub fn set_custom_upload(&mut self, rgb: Rgb) {
        self.custom_upload_hex = rgb.to_hex();
        self.color_preset = ColorPreset::Custom;
    }
}

fn has_scheduled_autostart_task() -> bool {
    // SAFETY: Instant read-only HKLM lookup checking if installer registered `SudutWorkAutoStart`.
    unsafe {
        let mut hkey = Default::default();
        let ok = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Schedule\\TaskCache\\Tree\\SudutWorkAutoStart"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok();
        if ok {
            let _ = RegCloseKey(hkey);
        }
        ok
    }
}

fn toggle_scheduled_task(enabled: bool) -> bool {
    let mut sys_buf = [0u16; 260];
    // SAFETY: Resolving exact `%SystemRoot%\System32\schtasks.exe` (no PATH search).
    let len = unsafe { GetSystemDirectoryW(Some(&mut sys_buf)) } as usize;
    if len == 0 || len >= sys_buf.len() {
        return false;
    }
    let sys_dir = String::from_utf16_lossy(&sys_buf[..len]);
    let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
    let exe_w: Vec<u16> = format!("{sys_dir}\\schtasks.exe\0").encode_utf16().collect();
    let mut cmd_w: Vec<u16> = format!("\"{sys_dir}\\schtasks.exe\" /Change /TN SudutWorkAutoStart {flag}\0")
        .encode_utf16()
        .collect();
    let si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    // SAFETY: Running exact System32 `schtasks.exe` hidden with short timeout.
    unsafe {
        if CreateProcessW(
            PCWSTR(exe_w.as_ptr()),
            PWSTR(cmd_w.as_mut_ptr()),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = WaitForSingleObject(pi.hProcess, 2500);
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
            return true;
        }
    }
    false
}

pub fn is_autostart_enabled() -> bool {
    if has_scheduled_autostart_task() {
        return true;
    }
    // SAFETY: Standard HKCU Run registry lookup with valid UTF-16 literals.
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let mut size: u32 = 0;
        let exists = RegGetValueW(
            hkey,
            None,
            w!("SudutWork"),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

pub fn set_autostart(enabled: bool) -> Result<()> {
    if has_scheduled_autostart_task() && toggle_scheduled_task(enabled) {
        return Ok(());
    }
    // SAFETY: Standard HKCU Run registry update for current user (no admin needed).
    unsafe {
        let mut hkey = Default::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_WRITE,
            &mut hkey,
        );
        status.ok()?;

        let op_res = if enabled {
            let exe = std::env::current_exe()?;
            let cmd = format!("\"{}\" --background", exe.display());
            let mut wide: Vec<u16> = cmd.encode_utf16().collect();
            wide.push(0);
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, w!("SudutWork"), 0, REG_SZ, Some(bytes)).ok()
        } else {
            let r = RegDeleteValueW(hkey, PCWSTR(w!("SudutWork").as_ptr()));
            if r.is_ok() || r == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                r.ok()
            }
        };

        let _ = RegCloseKey(hkey);
        op_res?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_corrupt_fallback() {
        let dir = std::env::temp_dir().join("sudutwork_test_cfg");
        let path = dir.join("config.toml");

        let mut cfg = AppConfig::default();
        assert_eq!(cfg.unit_mode, UnitMode::MbPerSec);
        assert_eq!(cfg.color_preset, ColorPreset::FluentCyan);

        cfg.unit_mode = UnitMode::AutoBits;
        cfg.language = Language::Indonesian;
        cfg.theme_mode = ThemeMode::Light;
        cfg.display_mode = TaskbarDisplayMode::GraphOnly;
        cfg.indicator_style = IndicatorStyle::Both;
        cfg.bar_opacity = 55;
        cfg.download_on_top = true;
        cfg.show_graph_scale = false;
        cfg.set_custom_download(Rgb::new(10, 200, 150));
        cfg.save_to(&path).expect("save config");

        let loaded = AppConfig::load_from(&path);
        assert_eq!(loaded.unit_mode, UnitMode::AutoBits);
        assert_eq!(loaded.language, Language::Indonesian);
        assert_eq!(loaded.theme_mode, ThemeMode::Light);
        assert_eq!(loaded.display_mode, TaskbarDisplayMode::GraphOnly);
        assert_eq!(loaded.indicator_style, IndicatorStyle::Both);
        assert_eq!(loaded.bar_opacity, 55);
        assert!(loaded.download_on_top);
        assert!(!loaded.show_graph_scale);
        assert_eq!(loaded.color_preset, ColorPreset::Custom);
        assert_eq!(loaded.custom_download_hex, "#0AC896");

        std::fs::write(&path, "not valid toml = = =").expect("write corrupt");
        let fallback = AppConfig::load_from(&path);
        assert_eq!(fallback.unit_mode, UnitMode::MbPerSec);

        // Verify sanitization clamps malicious/out-of-range values
        std::fs::write(
            &path,
            "bar_opacity = 0\npoll_interval_ms = 1\nhorizontal_offset = 99999\nping_host = \"evil;cmd\"\n",
        )
        .expect("write tampered");
        let sanitized = AppConfig::load_from(&path);
        assert_eq!(sanitized.bar_opacity, 20);
        assert_eq!(sanitized.poll_interval_ms, 500);
        assert_eq!(sanitized.horizontal_offset, 800);
        assert_eq!(sanitized.ping_host, "1.1.1.1");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
