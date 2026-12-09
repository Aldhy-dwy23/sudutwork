use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, HICON, IMAGE_ICON,
    LR_DEFAULTCOLOR, LoadImageW, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, PostMessageW,
    SetForegroundWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, TrackPopupMenuEx,
    WM_NULL,
};
use windows::core::PCWSTR;

use crate::config::{AppConfig, DockPosition, TaskbarDisplayMode, ThemeMode, UnitMode};

pub const WM_APP_TRAY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;

pub const CMD_OPEN_MONITOR: u16 = 1001;
pub const CMD_OPEN_HISTORY: u16 = 1003;
pub const CMD_OPEN_SETTINGS: u16 = 1002;
pub const CMD_UNIT_MB: u16 = 1010;
pub const CMD_UNIT_AUTOBYTES: u16 = 1011;
pub const CMD_UNIT_AUTOBITS: u16 = 1012;
pub const CMD_TOGGLE_WIDGET: u16 = 1019;
pub const CMD_DISP_BOTH: u16 = 1020;
pub const CMD_DISP_SPEED: u16 = 1021;
pub const CMD_DISP_GRAPH: u16 = 1022;
pub const CMD_DISP_DOWNLOAD: u16 = 1023;
pub const CMD_TOGGLE_ROW_ORDER: u16 = 1024;
pub const CMD_THEME_AUTO: u16 = 1025;
pub const CMD_THEME_DARK: u16 = 1026;
pub const CMD_THEME_LIGHT: u16 = 1027;
pub const CMD_POS_LEFT: u16 = 1030;
pub const CMD_POS_RIGHT: u16 = 1031;
pub const CMD_POS_FLOAT: u16 = 1032;
pub const CMD_TOGGLE_AUTOSTART: u16 = 1040;
pub const CMD_EXIT: u16 = 1099;

pub struct TrayIcon {
    hwnd: HWND,
    icon: HICON,
    added: bool,
    last_tip: String,
}

impl TrayIcon {
    pub fn new(hwnd: HWND) -> Self {
        let icon = create_app_icon();
        let mut s = Self {
            hwnd,
            icon,
            added: false,
            last_tip: String::new(),
        };
        s.add();
        s
    }

    pub fn add(&mut self) {
        let nid = self.build_nid("SudutWork — Monitor Jaringan");
        // SAFETY: Standard Win32 Shell_NotifyIconW call on the UI thread.
        unsafe {
            self.added = Shell_NotifyIconW(NIM_ADD, &nid).as_bool();
        }
    }

    pub fn update_tooltip(&mut self, tip: &str) {
        if !self.added || self.last_tip == tip {
            return;
        }
        self.last_tip.clear();
        self.last_tip.push_str(tip);
        let mut nid = self.build_nid(tip);
        nid.uFlags = NIF_TIP;
        // SAFETY: Updating tooltip text on an active tray icon.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn build_nid(&self, tip: &str) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        let utf16: Vec<u16> = tip.encode_utf16().take(127).collect();
        for (i, ch) in utf16.into_iter().enumerate() {
            nid.szTip[i] = ch;
        }
        nid
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        // SAFETY: Removing tray icon and destroying our owned HICON handle.
        unsafe {
            if self.added {
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: 1,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.icon.0.is_null() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

fn wide_str(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub fn show_context_menu(hwnd: HWND, cfg: &AppConfig, autostart: bool) {
    // SAFETY: Standard Win32 popup menu creation, display, and cleanup on UI thread.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        let add_item = |id: u16, text: &str, checked: bool| {
            let w = wide_str(text);
            let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
            let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(w.as_ptr()));
        };

        add_item(CMD_OPEN_MONITOR, "Buka Monitor", false);
        add_item(CMD_OPEN_HISTORY, "Riwayat Pemakaian & Aplikasi...", false);
        add_item(CMD_OPEN_SETTINGS, "Setting SudutWork...", false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(CMD_UNIT_MB, "Satuan: MB/s", cfg.unit_mode == UnitMode::MbPerSec);
        add_item(
            CMD_UNIT_AUTOBYTES,
            "Satuan: Auto B/s (KB/MB)",
            cfg.unit_mode == UnitMode::AutoBytes,
        );
        add_item(
            CMD_UNIT_AUTOBITS,
            "Satuan: Mbps (Bit/s)",
            cfg.unit_mode == UnitMode::AutoBits,
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(
            CMD_TOGGLE_WIDGET,
            "Tampilkan Widget di Taskbar",
            cfg.show_taskbar_widget,
        );
        add_item(
            CMD_DISP_BOTH,
            "Tampilan: Lengkap (Angka + Grafik)",
            cfg.display_mode == TaskbarDisplayMode::Both,
        );
        add_item(
            CMD_DISP_SPEED,
            "Tampilan: Angka Kecepatan Saja",
            cfg.display_mode == TaskbarDisplayMode::SpeedOnly,
        );
        add_item(
            CMD_DISP_GRAPH,
            "Tampilan: Grafik Saja",
            cfg.display_mode == TaskbarDisplayMode::GraphOnly,
        );
        add_item(
            CMD_DISP_DOWNLOAD,
            "Tampilan: Unduh Saja (1 Baris)",
            cfg.display_mode == TaskbarDisplayMode::DownloadOnly,
        );
        add_item(
            CMD_TOGGLE_ROW_ORDER,
            "Letak: Unduh di Atas (▼ atas)",
            cfg.download_on_top,
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(CMD_THEME_AUTO, "Tema: Ikuti Windows (Auto)", cfg.theme_mode == ThemeMode::Auto);
        add_item(CMD_THEME_DARK, "Tema: Gelap", cfg.theme_mode == ThemeMode::Dark);
        add_item(CMD_THEME_LIGHT, "Tema: Terang", cfg.theme_mode == ThemeMode::Light);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(
            CMD_POS_LEFT,
            "Posisi: Kiri Taskbar",
            cfg.position == DockPosition::TaskbarLeft,
        );
        add_item(
            CMD_POS_RIGHT,
            "Posisi: Kanan Taskbar",
            cfg.position == DockPosition::TaskbarRight,
        );
        add_item(
            CMD_POS_FLOAT,
            "Posisi: Mengambang (Bebas)",
            cfg.position == DockPosition::Floating,
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(CMD_TOGGLE_AUTOSTART, "Mulai Bersama Windows", autostart);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        add_item(CMD_EXIT, "Keluar SudutWork", false);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenuEx(
            menu,
            (TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

/// Loads the embedded multi-resolution application icon (resource ID 1) for the system tray.
fn create_app_icon() -> HICON {
    // SAFETY: Loading embedded icon resource #1 from our own executable module.
    unsafe {
        let Ok(hinst) = GetModuleHandleW(None) else {
            return HICON::default();
        };
        LoadImageW(
            hinst,
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            32,
            32,
            LR_DEFAULTCOLOR,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default()
    }
}
