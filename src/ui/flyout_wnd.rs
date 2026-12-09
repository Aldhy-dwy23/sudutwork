use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetWindowRect, HTCAPTION, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW,
    SetWindowPos, WM_CAPTURECHANGED, WM_CLOSE, WM_DPICHANGED, WM_ERASEBKGND, WM_EXITSIZEMOVE,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCLBUTTONDOWN, WM_PAINT,
};

use crate::net::WM_APP_NET_UPDATE;
use crate::ping::PING_IDLE;
use crate::ui::actions::{apply_hue_from_x, execute_flyout_action};
use crate::ui::layout::{FlyoutTab, HitAction};
use crate::ui::state::{APP, current_palette, current_snapshot, lparam_xy_logical};
use crate::ui::window_ops::{close_flyout, invalidate_flyout, refresh_active_apps};

pub unsafe extern "system" fn flyout_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_APP_NET_UPDATE => {
            let need_refresh = APP.with(|cell| {
                cell.try_borrow()
                    .ok()
                    .and_then(|o| {
                        let ui = o.as_ref()?;
                        if !ui.flyout_open || ui.flyout_tab != FlyoutTab::History {
                            return Some(false);
                        }
                        let interval = if ui.app_traffic.is_some() {
                            Duration::from_millis(900)
                        } else {
                            Duration::from_secs(2)
                        };
                        let due = ui
                            .last_apps_refresh
                            .is_none_or(|t| t.elapsed() >= interval);
                        Some(due)
                    })
                    .unwrap_or(false)
            });
            if need_refresh {
                refresh_active_apps();
            }
            invalidate_flyout();
            LRESULT(0)
        }
        WM_CLOSE => {
            close_flyout();
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            let mut rc = RECT::default();
            // SAFETY: Saving dragged floating window position for this session.
            let got = unsafe { GetWindowRect(hwnd, &mut rc).is_ok() };
            if got {
                APP.with(|cell| {
                    if let Ok(mut opt) = cell.try_borrow_mut()
                        && let Some(ui) = opt.as_mut()
                    {
                        ui.flyout_pos = Some((rc.left, rc.top));
                    }
                });
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE.0 as usize {
                close_flyout();
                return LRESULT(0);
            }
            // SAFETY: Default key handling.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_MOUSEMOVE => {
            let mut need_track = false;
            let mut active_drag = None;
            let mut drag_x = 0.0_f32;

            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    let (lx, ly) = lparam_xy_logical(lparam, ui.dpi);
                    ui.flyout_mouse_x = lx;
                    ui.flyout_mouse_y = ly;
                    ui.flyout_hovered =
                        ui.layout
                            .hit_test(ui.flyout_tab, ui.settings_subtab, lx, ly);
                    if !ui.flyout_tracking_mouse {
                        ui.flyout_tracking_mouse = true;
                        need_track = true;
                    }
                    if let Some(d) = ui.hue_drag {
                        active_drag = Some(d);
                        drag_x = lx;
                    }
                }
            });

            if need_track {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: Tracking cursor leave for crisp hover cleanup.
                unsafe {
                    let _ = TrackMouseEvent(&mut tme);
                }
            }

            if let Some(drag) = active_drag {
                apply_hue_from_x(drag, drag_x);
            } else {
                invalidate_flyout();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    ui.flyout_mouse_x = -999.0;
                    ui.flyout_mouse_y = -999.0;
                    ui.flyout_hovered = None;
                    ui.flyout_tracking_mouse = false;
                }
            });
            invalidate_flyout();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let mut action_to_run: Option<(HitAction, f32)> = None;
            let mut start_window_drag = false;
            APP.with(|cell| {
                if let Ok(opt) = cell.try_borrow()
                    && let Some(ui) = opt.as_ref()
                {
                    let (lx, ly) = lparam_xy_logical(lparam, ui.dpi);
                    if let Some(hit) =
                        ui.layout
                            .hit_test(ui.flyout_tab, ui.settings_subtab, lx, ly)
                    {
                        action_to_run = Some((hit, lx));
                    } else if ly <= 48.0 {
                        // Clicking anywhere on the top title bar outside buttons drags the window
                        start_window_drag = true;
                    }
                }
            });

            if let Some((hit, lx)) = action_to_run {
                execute_flyout_action(hwnd, hit, lx);
            } else if start_window_drag {
                // SAFETY: Standard Win32 smooth native titlebar dragging outside RefCell borrow.
                unsafe {
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(
                        hwnd,
                        WM_NCLBUTTONDOWN,
                        WPARAM(HTCAPTION as usize),
                        LPARAM(0),
                    );
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let ended_drag = APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && ui.hue_drag.take().is_some()
                {
                    let _ = ui.cfg.save();
                    return true;
                }
                false
            });
            if ended_drag {
                // SAFETY: Releasing mouse capture after Hue bar drag.
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && ui.hue_drag.take().is_some()
                {
                    let _ = ui.cfg.save();
                }
            });
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    ui.dpi = new_dpi.max(96);
                    ui.flyout_renderer.discard();
                }
            });
            if lparam.0 != 0 {
                // SAFETY: Windows supplies a valid suggested `RECT` pointer in `lparam` on `WM_DPICHANGED`.
                unsafe {
                    let rc = *(lparam.0 as *const RECT);
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            invalidate_flyout();
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    if let Some((_, t)) = &ui.export_feedback
                        && t.elapsed() > Duration::from_secs(4)
                    {
                        ui.export_feedback = None;
                    }
                    let ping_ms = ui
                        .ping_probe
                        .as_ref()
                        .map(|p| p.current_ms())
                        .unwrap_or(PING_IDLE);
                    let feedback = ui.export_feedback.as_ref().map(|(s, _)| s.as_str());
                    if let Some(gfx) = ui.gfx.as_ref() {
                        let snap = current_snapshot(ui);
                        let pal = current_palette(ui);
                        ui.flyout_renderer.paint(
                            hwnd,
                            gfx,
                            &ui.layout,
                            ui.flyout_tab,
                            ui.settings_subtab,
                            &snap,
                            &ui.cfg,
                            &pal,
                            ui.autostart,
                            ui.monitor_count,
                            ping_ms,
                            &ui.active_apps,
                            ui.app_traffic.is_some(),
                            feedback,
                            ui.flyout_hovered,
                            ui.flyout_mouse_x,
                            ui.flyout_mouse_y,
                            ui.dpi,
                        );
                    }
                }
            });
            LRESULT(0)
        }
        // SAFETY: Forwarding unhandled messages to DefWindowProcW.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
