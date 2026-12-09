use windows::Win32::Foundation::COLORREF;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, ChangeWindowMessageFilterEx, CreateWindowExW, DispatchMessageW,
    GetMessageW, HICON, IDC_ARROW, IMAGE_ICON, KillTimer, LR_DEFAULTSIZE, LR_SHARED, LoadCursorW,
    LoadImageW, MSG, MSGFLT_ALLOW, RegisterClassExW, RegisterWindowMessageW, SetTimer,
    TranslateMessage, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

use crate::SHOW_WINDOW_MSG_NAME;
use crate::autostart::is_autostart_enabled;
use crate::config::{AppConfig, ThemeMode};
use crate::error::Result;
use crate::net::NetMonitorHandle;
use crate::render::{FlyoutRenderer, LayeredBarRenderer};
use crate::theme::system_uses_dark_theme;
use crate::ui::bar_wnd::bar_wndproc;
use crate::ui::flyout_wnd::flyout_wndproc;
use crate::ui::layout::{FLYOUT_HEIGHT, FLYOUT_WIDTH, FlyoutLayout, FlyoutTab, SettingsSubTab};
use crate::ui::state::{APP, AppUi, TIMER_SYNC_TASKBAR, configure_flyout_dwm};
use crate::ui::tray::TrayIcon;
use crate::ui::window_ops::{open_flyout, sync_bar_position_and_render};

pub fn run(open_window_on_start: bool) -> Result<()> {
    let cfg = AppConfig::load();
    let autostart = is_autostart_enabled();
    let is_dark = system_uses_dark_theme();
    let bar_renderer = LayeredBarRenderer::new();
    let flyout_renderer = FlyoutRenderer::new();
    let net = NetMonitorHandle::start(cfg.adapter.clone(), cfg.poll_interval_ms);

    // SAFETY: Standard Win32 window class registration and window creation on main thread.
    let (bar_hwnd, flyout_hwnd, taskbar_created_msg, show_window_msg) = unsafe {
        let hinst = GetModuleHandleW(None)?;
        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let app_icon = LoadImageW(
            hinst,
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let app_icon_sm = LoadImageW(
            hinst,
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            16,
            16,
            LR_SHARED,
        )
        .map(|h| HICON(h.0))
        .unwrap_or(app_icon);

        let bar_cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(bar_wndproc),
            hInstance: hinst.into(),
            hIcon: app_icon,
            hIconSm: app_icon_sm,
            hCursor: cursor,
            lpszClassName: w!("SudutWorkBarClass"),
            ..Default::default()
        };
        RegisterClassExW(&bar_cls);

        let fly_cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(flyout_wndproc),
            hInstance: hinst.into(),
            hIcon: app_icon,
            hIconSm: app_icon_sm,
            hCursor: cursor,
            lpszClassName: w!("SudutWorkFlyoutClass"),
            ..Default::default()
        };
        RegisterClassExW(&fly_cls);

        let bar_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            w!("SudutWorkBarClass"),
            w!("SudutWork"),
            WS_POPUP,
            0,
            0,
            166,
            40,
            None,
            None,
            hinst,
            None,
        )?;

        let flyout_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("SudutWorkFlyoutClass"),
            w!("SudutWork"),
            WS_POPUP,
            0,
            0,
            FLYOUT_WIDTH as i32,
            FLYOUT_HEIGHT as i32,
            None,
            None,
            hinst,
            None,
        )?;

        let init_dark = match cfg.theme_mode {
            ThemeMode::Auto => is_dark,
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        };
        configure_flyout_dwm(flyout_hwnd, init_dark);

        let taskbar_created_msg = RegisterWindowMessageW(w!("TaskbarCreated"));
        let show_window_msg = RegisterWindowMessageW(SHOW_WINDOW_MSG_NAME);
        if show_window_msg != 0 {
            // Allow standard-user Desktop shortcut clicks to wake an elevated instance cleanly.
            let _ = ChangeWindowMessageFilterEx(bar_hwnd, show_window_msg, MSGFLT_ALLOW, None);
        }
        (bar_hwnd, flyout_hwnd, taskbar_created_msg, show_window_msg)
    };

    net.set_notify_hwnds(bar_hwnd, flyout_hwnd);
    let tray = TrayIcon::new(bar_hwnd, cfg.language);

    let initial_dpi = {
        // SAFETY: Querying initial DPI of the created window.
        let d = unsafe { GetDpiForWindow(bar_hwnd) };
        if d == 0 { 96 } else { d }
    };

    let state = AppUi {
        bar_hwnd,
        flyout_hwnd,
        taskbar_created_msg,
        show_window_msg,
        net,
        cfg,
        autostart,
        is_dark,
        dpi: initial_dpi,
        monitor_count: 1,
        bar_rect: (8, 0, 166, 40),
        bar_visible: false,
        bar_hovered: false,
        bar_tracking_mouse: false,
        float_drag: None,
        flyout_open: false,
        flyout_pos: None,
        flyout_tab: FlyoutTab::Monitor,
        settings_subtab: SettingsSubTab::Display,
        flyout_mouse_x: -999.0,
        flyout_mouse_y: -999.0,
        flyout_hovered: None,
        flyout_tracking_mouse: false,
        hue_drag: None,
        modal_open: false,
        layout: FlyoutLayout::build(),
        gfx: None,
        bar_renderer,
        flyout_renderer,
        tray: Some(tray),
        ping_probe: None,
        app_traffic: None,
        active_apps: Vec::new(),
        last_apps_refresh: None,
        export_feedback: None,
        custom_colors_buf: [COLORREF(0x0040_4040); 16],
    };

    APP.with(|cell| {
        *cell.borrow_mut() = Some(state);
    });

    sync_bar_position_and_render();
    if open_window_on_start {
        open_flyout(None);
    }

    // SAFETY: Trim one-time startup pages so idle working set stays ultra-lean.
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }

    // SAFETY: Periodic 450ms timer to keep taskbar docking & fullscreen auto-hide synchronized.
    unsafe {
        SetTimer(bar_hwnd, TIMER_SYNC_TASKBAR, 450, None);
    }

    // SAFETY: Running main thread Win32 message loop until WM_QUIT.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = KillTimer(bar_hwnd, TIMER_SYNC_TASKBAR);
    }

    // Clean shutdown
    APP.with(|cell| {
        if let Some(mut ui) = cell.borrow_mut().take() {
            ui.net.stop();
            ui.tray.take();
        }
    });

    Ok(())
}
