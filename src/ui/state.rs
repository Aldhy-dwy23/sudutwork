use std::cell::RefCell;
use std::time::Instant;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, POINT};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::MARGINS;

use crate::app_traffic::AppTrafficMonitor;
use crate::config::{AppConfig, ThemeMode};
use crate::connections::AppConnSummary;
use crate::metrics::NetworkSnapshot;
use crate::net::NetMonitorHandle;
use crate::ping::PingProbe;
use crate::render::{FlyoutRenderer, GraphicsContext, LayeredBarRenderer};
use crate::theme::ResolvedPalette;
use crate::ui::layout::{FlyoutLayout, FlyoutTab, HitAction, SettingsSubTab};
use crate::ui::tray::TrayIcon;

pub const TIMER_SYNC_TASKBAR: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HueDrag {
    Download,
    Upload,
    Opacity,
}

pub struct DragFloatState {
    pub start_cursor: POINT,
    pub start_win_x: i32,
    pub start_win_y: i32,
    pub moved: bool,
}

pub struct AppUi {
    pub bar_hwnd: HWND,
    pub flyout_hwnd: HWND,
    pub taskbar_created_msg: u32,
    pub show_window_msg: u32,
    pub net: NetMonitorHandle,
    pub cfg: AppConfig,
    pub autostart: bool,
    pub is_dark: bool,
    pub dpi: u32,
    pub monitor_count: usize,
    pub bar_rect: (i32, i32, i32, i32),
    pub bar_visible: bool,
    pub bar_hovered: bool,
    pub bar_tracking_mouse: bool,
    pub float_drag: Option<DragFloatState>,
    pub flyout_open: bool,
    pub flyout_pos: Option<(i32, i32)>,
    pub flyout_tab: FlyoutTab,
    pub settings_subtab: SettingsSubTab,
    pub flyout_mouse_x: f32,
    pub flyout_mouse_y: f32,
    pub flyout_hovered: Option<HitAction>,
    pub flyout_tracking_mouse: bool,
    pub hue_drag: Option<HueDrag>,
    pub modal_open: bool,
    pub layout: FlyoutLayout,
    pub gfx: Option<GraphicsContext>,
    pub bar_renderer: LayeredBarRenderer,
    pub flyout_renderer: FlyoutRenderer,
    pub tray: Option<TrayIcon>,
    pub ping_probe: Option<PingProbe>,
    pub app_traffic: Option<AppTrafficMonitor>,
    pub active_apps: Vec<AppConnSummary>,
    pub last_apps_refresh: Option<Instant>,
    pub export_feedback: Option<(String, Instant)>,
    pub custom_colors_buf: [COLORREF; 16],
}

thread_local! {
    pub static APP: RefCell<Option<AppUi>> = const { RefCell::new(None) };
}

pub fn configure_flyout_dwm(hwnd: HWND, is_dark: bool) {
    // SAFETY: Applying Windows 11 Acrylic backdrop, rounded corners, and dark mode frame attributes.
    unsafe {
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        let dark_val: i32 = if is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of_val(&corner) as u32,
        );

        let backdrop: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const _,
            std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        );
    }
}

pub fn current_snapshot(ui: &AppUi) -> NetworkSnapshot {
    ui.net
        .snapshot
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn effective_is_dark(ui: &AppUi) -> bool {
    match ui.cfg.theme_mode {
        ThemeMode::Auto => ui.is_dark,
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
    }
}

pub fn current_palette(ui: &AppUi) -> ResolvedPalette {
    ResolvedPalette::build(
        effective_is_dark(ui),
        ui.cfg.color_preset,
        ui.cfg.custom_download_rgb(),
        ui.cfg.custom_upload_rgb(),
    )
}

pub fn lparam_xy_logical(lparam: LPARAM, dpi: u32) -> (f32, f32) {
    let px = (lparam.0 & 0xFFFF) as i16 as f32;
    let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    let scale = (dpi.max(96) as f32) / 96.0;
    (px / scale, py / scale)
}
