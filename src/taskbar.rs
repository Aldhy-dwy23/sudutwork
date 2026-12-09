use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey,
    RegGetValueW, RegOpenKeyExW,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GetClassNameW, GetForegroundWindow, GetSystemMetrics,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};
use windows::core::{PCWSTR, w};

use crate::config::{AppConfig, DockPosition};

#[derive(Debug, Clone, Copy)]
pub struct TaskbarMetrics {
    pub is_primary: bool,
    pub taskbar_rect: RECT,
    pub tray_notify_rect: Option<RECT>,
    pub monitor_rect: RECT,
    pub dpi: u32,
    pub taskbar_visible: bool,
    pub widgets_enabled: bool,
    pub taskbar_centered: bool,
}

impl TaskbarMetrics {
    pub fn scale(&self) -> f32 {
        (self.dpi.max(96) as f32) / 96.0
    }
}

/// Returns `true` on Windows 11 (build >= 22000), `false` on Windows 10.
pub fn is_windows_11() -> bool {
    // SAFETY: Read-only HKLM lookup of standard Windows `CurrentBuildNumber` string.
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return true;
        }
        let mut buf = [0u16; 32];
        let mut size = std::mem::size_of_val(&buf) as u32;
        let ok = RegGetValueW(
            hkey,
            None,
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !ok {
            return true;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let build = String::from_utf16_lossy(&buf[..len])
            .trim()
            .parse::<u32>()
            .unwrap_or(22000);
        build >= 22000
    }
}

fn read_explorer_dword(value_name: PCWSTR, default: u32) -> u32 {
    // SAFETY: Standard HKCU Explorer\Advanced DWORD lookup.
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return default;
        }
        let mut val: u32 = default;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = RegGetValueW(
            hkey,
            None,
            value_name,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut val as *mut u32 as *mut _),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if ok { val } else { default }
    }
}

fn inspect_taskbar_hwnd(
    tray: HWND,
    is_primary: bool,
    widgets_enabled: bool,
    taskbar_centered: bool,
) -> Option<TaskbarMetrics> {
    // SAFETY: Querying standard Windows shell window geometry and DPI.
    unsafe {
        let mut taskbar_rect = RECT::default();
        if GetWindowRect(tray, &mut taskbar_rect).is_err() {
            return None;
        }

        let monitor = MonitorFromWindow(tray, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let monitor_rect = if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            mi.rcMonitor
        } else {
            taskbar_rect
        };

        let dpi = {
            let d = GetDpiForWindow(tray);
            if d == 0 { 96 } else { d }
        };

        let tray_notify_rect = if is_primary {
            FindWindowExW(tray, None, w!("TrayNotifyWnd"), None)
                .ok()
                .and_then(|h| {
                    if h.0.is_null() {
                        return None;
                    }
                    let mut r = RECT::default();
                    if GetWindowRect(h, &mut r).is_ok() {
                        Some(r)
                    } else {
                        None
                    }
                })
        } else {
            None
        };

        let height = taskbar_rect.bottom - taskbar_rect.top;
        let visible_on_screen = IsWindowVisible(tray).as_bool()
            && height >= 12
            && taskbar_rect.top < monitor_rect.bottom - 4
            && taskbar_rect.bottom > monitor_rect.top + 4;

        Some(TaskbarMetrics {
            is_primary,
            taskbar_rect,
            tray_notify_rect,
            monitor_rect,
            dpi,
            taskbar_visible: visible_on_screen,
            widgets_enabled: is_primary && widgets_enabled,
            taskbar_centered,
        })
    }
}

struct EnumCtx {
    items: Vec<(HWND, bool)>,
}

unsafe extern "system" fn enum_taskbars_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut class_buf = [0u16; 48];
    // SAFETY: Reading top-level window class name and pushing matching taskbar handles into `EnumCtx`.
    unsafe {
        let len = GetClassNameW(hwnd, &mut class_buf) as usize;
        if len > 0 {
            let name = String::from_utf16_lossy(&class_buf[..len]);
            let matched = if name == "Shell_TrayWnd" {
                Some(true)
            } else if name == "Shell_SecondaryTrayWnd" {
                Some(false)
            } else {
                None
            };
            if let Some(is_primary) = matched {
                let ctx = &mut *(lparam.0 as *mut EnumCtx);
                ctx.items.push((hwnd, is_primary));
            }
        }
    }
    BOOL(1)
}

/// Discovers primary (`Shell_TrayWnd`) and all secondary (`Shell_SecondaryTrayWnd`) taskbars.
pub fn enumerate_taskbars() -> Vec<TaskbarMetrics> {
    let mut ctx = EnumCtx {
        items: Vec::with_capacity(4),
    };
    // SAFETY: `EnumWindows` invokes callback synchronously while `ctx` is live on stack.
    unsafe {
        let _ = EnumWindows(
            Some(enum_taskbars_cb),
            LPARAM(&mut ctx as *mut EnumCtx as isize),
        );
    }

    let widgets_enabled = read_explorer_dword(w!("TaskbarDa"), 0) != 0;
    let default_centered = if is_windows_11() { 1 } else { 0 };
    let taskbar_centered = read_explorer_dword(w!("TaskbarAl"), default_centered) != 0;

    let mut out: Vec<TaskbarMetrics> = ctx
        .items
        .into_iter()
        .filter_map(|(h, primary)| {
            inspect_taskbar_hwnd(h, primary, widgets_enabled, taskbar_centered)
        })
        .collect();

    // Primary taskbar always at index 0; secondary monitors sorted left-to-right.
    out.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.taskbar_rect.left.cmp(&b.taskbar_rect.left))
    });
    out
}

/// Returns `(selected_taskbar, total_taskbars_detected)`. Falls back to primary if index is out of range.
pub fn query_taskbar_for_monitor(monitor_index: usize) -> Option<(TaskbarMetrics, usize)> {
    let list = enumerate_taskbars();
    let count = list.len();
    if count == 0 {
        return None;
    }
    let idx = monitor_index.min(count - 1);
    Some((list[idx], count))
}

/// Computes widget target (x, y, width, height) in physical pixels.
pub fn compute_widget_rect(
    cfg: &AppConfig,
    tb: &TaskbarMetrics,
    logical_width: f32,
    logical_height: f32,
) -> (i32, i32, i32, i32) {
    let scale = tb.scale();
    let w = (logical_width * scale).round() as i32;
    let tb_h = (tb.taskbar_rect.bottom - tb.taskbar_rect.top).max(32);
    let h = ((logical_height * scale).round() as i32).min(tb_h).max(28);
    let offset = (cfg.horizontal_offset as f32 * scale).round() as i32;

    match cfg.position {
        DockPosition::TaskbarLeft => {
            let base_pad = if tb.widgets_enabled && tb.taskbar_centered {
                (160.0 * scale).round() as i32
            } else {
                (8.0 * scale).round() as i32
            };
            let x = (tb.taskbar_rect.left + base_pad + offset)
                .clamp(tb.taskbar_rect.left + 2, tb.taskbar_rect.right - w - 2);
            let y = tb.taskbar_rect.top + (tb_h - h) / 2;
            (x, y, w, h)
        }
        DockPosition::TaskbarRight => {
            let anchor_right = tb
                .tray_notify_rect
                .map(|r| r.left - (8.0 * scale).round() as i32)
                .unwrap_or(tb.taskbar_rect.right - (120.0 * scale).round() as i32);
            let x = (anchor_right - w + offset)
                .clamp(tb.taskbar_rect.left + 4, tb.taskbar_rect.right - w - 4);
            let y = tb.taskbar_rect.top + (tb_h - h) / 2;
            (x, y, w, h)
        }
        DockPosition::Floating => {
            let (vx, vy, vw, vh) = virtual_screen_bounds();
            let x = cfg.floating_x.clamp(vx, (vx + vw - w).max(vx));
            let y = cfg.floating_y.clamp(vy, (vy + vh - h).max(vy));
            (x, y, w, h)
        }
    }
}

pub fn monitor_work_area_for_hwnd(hwnd: HWND) -> (i32, i32, i32, i32) {
    // SAFETY: Standard Win32 monitor work-area query.
    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let r = mi.rcWork;
            return (
                r.left,
                r.top,
                (r.right - r.left).max(400),
                (r.bottom - r.top).max(300),
            );
        }
    }
    virtual_screen_bounds()
}

pub fn virtual_screen_bounds() -> (i32, i32, i32, i32) {
    // SAFETY: Standard Win32 system metrics queries.
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(800),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(600),
        )
    }
}

/// Returns true if another application is covering the entire taskbar monitor in fullscreen.
pub fn is_fullscreen_covering_taskbar(tb: &TaskbarMetrics) -> bool {
    // SAFETY: Read-only inspection of the foreground window geometry and class name.
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return false;
        }

        let mut fg_pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut fg_pid));
        if fg_pid == GetCurrentProcessId() {
            return false;
        }

        let mut class_buf = [0u16; 64];
        let len = GetClassNameW(fg, &mut class_buf) as usize;
        let class_name = String::from_utf16_lossy(&class_buf[..len]);
        if matches!(
            class_name.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "XamlExplorerHostIslandWindow"
        ) {
            return false;
        }

        let mut fg_rect = RECT::default();
        if GetWindowRect(fg, &mut fg_rect).is_err() {
            return false;
        }

        let m = tb.monitor_rect;
        fg_rect.left <= m.left + 1
            && fg_rect.top <= m.top + 1
            && fg_rect.right >= m.right - 1
            && fg_rect.bottom >= m.bottom - 1
    }
}
