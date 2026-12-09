use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, HWND_TOP, HWND_TOPMOST, PostQuitMessage, SW_HIDE, SW_SHOW, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOREDRAW, SWP_NOSIZE, SetForegroundWindow, SetWindowPos,
    ShowWindow,
};

use crate::app_traffic::AppTrafficMonitor;
use crate::config::DockPosition;
use crate::connections::query_top_active_apps;
use crate::ping::PingProbe;
use crate::render::{GraphicsContext, bar_logical_size};
use crate::taskbar::{
    compute_widget_rect, is_fullscreen_covering_taskbar, monitor_work_area_for_hwnd,
    query_taskbar_for_monitor, virtual_screen_bounds,
};
use crate::ui::layout::{FLYOUT_HEIGHT, FLYOUT_WIDTH, FlyoutTab};
use crate::ui::state::{APP, configure_flyout_dwm, current_palette, effective_is_dark};
use crate::ui::tray::show_context_menu;

pub fn render_bar_now() {
    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };
        if !ui.bar_visible {
            return;
        }
        let pal = current_palette(ui);
        let (x, y, w, h) = ui.bar_rect;
        // Borrow snapshot directly under a brief lock — zero cloning of Vec<AdapterInfo>/Strings.
        if let Ok(snap) = ui.net.snapshot.lock() {
            ui.bar_renderer.render_and_present(
                ui.bar_hwnd,
                &snap,
                &ui.cfg,
                &pal,
                ui.bar_hovered,
                ui.flyout_open,
                x,
                y,
                w,
                h,
                ui.dpi,
            );
        }
    });
}

pub fn sync_bar_position_and_render() {
    let mut actions: Option<(HWND, bool, bool, bool)> = None;

    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };
        if ui.float_drag.is_some() {
            return;
        }

        let (lw, lh) = bar_logical_size(&ui.cfg);
        let tb_res = query_taskbar_for_monitor(ui.cfg.monitor_index);
        let (should_show, new_rect, new_dpi, mon_count) = if let Some((tb, count)) = tb_res {
            let fullscreen = ui.cfg.hide_on_fullscreen && is_fullscreen_covering_taskbar(&tb);
            let visible = ui.cfg.show_taskbar_widget
                && match ui.cfg.position {
                    DockPosition::Floating => !fullscreen,
                    DockPosition::TaskbarLeft | DockPosition::TaskbarRight => {
                        tb.taskbar_visible && !fullscreen
                    }
                };
            let rect = compute_widget_rect(&ui.cfg, &tb, lw, lh);
            (visible, rect, tb.dpi, count)
        } else {
            let scale = (ui.dpi.max(96) as f32) / 96.0;
            let w = (lw * scale).round() as i32;
            let h = (lh * scale).round() as i32;
            let (vx, vy, vw, vh) = virtual_screen_bounds();
            let rect = (
                ui.cfg.floating_x.clamp(vx, (vx + vw - w).max(vx)),
                ui.cfg.floating_y.clamp(vy, (vy + vh - h).max(vy)),
                w,
                h,
            );
            (
                ui.cfg.show_taskbar_widget && ui.cfg.position == DockPosition::Floating,
                rect,
                ui.dpi,
                1,
            )
        };

        let was_visible = ui.bar_visible;
        let geometry_changed = ui.bar_rect != new_rect || ui.dpi != new_dpi;
        ui.dpi = new_dpi;
        ui.monitor_count = mon_count;
        ui.bar_rect = new_rect;
        ui.bar_visible = should_show;
        actions = Some((ui.bar_hwnd, was_visible, should_show, geometry_changed));
    });

    // Execute Win32 ShowWindow / SetWindowPos OUTSIDE the RefCell borrow (Anti-Freeze Pillar 2).
    if let Some((hwnd, was_visible, should_show, geometry_changed)) = actions {
        // SAFETY: Valid HWND on UI thread, no borrows held.
        unsafe {
            if should_show {
                // Only repaint on timer if visibility, position/size, or DPI actually changed.
                if !was_visible || geometry_changed {
                    render_bar_now();
                }
                if !was_visible {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            } else if was_visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

pub fn open_flyout(tab: Option<FlyoutTab>) {
    let mut show_params: Option<(HWND, i32, i32, i32, i32, bool)> = None;
    let mut need_apps_refresh = false;

    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };
        if let Some(t) = tab {
            ui.flyout_tab = t;
        }
        if ui.gfx.is_none() {
            ui.gfx = GraphicsContext::new().ok();
        }
        if ui.cfg.ping_enabled && ui.ping_probe.is_none() {
            ui.ping_probe = Some(PingProbe::start(ui.cfg.ping_host.clone(), ui.flyout_hwnd));
        }
        if ui.flyout_tab == FlyoutTab::History {
            need_apps_refresh = true;
        }
        ui.flyout_open = true;
        ui.flyout_hovered = None;
        ui.flyout_mouse_x = -999.0;
        ui.flyout_mouse_y = -999.0;

        let scale = (ui.dpi.max(96) as f32) / 96.0;
        let fw = (FLYOUT_WIDTH * scale).round() as i32;
        let fh = (FLYOUT_HEIGHT * scale).round() as i32;

        let (vx, vy, vw, vh) = virtual_screen_bounds();
        let (fx, fy) = if let Some((saved_x, saved_y)) = ui.flyout_pos {
            (
                saved_x.clamp(vx + 8, (vx + vw - fw - 8).max(vx + 8)),
                saved_y.clamp(vy + 8, (vy + vh - fh - 8).max(vy + 8)),
            )
        } else {
            // Default: centered cleanly on the active monitor's work area like standard desktop apps
            let (mx, my, mw, mh) = monitor_work_area_for_hwnd(ui.bar_hwnd);
            (
                mx + ((mw - fw) / 2).max(8),
                my + ((mh - fh) / 2).max(8),
            )
        };

        show_params = Some((ui.flyout_hwnd, fx, fy, fw, fh, effective_is_dark(ui)));
    });

    if need_apps_refresh {
        start_history_tracking();
    }

    if let Some((hwnd, fx, fy, fw, fh, is_dark)) = show_params {
        configure_flyout_dwm(hwnd, is_dark);
        // SAFETY: Moving & showing floating window outside any RefCell borrow.
        unsafe {
            let _ = SetWindowPos(hwnd, HWND_TOP, fx, fy, fw, fh, Default::default());
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
            let _ = InvalidateRect(hwnd, None, false);
        }
    }
}

pub fn close_flyout() {
    let hwnds = APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return None;
        };
        let ui = opt.as_mut()?;
        if !ui.flyout_open {
            return None;
        }
        ui.flyout_open = false;
        ui.flyout_hovered = None;
        ui.hue_drag = None;
        ui.ping_probe = None;
        ui.app_traffic = None;
        ui.active_apps.clear();
        ui.active_apps.shrink_to_fit();
        ui.last_apps_refresh = None;
        ui.export_feedback = None;
        ui.flyout_renderer.discard();
        ui.gfx = None;
        Some((ui.flyout_hwnd, ui.bar_hwnd, ui.bar_visible))
    });

    if let Some((fly_h, bar_h, bar_vis)) = hwnds {
        // SAFETY: Hiding floating window without disturbing bar_hwnd topmost Z-order (zero blink).
        unsafe {
            let _ = ShowWindow(fly_h, SW_HIDE);
            if bar_vis {
                let _ = SetWindowPos(
                    bar_h,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOREDRAW,
                );
            }
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }
}

pub fn start_history_tracking() {
    let already_running = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| o.as_ref().map(|u| u.app_traffic.is_some()))
            .unwrap_or(false)
    });
    if !already_running && let Some(mon) = AppTrafficMonitor::try_start() {
        APP.with(|cell| {
            if let Ok(mut opt) = cell.try_borrow_mut()
                && let Some(ui) = opt.as_mut()
            {
                ui.app_traffic = Some(mon);
            }
        });
    }
    refresh_active_apps();
}

pub fn refresh_active_apps() {
    let mut sampled_from_etw = false;
    APP.with(|cell| {
        if let Ok(mut opt) = cell.try_borrow_mut()
            && let Some(ui) = opt.as_mut()
            && let Some(mon) = ui.app_traffic.as_mut()
        {
            ui.active_apps = mon.sample_top_apps(6);
            ui.last_apps_refresh = Some(Instant::now());
            sampled_from_etw = true;
        }
    });
    if !sampled_from_etw {
        let apps = query_top_active_apps(6);
        APP.with(|cell| {
            if let Ok(mut opt) = cell.try_borrow_mut()
                && let Some(ui) = opt.as_mut()
            {
                ui.active_apps = apps;
                ui.last_apps_refresh = Some(Instant::now());
            }
        });
    }
}

pub fn toggle_flyout() {
    let is_open = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| o.as_ref().map(|u| u.flyout_open))
            .unwrap_or(false)
    });
    if is_open {
        close_flyout();
    } else {
        open_flyout(None);
    }
}

pub fn invalidate_flyout() {
    let hwnd = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| o.as_ref().filter(|u| u.flyout_open).map(|u| u.flyout_hwnd))
    });
    if let Some(h) = hwnd {
        // SAFETY: Lock-free invalidation of our flyout HWND.
        unsafe {
            let _ = InvalidateRect(h, None, false);
        }
    }
}

pub fn open_bar_context_menu() {
    let info = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| o.as_ref().map(|u| (u.bar_hwnd, u.cfg.clone(), u.autostart)))
    });
    if let Some((hwnd, cfg, autostart)) = info {
        show_context_menu(hwnd, &cfg, autostart);
    }
}

pub fn request_quit() {
    let hwnds = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| o.as_ref().map(|u| (u.bar_hwnd, u.flyout_hwnd)))
    });
    if let Some((bar, fly)) = hwnds {
        // SAFETY: Destroying windows & posting WM_QUIT on UI thread.
        unsafe {
            let _ = DestroyWindow(fly);
            let _ = DestroyWindow(bar);
            PostQuitMessage(0);
        }
    }
}
