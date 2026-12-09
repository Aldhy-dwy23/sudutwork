use serde::{Deserialize, Serialize};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    English,
    Indonesian,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Indonesian, Language::English];

    pub const fn label(self) -> &'static str {
        match self {
            Language::Indonesian => "Indonesia",
            Language::English => "English",
        }
    }

    pub fn detect_system_default() -> Self {
        // Primary LANGID 0x21 corresponds to Indonesian (id-ID = 0x0421).
        // SAFETY: Read-only Win32 NLS UI language query.
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        if (lang_id & 0x03FF) == 0x0021 {
            Language::Indonesian
        } else {
            Language::English
        }
    }
}

pub struct Strings {
    // Header & Subtabs
    pub tab_monitor: &'static str,
    pub tab_history: &'static str,
    pub tab_settings: &'static str,
    pub sub_display: &'static str,
    pub sub_color: &'static str,
    pub sub_system: &'static str,
    // Monitor Tab
    pub adapter_all: &'static str,
    pub reset: &'static str,
    pub download: &'static str,
    pub upload: &'static str,
    pub peak_prefix: &'static str,
    pub activity_60s: &'static str,
    pub sec_unit_short: &'static str,
    pub ago_60s: &'static str,
    pub now: &'static str,
    pub session: &'static str,
    pub today: &'static str,
    pub quit: &'static str,
    // Display modes & positions & themes
    pub disp_both: &'static str,
    pub disp_speed: &'static str,
    pub disp_graph: &'static str,
    pub disp_down: &'static str,
    pub pos_left: &'static str,
    pub pos_right: &'static str,
    pub pos_float: &'static str,
    pub theme_auto: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub preset_custom: &'static str,
    // History Tab
    pub this_month: &'static str,
    pub usage_7d: &'static str,
    pub apps_live_title: &'static str,
    pub apps_live_badge: &'static str,
    pub apps_conn_title: &'static str,
    pub apps_conn_badge: &'static str,
    pub apps_empty: &'static str,
    pub export_csv: &'static str,
    pub saved_short: &'static str,
    pub saved_desktop: &'static str,
    pub export_failed: &'static str,
    pub refresh: &'static str,
    // Settings -> Display
    pub widget_toggle_title: &'static str,
    pub widget_toggle_desc: &'static str,
    pub display_mode_sec: &'static str,
    pub indicator_sec: &'static str,
    pub top_row: &'static str,
    pub row_upload: &'static str,
    pub row_download: &'static str,
    pub opacity_title: &'static str,
    pub opacity_desc: &'static str,
    pub scale_title: &'static str,
    pub scale_desc: &'static str,
    // Settings -> Colors
    pub theme_sec: &'static str,
    pub preset_sec: &'static str,
    pub manual_color_sec: &'static str,
    pub manual_color_hint: &'static str,
    // Settings -> System
    pub taskbar_pos_sec: &'static str,
    pub offset_x: &'static str,
    pub monitor_single: &'static str,
    pub monitor_multi_prefix: &'static str,
    pub speed_unit_sec: &'static str,
    pub language_title: &'static str,
    pub ping_title: &'static str,
    pub ping_desc: &'static str,
    pub fullscreen_title: &'static str,
    pub fullscreen_desc: &'static str,
    pub autostart_title: &'static str,
    pub autostart_desc: &'static str,
    // Tray Menu
    pub tray_tip_init: &'static str,
    pub tray_open_monitor: &'static str,
    pub tray_open_history: &'static str,
    pub tray_open_settings: &'static str,
    pub tray_unit_mb: &'static str,
    pub tray_unit_autobytes: &'static str,
    pub tray_unit_autobits: &'static str,
    pub tray_toggle_widget: &'static str,
    pub tray_disp_both: &'static str,
    pub tray_disp_speed: &'static str,
    pub tray_disp_graph: &'static str,
    pub tray_disp_down: &'static str,
    pub tray_row_dl_top: &'static str,
    pub tray_theme_auto: &'static str,
    pub tray_theme_dark: &'static str,
    pub tray_theme_light: &'static str,
    pub tray_pos_left: &'static str,
    pub tray_pos_right: &'static str,
    pub tray_pos_float: &'static str,
    pub tray_exit: &'static str,
}

const ID: Strings = Strings {
    tab_monitor: "Monitor",
    tab_history: "Riwayat",
    tab_settings: "Setting",
    sub_display: "Tampilan",
    sub_color: "Warna",
    sub_system: "Sistem",
    adapter_all: "Adapter: Semua Jaringan",
    reset: "Reset",
    download: "Unduh",
    upload: "Unggah",
    peak_prefix: "Puncak",
    activity_60s: "Aktivitas 60 detik",
    sec_unit_short: "d",
    ago_60s: "60d lalu",
    now: "Sekarang",
    session: "Sesi",
    today: "Hari Ini",
    quit: "Keluar",
    disp_both: "Lengkap",
    disp_speed: "Angka",
    disp_graph: "Grafik",
    disp_down: "Unduh",
    pos_left: "Kiri",
    pos_right: "Kanan",
    pos_float: "Bebas",
    theme_auto: "Auto",
    theme_dark: "Gelap",
    theme_light: "Terang",
    preset_custom: "Manual",
    this_month: "Bulan Ini",
    usage_7d: "Pemakaian 7 Hari Terakhir",
    apps_live_title: "Kecepatan Per Aplikasi (Live)",
    apps_live_badge: "Live · 1 dtk",
    apps_conn_title: "Aplikasi Aktif (TCP & UDP)",
    apps_conn_badge: "Auto · 2 dtk",
    apps_empty: "Tidak ada aktivitas jaringan aplikasi terdeteksi",
    export_csv: "Ekspor CSV",
    saved_short: "Tersimpan ✓",
    saved_desktop: "Tersimpan di Desktop ✓",
    export_failed: "Gagal ekspor CSV",
    refresh: "Segarkan",
    widget_toggle_title: "Widget di Taskbar",
    widget_toggle_desc: "Aktifkan atau sembunyikan tampilan kecepatan di sudut taskbar",
    display_mode_sec: "Mode Tampilan",
    indicator_sec: "Ikon Indikator",
    top_row: "Baris Atas",
    row_upload: "▲ Unggah",
    row_download: "▼ Unduh",
    opacity_title: "Kecerahan Taskbar",
    opacity_desc: "Redupkan agar lebih fokus saat bekerja",
    scale_title: "Label Skala Grafik",
    scale_desc: "Tampilkan batas puncak (mis. 0.1 MB) di samping grafik",
    theme_sec: "Tema Aplikasi & Taskbar",
    preset_sec: "Preset Warna",
    manual_color_sec: "Warna Manual",
    manual_color_hint: "Klik kotak warna atau geser spektrum",
    taskbar_pos_sec: "Posisi Taskbar",
    offset_x: "Geser X",
    monitor_single: "Layar: Monitor 1",
    monitor_multi_prefix: "Layar: Mon",
    speed_unit_sec: "Satuan Kecepatan",
    language_title: "Bahasa / Language",
    ping_title: "Live Ping (1.1.1.1)",
    ping_desc: "Cek latensi otomatis saat jendela terbuka",
    fullscreen_title: "Auto-Hide Fullscreen",
    fullscreen_desc: "Sembunyikan otomatis saat game atau video penuh",
    autostart_title: "Mulai Bersama Windows",
    autostart_desc: "Jalankan SudutWork otomatis saat login",
    tray_tip_init: "SudutWork — Monitor Jaringan",
    tray_open_monitor: "Buka Monitor",
    tray_open_history: "Riwayat Pemakaian & Aplikasi...",
    tray_open_settings: "Setting SudutWork...",
    tray_unit_mb: "Satuan: MB/s",
    tray_unit_autobytes: "Satuan: Auto B/s (KB/MB)",
    tray_unit_autobits: "Satuan: Mbps (Bit/s)",
    tray_toggle_widget: "Tampilkan Widget di Taskbar",
    tray_disp_both: "Tampilan: Lengkap (Angka + Grafik)",
    tray_disp_speed: "Tampilan: Angka Kecepatan Saja",
    tray_disp_graph: "Tampilan: Grafik Saja",
    tray_disp_down: "Tampilan: Unduh Saja (1 Baris)",
    tray_row_dl_top: "Letak: Unduh di Atas (▼ atas)",
    tray_theme_auto: "Tema: Ikuti Windows (Auto)",
    tray_theme_dark: "Tema: Gelap",
    tray_theme_light: "Tema: Terang",
    tray_pos_left: "Posisi: Kiri Taskbar",
    tray_pos_right: "Posisi: Kanan Taskbar",
    tray_pos_float: "Posisi: Mengambang (Bebas)",
    tray_exit: "Keluar SudutWork",
};

const EN: Strings = Strings {
    tab_monitor: "Monitor",
    tab_history: "History",
    tab_settings: "Settings",
    sub_display: "Display",
    sub_color: "Colors",
    sub_system: "System",
    adapter_all: "Adapter: All Adapters",
    reset: "Reset",
    download: "Download",
    upload: "Upload",
    peak_prefix: "Peak",
    activity_60s: "60s Activity",
    sec_unit_short: "s",
    ago_60s: "60s ago",
    now: "Now",
    session: "Session",
    today: "Today",
    quit: "Quit",
    disp_both: "Full",
    disp_speed: "Speed",
    disp_graph: "Graph",
    disp_down: "Down",
    pos_left: "Left",
    pos_right: "Right",
    pos_float: "Float",
    theme_auto: "Auto",
    theme_dark: "Dark",
    theme_light: "Light",
    preset_custom: "Custom",
    this_month: "This Month",
    usage_7d: "Last 7 Days Usage",
    apps_live_title: "Per-App Speed (Live)",
    apps_live_badge: "Live · 1s",
    apps_conn_title: "Active Apps (TCP & UDP)",
    apps_conn_badge: "Auto · 2s",
    apps_empty: "No active application network traffic detected",
    export_csv: "Export CSV",
    saved_short: "Saved ✓",
    saved_desktop: "Saved to Desktop ✓",
    export_failed: "CSV export failed",
    refresh: "Refresh",
    widget_toggle_title: "Taskbar Widget",
    widget_toggle_desc: "Show or hide realtime speeds on the taskbar",
    display_mode_sec: "Display Mode",
    indicator_sec: "Indicator Style",
    top_row: "Top Row",
    row_upload: "▲ Upload",
    row_download: "▼ Download",
    opacity_title: "Taskbar Opacity",
    opacity_desc: "Dim the widget to stay focused while working",
    scale_title: "Graph Scale Label",
    scale_desc: "Show peak scale (e.g. 0.1 MB) beside the graph",
    theme_sec: "App & Taskbar Theme",
    preset_sec: "Color Presets",
    manual_color_sec: "Custom Colors",
    manual_color_hint: "Click swatch or drag hue spectrum",
    taskbar_pos_sec: "Taskbar Position",
    offset_x: "Offset X",
    monitor_single: "Display: Monitor 1",
    monitor_multi_prefix: "Display: Mon",
    speed_unit_sec: "Speed Unit",
    language_title: "Language / Bahasa",
    ping_title: "Live Ping (1.1.1.1)",
    ping_desc: "Measure latency automatically while open",
    fullscreen_title: "Auto-Hide Fullscreen",
    fullscreen_desc: "Hide automatically during fullscreen apps",
    autostart_title: "Start with Windows",
    autostart_desc: "Launch SudutWork silently at logon",
    tray_tip_init: "SudutWork — Network Monitor",
    tray_open_monitor: "Open Monitor",
    tray_open_history: "Usage History & Apps...",
    tray_open_settings: "SudutWork Settings...",
    tray_unit_mb: "Unit: MB/s",
    tray_unit_autobytes: "Unit: Auto B/s (KB/MB)",
    tray_unit_autobits: "Unit: Mbps (Bit/s)",
    tray_toggle_widget: "Show Taskbar Widget",
    tray_disp_both: "View: Full (Speed + Graph)",
    tray_disp_speed: "View: Speed Only",
    tray_disp_graph: "View: Graph Only",
    tray_disp_down: "View: Download Only (1 Row)",
    tray_row_dl_top: "Row Order: Download on Top (▼ top)",
    tray_theme_auto: "Theme: Follow Windows (Auto)",
    tray_theme_dark: "Theme: Dark",
    tray_theme_light: "Theme: Light",
    tray_pos_left: "Position: Taskbar Left",
    tray_pos_right: "Position: Taskbar Right",
    tray_pos_float: "Position: Floating (Free)",
    tray_exit: "Quit SudutWork",
};

pub const fn tr(lang: Language) -> &'static Strings {
    match lang {
        Language::Indonesian => &ID,
        Language::English => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_are_populated_and_distinct() {
        let id = tr(Language::Indonesian);
        let en = tr(Language::English);
        assert_eq!(id.tab_history, "Riwayat");
        assert_eq!(en.tab_history, "History");
        assert_eq!(id.tab_settings, "Setting");
        assert_eq!(en.tab_settings, "Settings");
        assert_eq!(id.sub_display, "Tampilan");
        assert_eq!(en.sub_display, "Display");
        assert_eq!(id.download, "Unduh");
        assert_eq!(en.download, "Download");
    }
}
