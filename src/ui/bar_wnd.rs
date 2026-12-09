use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetCursorPos, GetWindowRect, WM_CAPTURECHANGED, WM_COMMAND, WM_DESTROY,
    WM_DPICHANGED, WM_ENDSESSION, WM_ERASEBKGND, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_QUERYENDSESSION, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER,
};

use crate::config::DockPosition;
use crate::format::format_speed_detailed;
use crate::net::WM_APP_NET_UPDATE;
use crate::theme::system_uses_dark_theme;
use crate::ui::actions::handle_command;
use crate::ui::state::{
    APP, DragFloatState, TIMER_SYNC_TASKBAR, configure_flyout_dwm, effective_is_dark,
};
use crate::ui::tray::WM_APP_TRAY;
use crate::ui::window_ops::{
    invalidate_flyout, open_bar_context_menu, open_flyout, render_bar_now,
    sync_bar_position_and_render, toggle_flyout,
};

pub unsafe extern "system" fn bar_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Handle dynamic Explorer restart (`TaskbarCreated`) and second-instance wake-up message
    let (is_taskbar_created, is_show_window) = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|o| {
                o.as_ref().map(|u| {
                    (
                        u.taskbar_created_msg == msg && msg != 0,
                        u.show_window_msg == msg && msg != 0,
                    )
                })
            })
            .unwrap_or((false, false))
    });
    if is_show_window {
        open_flyout(None);
        return LRESULT(0);
    }
    if is_taskbar_created {
        APP.with(|cell| {
            if let Ok(mut opt) = cell.try_borrow_mut()
                && let Some(ui) = opt.as_mut()
                && let Some(tray) = ui.tray.as_mut()
            {
                tray.add(ui.cfg.language);
            }
        });
        sync_bar_position_and_render();
        return LRESULT(0);
    }

    match msg {
        WM_APP_NET_UPDATE => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && let Ok(snap) = ui.net.snapshot.lock()
                    && let Some(tray) = ui.tray.as_mut()
                {
                    let dl = format_speed_detailed(snap.download_bps, ui.cfg.unit_mode).combined();
                    let ul = format_speed_detailed(snap.upload_bps, ui.cfg.unit_mode).combined();
                    tray.update_tooltip(&format!("SudutWork · ↓ {dl} · ↑ {ul}"));
                }
            });
            render_bar_now();
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_SYNC_TASKBAR {
                sync_bar_position_and_render();
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            let mut flyout_update = None;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    let dark = system_uses_dark_theme();
                    if dark != ui.is_dark {
                        ui.is_dark = dark;
                        flyout_update = Some((ui.flyout_hwnd, effective_is_dark(ui)));
                    }
                }
            });
            if let Some((fh, dark)) = flyout_update {
                configure_flyout_dwm(fh, dark);
                render_bar_now();
                invalidate_flyout();
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    ui.dpi = new_dpi.max(96);
                }
            });
            sync_bar_position_and_render();
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut drag_move: Option<(i32, i32)> = None;
            let mut need_track = false;
            let mut hover_changed = false;

            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    if let Some(drag) = ui.float_drag.as_mut() {
                        let mut pt = POINT::default();
                        // SAFETY: Reading cursor position during Floating pill drag.
                        unsafe {
                            let _ = GetCursorPos(&mut pt);
                        }
                        let dx = pt.x - drag.start_cursor.x;
                        let dy = pt.y - drag.start_cursor.y;
                        if dx.abs() > 4 || dy.abs() > 4 {
                            drag.moved = true;
                        }
                        if drag.moved {
                            let nx = drag.start_win_x + dx;
                            let ny = drag.start_win_y + dy;
                            ui.bar_rect.0 = nx;
                            ui.bar_rect.1 = ny;
                            ui.cfg.floating_x = nx;
                            ui.cfg.floating_y = ny;
                            drag_move = Some((nx, ny));
                        }
                    } else {
                        if !ui.bar_hovered {
                            ui.bar_hovered = true;
                            hover_changed = true;
                        }
                        if !ui.bar_tracking_mouse {
                            ui.bar_tracking_mouse = true;
                            need_track = true;
                        }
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
                // SAFETY: Standard TrackMouseEvent on valid HWND.
                unsafe {
                    let _ = TrackMouseEvent(&mut tme);
                }
            }
            if drag_move.is_some() || hover_changed {
                render_bar_now();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    ui.bar_hovered = false;
                    ui.bar_tracking_mouse = false;
                }
            });
            render_bar_now();
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let is_floating = APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && ui.cfg.position == DockPosition::Floating
                {
                    let mut pt = POINT::default();
                    let mut wr = RECT::default();
                    // SAFETY: Reading cursor and window bounds for drag origin.
                    unsafe {
                        let _ = GetCursorPos(&mut pt);
                        let _ = GetWindowRect(hwnd, &mut wr);
                    }
                    ui.float_drag = Some(DragFloatState {
                        start_cursor: pt,
                        start_win_x: wr.left,
                        start_win_y: wr.top,
                        moved: false,
                    });
                    return true;
                }
                false
            });
            if is_floating {
                // SAFETY: Capturing mouse during Floating pill drag.
                unsafe {
                    SetCapture(hwnd);
                }
            } else {
                // Docked taskbar widget has no drag; respond instantaneously on mouse-down.
                toggle_flyout();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let mut was_drag_moved = false;
            let mut had_capture = false;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && let Some(drag) = ui.float_drag.take()
                {
                    had_capture = true;
                    was_drag_moved = drag.moved;
                    if drag.moved {
                        let _ = ui.cfg.save();
                    }
                }
            });
            if had_capture {
                // SAFETY: Releasing mouse capture after Floating pill drag.
                unsafe {
                    let _ = ReleaseCapture();
                }
                if !was_drag_moved {
                    toggle_flyout();
                }
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                    && let Some(drag) = ui.float_drag.take()
                    && drag.moved
                {
                    let _ = ui.cfg.save();
                }
            });
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            open_bar_context_menu();
            LRESULT(0)
        }
        WM_APP_TRAY => {
            let event = (lparam.0 & 0xFFFF) as u32;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => toggle_flyout(),
                WM_RBUTTONUP => open_bar_context_menu(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xFFFF) as u16;
            handle_command(cmd_id);
            LRESULT(0)
        }
        WM_QUERYENDSESSION => {
            APP.with(|cell| {
                if let Ok(opt) = cell.try_borrow()
                    && let Some(ui) = opt.as_ref()
                {
                    ui.net.flush_usage();
                }
            });
            LRESULT(1)
        }
        WM_ENDSESSION => {
            APP.with(|cell| {
                if let Ok(opt) = cell.try_borrow()
                    && let Some(ui) = opt.as_ref()
                {
                    ui.net.flush_usage();
                }
            });
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_DESTROY => LRESULT(0),
        // SAFETY: Forwarding all unhandled messages to DefWindowProcW.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
