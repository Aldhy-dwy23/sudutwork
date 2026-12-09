use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::SetCapture;

use crate::config::{AdapterSelection, set_autostart};
use crate::connections::open_resource_monitor;
use crate::i18n::tr;
use crate::ping::PingProbe;
use crate::ui::layout::{FlyoutTab, HitAction};
use crate::ui::state::{APP, HueDrag, configure_flyout_dwm, current_snapshot, effective_is_dark};
use crate::ui::window_ops::{
    close_flyout, invalidate_flyout, refresh_active_apps, render_bar_now, request_quit,
    start_history_tracking, sync_bar_position_and_render,
};

use super::{apply_hue_from_x, run_native_color_picker};

pub fn execute_flyout_action(flyout_hwnd: HWND, hit: HitAction, click_x: f32) {
    match hit {
        HitAction::PickManualDownload => {
            run_native_color_picker(true);
            return;
        }
        HitAction::PickManualUpload => {
            run_native_color_picker(false);
            return;
        }
        HitAction::HueDownload | HitAction::HueUpload | HitAction::BarOpacitySlider => {
            let drag = match hit {
                HitAction::HueDownload => HueDrag::Download,
                HitAction::HueUpload => HueDrag::Upload,
                HitAction::BarOpacitySlider => HueDrag::Opacity,
                _ => unreachable!(),
            };
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut()
                    && let Some(ui) = opt.as_mut()
                {
                    ui.hue_drag = Some(drag);
                }
            });
            // SAFETY: Capturing pointer during slider drag.
            unsafe {
                SetCapture(flyout_hwnd);
            }
            apply_hue_from_x(drag, click_x);
            return;
        }
        HitAction::CloseFlyout => {
            close_flyout();
            return;
        }
        HitAction::QuitApp => {
            request_quit();
            return;
        }
        HitAction::OpenResourceMonitor => {
            open_resource_monitor();
            return;
        }
        HitAction::RefreshApps => {
            refresh_active_apps();
            invalidate_flyout();
            return;
        }
        _ => {}
    }

    let mut need_resync = false;
    let mut need_apps_refresh = false;
    let mut dwm_theme_update: Option<(HWND, bool)> = None;

    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };

        match hit {
            HitAction::TabMonitor => {
                ui.flyout_tab = FlyoutTab::Monitor;
                ui.app_traffic = None;
            }
            HitAction::TabHistory => {
                ui.flyout_tab = FlyoutTab::History;
                need_apps_refresh = true;
            }
            HitAction::TabSettings => {
                ui.flyout_tab = FlyoutTab::Settings;
                ui.app_traffic = None;
            }
            HitAction::SetSettingsSubTab(sub) => {
                ui.settings_subtab = sub;
            }
            HitAction::ExportCsv => {
                let s = tr(ui.cfg.language);
                let msg = match ui.net.export_usage_csv() {
                    Ok(_) => s.saved_desktop.to_string(),
                    Err(_) => s.export_failed.to_string(),
                };
                ui.export_feedback = Some((msg, Instant::now()));
            }
            HitAction::CycleAdapter => {
                let snap = current_snapshot(ui);
                let mut options: Vec<AdapterSelection> =
                    vec![AdapterSelection::Auto, AdapterSelection::All];
                for a in &snap.adapters {
                    options.push(AdapterSelection::Named(a.name.clone()));
                }
                let curr_idx = options
                    .iter()
                    .position(|o| *o == ui.cfg.adapter)
                    .unwrap_or(0);
                let next = options[(curr_idx + 1) % options.len()].clone();
                ui.cfg.adapter = next.clone();
                ui.net.set_adapter(next);
                let _ = ui.cfg.save();
            }
            HitAction::ResetSession => {
                ui.net.request_session_reset();
            }
            HitAction::QuickUnit => {
                ui.cfg.unit_mode = ui.cfg.unit_mode.next();
                let _ = ui.cfg.save();
            }
            HitAction::QuickDisplayMode => {
                ui.cfg.display_mode = ui.cfg.display_mode.next();
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::ToggleTaskbarWidget => {
                ui.cfg.show_taskbar_widget = !ui.cfg.show_taskbar_widget;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::SetDisplayMode(mode) => {
                ui.cfg.display_mode = mode;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::SetIndicator(style) => {
                ui.cfg.indicator_style = style;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::SetRowOrder(dl_on_top) => {
                ui.cfg.download_on_top = dl_on_top;
                let _ = ui.cfg.save();
            }
            HitAction::ToggleGraphScale => {
                ui.cfg.show_graph_scale = !ui.cfg.show_graph_scale;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::QuickPosition => {
                ui.cfg.position = ui.cfg.position.next();
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::SetUnit(mode) => {
                ui.cfg.unit_mode = mode;
                let _ = ui.cfg.save();
            }
            HitAction::SetLanguage(lang) => {
                ui.cfg.language = lang;
                let _ = ui.cfg.save();
            }
            HitAction::SetTheme(theme) => {
                ui.cfg.theme_mode = theme;
                let _ = ui.cfg.save();
                dwm_theme_update = Some((ui.flyout_hwnd, effective_is_dark(ui)));
            }
            HitAction::SetPreset(preset) => {
                ui.cfg.color_preset = preset;
                let _ = ui.cfg.save();
            }
            HitAction::SetPosition(pos) => {
                ui.cfg.position = pos;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::OffsetMinus => {
                ui.cfg.horizontal_offset = (ui.cfg.horizontal_offset - 8).clamp(-400, 800);
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::OffsetPlus => {
                ui.cfg.horizontal_offset = (ui.cfg.horizontal_offset + 8).clamp(-400, 800);
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::CycleMonitor => {
                let total = ui.monitor_count.max(1);
                ui.cfg.monitor_index = (ui.cfg.monitor_index + 1) % total;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::SetPollInterval(next_ms) => {
                ui.cfg.poll_interval_ms = next_ms;
                ui.net.set_poll_interval_ms(next_ms);
                let _ = ui.cfg.save();
            }
            HitAction::TogglePing => {
                ui.cfg.ping_enabled = !ui.cfg.ping_enabled;
                if ui.cfg.ping_enabled {
                    ui.ping_probe = Some(PingProbe::start(
                        ui.cfg.ping_host.clone(),
                        ui.flyout_hwnd,
                    ));
                } else {
                    ui.ping_probe = None;
                }
                let _ = ui.cfg.save();
            }
            HitAction::ToggleFullscreenHide => {
                ui.cfg.hide_on_fullscreen = !ui.cfg.hide_on_fullscreen;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            HitAction::ToggleAutostart => {
                let target = !ui.autostart;
                if set_autostart(target).is_ok() {
                    ui.autostart = target;
                }
            }
            _ => {}
        }
    });

    if let Some((fh, dark)) = dwm_theme_update {
        configure_flyout_dwm(fh, dark);
    }
    if need_apps_refresh {
        start_history_tracking();
    }
    if need_resync {
        sync_bar_position_and_render();
    } else {
        render_bar_now();
    }
    invalidate_flyout();
}
