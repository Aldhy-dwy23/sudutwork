mod flyout_actions;

pub use flyout_actions::execute_flyout_action;

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::Controls::Dialogs::{
    CC_ANYCOLOR, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW,
};
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;

use crate::autostart::set_autostart;
use crate::config::{DockPosition, TaskbarDisplayMode, ThemeMode, UnitMode};
use crate::i18n::Language;
use crate::theme::Rgb;
use crate::ui::layout::FlyoutTab;
use crate::ui::state::{APP, HueDrag, configure_flyout_dwm, current_palette, effective_is_dark};
use crate::ui::tray::{
    CMD_DISP_BOTH, CMD_DISP_DOWNLOAD, CMD_DISP_GRAPH, CMD_DISP_SPEED, CMD_EXIT, CMD_LANG_EN,
    CMD_LANG_ID, CMD_OPEN_HISTORY, CMD_OPEN_MONITOR, CMD_OPEN_SETTINGS, CMD_POS_FLOAT,
    CMD_POS_LEFT, CMD_POS_RIGHT, CMD_THEME_AUTO, CMD_THEME_DARK, CMD_THEME_LIGHT,
    CMD_TOGGLE_AUTOSTART, CMD_TOGGLE_ROW_ORDER, CMD_TOGGLE_WIDGET, CMD_UNIT_AUTOBITS,
    CMD_UNIT_AUTOBYTES, CMD_UNIT_MB,
};
use crate::ui::window_ops::{
    invalidate_flyout, open_flyout, render_bar_now, request_quit, sync_bar_position_and_render,
};

pub fn run_native_color_picker(for_download: bool) {
    let picker_setup = APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return None;
        };
        let ui = opt.as_mut()?;
        ui.modal_open = true;
        let current = if for_download {
            current_palette(ui).download
        } else {
            current_palette(ui).upload
        };
        Some((ui.flyout_hwnd, current, ui.custom_colors_buf))
    });

    let Some((owner, current, mut custom_buf)) = picker_setup else {
        return;
    };

    let mut cc = CHOOSECOLORW {
        lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: owner,
        rgbResult: COLORREF(current.to_colorref()),
        lpCustColors: custom_buf.as_mut_ptr(),
        Flags: CC_RGBINIT | CC_FULLOPEN | CC_ANYCOLOR,
        ..Default::default()
    };

    // SAFETY: Running standard Win32 Color Picker outside any RefCell borrow.
    let accepted = unsafe { ChooseColorW(&mut cc).as_bool() };

    APP.with(|cell| {
        if let Ok(mut opt) = cell.try_borrow_mut()
            && let Some(ui) = opt.as_mut()
        {
            ui.modal_open = false;
            ui.custom_colors_buf = custom_buf;
            if accepted {
                let rgb = Rgb::from_colorref(cc.rgbResult.0);
                if for_download {
                    ui.cfg.set_custom_download(rgb);
                } else {
                    ui.cfg.set_custom_upload(rgb);
                }
                let _ = ui.cfg.save();
            }
        }
    });

    // SAFETY: Returning focus to flyout after native modal dialog closes.
    unsafe {
        let _ = SetForegroundWindow(owner);
    }
    render_bar_now();
    invalidate_flyout();
}

pub fn apply_hue_from_x(drag: HueDrag, px: f32) {
    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };
        match drag {
            HueDrag::Opacity => {
                let ratio = ui.layout.opacity_slider.x_ratio(px);
                ui.cfg.bar_opacity = (20.0 + ratio * 80.0).round().clamp(20.0, 100.0) as u8;
            }
            HueDrag::Download | HueDrag::Upload => {
                let is_dark = effective_is_dark(ui);
                let (rect, sat, val) = match drag {
                    HueDrag::Download => (
                        ui.layout.manual_dl_hue,
                        if is_dark { 0.80 } else { 0.86 },
                        if is_dark { 0.96 } else { 0.78 },
                    ),
                    HueDrag::Upload => (
                        ui.layout.manual_ul_hue,
                        if is_dark { 0.82 } else { 0.88 },
                        if is_dark { 0.98 } else { 0.76 },
                    ),
                    HueDrag::Opacity => unreachable!(),
                };
                let hue = rect.x_ratio(px) * 360.0;
                let rgb = Rgb::from_hsv(hue, sat, val);
                match drag {
                    HueDrag::Download => ui.cfg.set_custom_download(rgb),
                    HueDrag::Upload => ui.cfg.set_custom_upload(rgb),
                    HueDrag::Opacity => unreachable!(),
                }
            }
        }
    });
    render_bar_now();
    invalidate_flyout();
}

pub fn handle_command(cmd_id: u16) {
    let mut need_resync = false;
    let mut need_quit = false;
    let mut open_tab: Option<FlyoutTab> = None;
    let mut dwm_theme_update: Option<(HWND, bool)> = None;

    APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return;
        };
        let Some(ui) = opt.as_mut() else {
            return;
        };
        match cmd_id {
            CMD_OPEN_MONITOR => open_tab = Some(FlyoutTab::Monitor),
            CMD_OPEN_HISTORY => open_tab = Some(FlyoutTab::History),
            CMD_OPEN_SETTINGS => open_tab = Some(FlyoutTab::Settings),
            CMD_UNIT_MB => {
                ui.cfg.unit_mode = UnitMode::MbPerSec;
                let _ = ui.cfg.save();
            }
            CMD_UNIT_AUTOBYTES => {
                ui.cfg.unit_mode = UnitMode::AutoBytes;
                let _ = ui.cfg.save();
            }
            CMD_UNIT_AUTOBITS => {
                ui.cfg.unit_mode = UnitMode::AutoBits;
                let _ = ui.cfg.save();
            }
            CMD_TOGGLE_WIDGET => {
                ui.cfg.show_taskbar_widget = !ui.cfg.show_taskbar_widget;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_DISP_BOTH => {
                ui.cfg.display_mode = TaskbarDisplayMode::Both;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_DISP_SPEED => {
                ui.cfg.display_mode = TaskbarDisplayMode::SpeedOnly;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_DISP_GRAPH => {
                ui.cfg.display_mode = TaskbarDisplayMode::GraphOnly;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_DISP_DOWNLOAD => {
                ui.cfg.display_mode = TaskbarDisplayMode::DownloadOnly;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_TOGGLE_ROW_ORDER => {
                ui.cfg.download_on_top = !ui.cfg.download_on_top;
                let _ = ui.cfg.save();
            }
            CMD_THEME_AUTO => {
                ui.cfg.theme_mode = ThemeMode::Auto;
                let _ = ui.cfg.save();
                dwm_theme_update = Some((ui.flyout_hwnd, effective_is_dark(ui)));
            }
            CMD_THEME_DARK => {
                ui.cfg.theme_mode = ThemeMode::Dark;
                let _ = ui.cfg.save();
                dwm_theme_update = Some((ui.flyout_hwnd, true));
            }
            CMD_THEME_LIGHT => {
                ui.cfg.theme_mode = ThemeMode::Light;
                let _ = ui.cfg.save();
                dwm_theme_update = Some((ui.flyout_hwnd, false));
            }
            CMD_LANG_ID => {
                ui.cfg.language = Language::Indonesian;
                let _ = ui.cfg.save();
            }
            CMD_LANG_EN => {
                ui.cfg.language = Language::English;
                let _ = ui.cfg.save();
            }
            CMD_POS_LEFT => {
                ui.cfg.position = DockPosition::TaskbarLeft;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_POS_RIGHT => {
                ui.cfg.position = DockPosition::TaskbarRight;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_POS_FLOAT => {
                ui.cfg.position = DockPosition::Floating;
                let _ = ui.cfg.save();
                need_resync = true;
            }
            CMD_TOGGLE_AUTOSTART => {
                let target = !ui.autostart;
                if set_autostart(target).is_ok() {
                    ui.autostart = target;
                }
            }
            CMD_EXIT => need_quit = true,
            _ => {}
        }
    });

    if need_quit {
        request_quit();
        return;
    }
    if let Some((fh, dark)) = dwm_theme_update {
        configure_flyout_dwm(fh, dark);
    }
    if let Some(tab) = open_tab {
        open_flyout(Some(tab));
    }
    if need_resync {
        sync_bar_position_and_render();
    } else {
        render_bar_now();
    }
    invalidate_flyout();
}
