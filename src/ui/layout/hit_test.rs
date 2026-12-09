use crate::config::{DockPosition, IndicatorStyle, TaskbarDisplayMode, ThemeMode, UnitMode};
use crate::i18n::Language;
use crate::theme::ColorPreset;

use super::{FlyoutLayout, FlyoutTab, HitAction, RectF, SettingsSubTab};

impl FlyoutLayout {
    pub fn hit_test(
        &self,
        tab: FlyoutTab,
        subtab: SettingsSubTab,
        x: f32,
        y: f32,
    ) -> Option<HitAction> {
        if self.tab_monitor.contains(x, y) {
            return Some(HitAction::TabMonitor);
        }
        if self.tab_history.contains(x, y) {
            return Some(HitAction::TabHistory);
        }
        if self.tab_settings.contains(x, y) {
            return Some(HitAction::TabSettings);
        }
        if self.btn_close.contains(x, y) {
            return Some(HitAction::CloseFlyout);
        }

        match tab {
            FlyoutTab::Monitor => {
                if self.adapter_pill.contains(x, y) {
                    return Some(HitAction::CycleAdapter);
                }
                if self.reset_btn.contains(x, y) {
                    return Some(HitAction::ResetSession);
                }
                if self.quick_unit.contains(x, y) {
                    return Some(HitAction::QuickUnit);
                }
                if self.quick_display.contains(x, y) {
                    return Some(HitAction::QuickDisplayMode);
                }
                if self.quick_pos.contains(x, y) {
                    return Some(HitAction::QuickPosition);
                }
                if self.quick_quit.contains(x, y) {
                    return Some(HitAction::QuitApp);
                }
            }
            FlyoutTab::History => {
                if self.hist_export_btn.contains(x, y) {
                    return Some(HitAction::ExportCsv);
                }
                if self.hist_resmon_btn.contains(x, y) {
                    return Some(HitAction::OpenResourceMonitor);
                }
                if self.hist_refresh_btn.contains(x, y) {
                    return Some(HitAction::RefreshApps);
                }
            }
            FlyoutTab::Settings => {
                for (rect, st) in self.set_subnav_btns.iter().zip(SettingsSubTab::ALL) {
                    if rect.contains(x, y) {
                        return Some(HitAction::SetSettingsSubTab(st));
                    }
                }
                match subtab {
                    SettingsSubTab::Display => {
                        if self.disp_widget_card.contains(x, y) {
                            return Some(HitAction::ToggleTaskbarWidget);
                        }
                        for (rect, mode) in self.display_btns.iter().zip(TaskbarDisplayMode::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetDisplayMode(mode));
                            }
                        }
                        for (rect, style) in self.indicator_btns.iter().zip(IndicatorStyle::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetIndicator(style));
                            }
                        }
                        if self.order_up_btn.contains(x, y) {
                            return Some(HitAction::SetRowOrder(false));
                        }
                        if self.order_dl_btn.contains(x, y) {
                            return Some(HitAction::SetRowOrder(true));
                        }
                        let op_hit = RectF::new(
                            self.opacity_slider.x - 6.0,
                            self.opacity_slider.y - 6.0,
                            self.opacity_slider.w + 12.0,
                            self.opacity_slider.h + 12.0,
                        );
                        if op_hit.contains(x, y) {
                            return Some(HitAction::BarOpacitySlider);
                        }
                        if self.disp_scale_card.contains(x, y) {
                            return Some(HitAction::ToggleGraphScale);
                        }
                    }
                    SettingsSubTab::Color => {
                        for (rect, theme) in self.theme_btns.iter().zip(ThemeMode::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetTheme(theme));
                            }
                        }
                        for (rect, preset) in self.preset_btns.iter().zip(ColorPreset::BUILTIN) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetPreset(preset));
                            }
                        }
                        if self.manual_dl_swatch.contains(x, y) {
                            return Some(HitAction::PickManualDownload);
                        }
                        if self.manual_ul_swatch.contains(x, y) {
                            return Some(HitAction::PickManualUpload);
                        }
                        let dl_hue_hit = RectF::new(
                            self.manual_dl_hue.x - 4.0,
                            self.manual_dl_hue.y - 6.0,
                            self.manual_dl_hue.w + 8.0,
                            self.manual_dl_hue.h + 12.0,
                        );
                        if dl_hue_hit.contains(x, y) {
                            return Some(HitAction::HueDownload);
                        }
                        let ul_hue_hit = RectF::new(
                            self.manual_ul_hue.x - 4.0,
                            self.manual_ul_hue.y - 6.0,
                            self.manual_ul_hue.w + 8.0,
                            self.manual_ul_hue.h + 12.0,
                        );
                        if ul_hue_hit.contains(x, y) {
                            return Some(HitAction::HueUpload);
                        }
                    }
                    SettingsSubTab::System => {
                        for (rect, pos) in self.pos_btns.iter().zip(DockPosition::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetPosition(pos));
                            }
                        }
                        if self.offset_minus.contains(x, y) {
                            return Some(HitAction::OffsetMinus);
                        }
                        if self.offset_plus.contains(x, y) {
                            return Some(HitAction::OffsetPlus);
                        }
                        if self.sys_monitor.contains(x, y) {
                            return Some(HitAction::CycleMonitor);
                        }
                        if self.sys_int_1000.contains(x, y) {
                            return Some(HitAction::SetPollInterval(1000));
                        }
                        if self.sys_int_500.contains(x, y) {
                            return Some(HitAction::SetPollInterval(500));
                        }
                        for (rect, mode) in self.unit_btns.iter().zip(UnitMode::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetUnit(mode));
                            }
                        }
                        for (rect, lang) in self.lang_btns.iter().zip(Language::ALL) {
                            if rect.contains(x, y) {
                                return Some(HitAction::SetLanguage(lang));
                            }
                        }
                        if self.row_ping.contains(x, y) {
                            return Some(HitAction::TogglePing);
                        }
                        if self.row_fullscreen.contains(x, y) {
                            return Some(HitAction::ToggleFullscreenHide);
                        }
                        if self.row_autostart.contains(x, y) {
                            return Some(HitAction::ToggleAutostart);
                        }
                    }
                }
            }
        }
        None
    }
}
