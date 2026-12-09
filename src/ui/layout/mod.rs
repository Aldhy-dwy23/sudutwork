mod hit_test;

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

use crate::config::{DockPosition, IndicatorStyle, TaskbarDisplayMode, ThemeMode, UnitMode};
use crate::i18n::{Language, tr};
use crate::theme::ColorPreset;

pub const FLYOUT_WIDTH: f32 = 400.0;
pub const FLYOUT_HEIGHT: f32 = 516.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlyoutTab {
    Monitor,
    History,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsSubTab {
    #[default]
    Display,
    Color,
    System,
}

impl SettingsSubTab {
    pub const ALL: [SettingsSubTab; 3] = [
        SettingsSubTab::Display,
        SettingsSubTab::Color,
        SettingsSubTab::System,
    ];

    pub const fn tr_label(self, lang: Language) -> &'static str {
        let s = tr(lang);
        match self {
            SettingsSubTab::Display => s.sub_display,
            SettingsSubTab::Color => s.sub_color,
            SettingsSubTab::System => s.sub_system,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitAction {
    TabMonitor,
    TabHistory,
    TabSettings,
    CloseFlyout,
    // Monitor tab actions
    CycleAdapter,
    ResetSession,
    QuickUnit,
    QuickDisplayMode,
    QuickPosition,
    QuitApp,
    // History tab actions
    ExportCsv,
    OpenResourceMonitor,
    RefreshApps,
    // Setting sub-navigation
    SetSettingsSubTab(SettingsSubTab),
    // Setting -> Display
    ToggleTaskbarWidget,
    SetDisplayMode(TaskbarDisplayMode),
    SetIndicator(IndicatorStyle),
    SetRowOrder(bool),
    BarOpacitySlider,
    ToggleGraphScale,
    // Setting -> Color
    SetTheme(ThemeMode),
    SetPreset(ColorPreset),
    PickManualDownload,
    PickManualUpload,
    HueDownload,
    HueUpload,
    // Setting -> System
    SetUnit(UnitMode),
    SetLanguage(Language),
    SetPosition(DockPosition),
    OffsetMinus,
    OffsetPlus,
    CycleMonitor,
    SetPollInterval(u64),
    TogglePing,
    ToggleFullscreenHide,
    ToggleAutostart,
}

#[derive(Debug, Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn right(self) -> f32 {
        self.x + self.w
    }

    pub const fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }

    pub const fn to_d2d(self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }

    pub fn x_ratio(self, px: f32) -> f32 {
        if self.w <= 1.0 {
            0.0
        } else {
            ((px - self.x) / self.w).clamp(0.0, 1.0)
        }
    }
}

/// Shared geometry for both rendering and click/hover hit-testing (1:1 visual == hitbox sync).
#[derive(Debug, Clone, Copy)]
pub struct FlyoutLayout {
    // Header segmented tab track & close
    pub header_tabs_track: RectF,
    pub tab_monitor: RectF,
    pub tab_history: RectF,
    pub tab_settings: RectF,
    pub btn_close: RectF,
    // Monitor tab
    pub adapter_pill: RectF,
    pub reset_btn: RectF,
    pub card_download: RectF,
    pub card_upload: RectF,
    pub graph_card: RectF,
    pub graph_plot: RectF,
    pub session_strip: RectF,
    pub quick_unit: RectF,
    pub quick_display: RectF,
    pub quick_pos: RectF,
    pub quick_quit: RectF,
    // History tab
    pub hist_today_card: RectF,
    pub hist_month_card: RectF,
    pub hist_chart_card: RectF,
    pub hist_chart_plot: RectF,
    pub hist_apps_card: RectF,
    pub hist_export_btn: RectF,
    pub hist_resmon_btn: RectF,
    pub hist_refresh_btn: RectF,
    // Setting sub-nav
    pub set_subnav_track: RectF,
    pub set_subnav_btns: [RectF; 3],
    // Setting -> Display
    pub disp_widget_card: RectF,
    pub disp_main_card: RectF,
    pub disp_mode_track: RectF,
    pub display_btns: [RectF; 4],
    pub disp_ind_track: RectF,
    pub indicator_btns: [RectF; 5],
    pub disp_order_track: RectF,
    pub order_up_btn: RectF,
    pub order_dl_btn: RectF,
    pub disp_opacity_card: RectF,
    pub opacity_slider: RectF,
    pub disp_scale_card: RectF,
    // Setting -> Color
    pub col_theme_card: RectF,
    pub col_theme_track: RectF,
    pub theme_btns: [RectF; 3],
    pub col_preset_card: RectF,
    pub preset_btns: [RectF; 5],
    pub col_manual_card: RectF,
    pub manual_dl_swatch: RectF,
    pub manual_dl_hue: RectF,
    pub manual_ul_swatch: RectF,
    pub manual_ul_hue: RectF,
    // Setting -> System
    pub sys_pos_card: RectF,
    pub sys_pos_track: RectF,
    pub pos_btns: [RectF; 3],
    pub offset_minus: RectF,
    pub offset_plus: RectF,
    pub sys_monitor: RectF,
    pub sys_int_track: RectF,
    pub sys_int_1000: RectF,
    pub sys_int_500: RectF,
    pub sys_unit_card: RectF,
    pub sys_unit_track: RectF,
    pub unit_btns: [RectF; 3],
    pub sys_lang_card: RectF,
    pub sys_lang_track: RectF,
    pub lang_btns: [RectF; 2],
    pub sys_toggles_card: RectF,
    pub row_ping: RectF,
    pub row_fullscreen: RectF,
    pub row_autostart: RectF,
}

impl FlyoutLayout {
    pub fn build() -> Self {
        let pad = 16.0;
        let inner_w = FLYOUT_WIDTH - pad * 2.0; // 368.0

        // Header segmented tabs track + borderless close button
        let tab_y = 11.0;
        let tab_h = 26.0;
        let btn_close = RectF::new(FLYOUT_WIDTH - pad - 26.0, tab_y, 26.0, tab_h);
        let track_w = 186.0;
        let header_tabs_track = RectF::new(btn_close.x - 8.0 - track_w, tab_y, track_w, tab_h);
        let tw = track_w / 3.0;
        let tab_monitor = RectF::new(header_tabs_track.x, tab_y, tw, tab_h);
        let tab_history = RectF::new(header_tabs_track.x + tw, tab_y, tw, tab_h);
        let tab_settings = RectF::new(header_tabs_track.x + tw * 2.0, tab_y, tw, tab_h);

        // Monitor tab (400 x 476)
        let adapter_pill = RectF::new(pad, 54.0, inner_w - 66.0, 26.0);
        let reset_btn = RectF::new(FLYOUT_WIDTH - pad - 60.0, 54.0, 60.0, 26.0);

        let card_gap = 10.0;
        let card_w = (inner_w - card_gap) / 2.0;
        let card_download = RectF::new(pad, 88.0, card_w, 78.0);
        let card_upload = RectF::new(pad + card_w + card_gap, 88.0, card_w, 78.0);

        let graph_card = RectF::new(pad, 174.0, inner_w, 224.0);
        let graph_plot = RectF::new(
            graph_card.x + 12.0,
            graph_card.y + 24.0,
            graph_card.w - 24.0,
            graph_card.h - 44.0,
        );

        let session_strip = RectF::new(pad, 408.0, inner_w, 44.0);

        let q_y = 464.0;
        let q_h = 34.0;
        let q_gap = 6.0;
        let q_w = (inner_w - q_gap * 3.0) / 4.0;
        let quick_unit = RectF::new(pad, q_y, q_w, q_h);
        let quick_display = RectF::new(pad + (q_w + q_gap), q_y, q_w, q_h);
        let quick_pos = RectF::new(pad + (q_w + q_gap) * 2.0, q_y, q_w, q_h);
        let quick_quit = RectF::new(pad + (q_w + q_gap) * 3.0, q_y, q_w, q_h);

        // History tab (400 x 516)
        let hist_today_card = RectF::new(pad, 56.0, card_w, 64.0);
        let hist_month_card = RectF::new(pad + card_w + card_gap, 56.0, card_w, 64.0);
        let hist_chart_card = RectF::new(pad, 128.0, inner_w, 146.0);
        let hist_chart_plot = RectF::new(
            hist_chart_card.x + 12.0,
            hist_chart_card.y + 24.0,
            hist_chart_card.w - 24.0,
            hist_chart_card.h - 46.0,
        );
        let hist_apps_card = RectF::new(pad, 282.0, inner_w, 172.0);
        let h_gap = 6.0;
        let w_exp = 114.0;
        let w_ref = 84.0;
        let w_res = inner_w - w_exp - w_ref - h_gap * 2.0;
        let hist_export_btn = RectF::new(pad, 464.0, w_exp, 34.0);
        let hist_resmon_btn = RectF::new(hist_export_btn.right() + h_gap, 464.0, w_res, 34.0);
        let hist_refresh_btn = RectF::new(hist_resmon_btn.right() + h_gap, 464.0, w_ref, 34.0);

        // Setting sub-navigation bar
        let set_subnav_track = RectF::new(pad, 56.0, inner_w, 30.0);
        let sub_w = inner_w / 3.0;
        let set_subnav_btns = [
            RectF::new(pad, 56.0, sub_w, 30.0),
            RectF::new(pad + sub_w, 56.0, sub_w, 30.0),
            RectF::new(pad + sub_w * 2.0, 56.0, sub_w, 30.0),
        ];

        // Setting -> Display sub-tab
        let c_pad = 12.0;
        let c_in_x = pad + c_pad;
        let c_in_w = inner_w - c_pad * 2.0; // 344.0

        let disp_widget_card = RectF::new(pad, 96.0, inner_w, 50.0);

        let disp_main_card = RectF::new(pad, 154.0, inner_w, 174.0);
        let disp_mode_track = RectF::new(c_in_x, 182.0, c_in_w, 28.0);
        let dm_w = c_in_w / 4.0;
        let display_btns = [
            RectF::new(c_in_x, 182.0, dm_w, 28.0),
            RectF::new(c_in_x + dm_w, 182.0, dm_w, 28.0),
            RectF::new(c_in_x + dm_w * 2.0, 182.0, dm_w, 28.0),
            RectF::new(c_in_x + dm_w * 3.0, 182.0, dm_w, 28.0),
        ];

        let disp_ind_track = RectF::new(c_in_x, 242.0, c_in_w, 28.0);
        let di_w = c_in_w / 5.0;
        let indicator_btns = [
            RectF::new(c_in_x, 242.0, di_w, 28.0),
            RectF::new(c_in_x + di_w, 242.0, di_w, 28.0),
            RectF::new(c_in_x + di_w * 2.0, 242.0, di_w, 28.0),
            RectF::new(c_in_x + di_w * 3.0, 242.0, di_w, 28.0),
            RectF::new(c_in_x + di_w * 4.0, 242.0, di_w, 28.0),
        ];

        let ord_w = 196.0;
        let disp_order_track = RectF::new(c_in_x + c_in_w - ord_w, 290.0, ord_w, 28.0);
        let order_up_btn = RectF::new(disp_order_track.x, 290.0, ord_w * 0.5, 28.0);
        let order_dl_btn = RectF::new(disp_order_track.x + ord_w * 0.5, 290.0, ord_w * 0.5, 28.0);

        let disp_opacity_card = RectF::new(pad, 336.0, inner_w, 74.0);
        let opacity_slider = RectF::new(c_in_x + 4.0, 383.0, c_in_w - 8.0, 16.0);
        let disp_scale_card = RectF::new(pad, 418.0, inner_w, 50.0);

        // Setting -> Color sub-tab
        let col_theme_card = RectF::new(pad, 96.0, inner_w, 68.0);
        let col_theme_track = RectF::new(c_in_x, 126.0, c_in_w, 28.0);
        let th_w = c_in_w / 3.0;
        let theme_btns = [
            RectF::new(c_in_x, 126.0, th_w, 28.0),
            RectF::new(c_in_x + th_w, 126.0, th_w, 28.0),
            RectF::new(c_in_x + th_w * 2.0, 126.0, th_w, 28.0),
        ];

        let col_preset_card = RectF::new(pad, 174.0, inner_w, 102.0);
        let p_gap = 6.0;
        let p_w = (c_in_w - p_gap * 4.0) / 5.0;
        let p_y = 204.0;
        let preset_btns = [
            RectF::new(c_in_x, p_y, p_w, 58.0),
            RectF::new(c_in_x + (p_w + p_gap), p_y, p_w, 58.0),
            RectF::new(c_in_x + (p_w + p_gap) * 2.0, p_y, p_w, 58.0),
            RectF::new(c_in_x + (p_w + p_gap) * 3.0, p_y, p_w, 58.0),
            RectF::new(c_in_x + (p_w + p_gap) * 4.0, p_y, p_w, 58.0),
        ];

        let col_manual_card = RectF::new(pad, 286.0, inner_w, 134.0);
        let manual_dl_swatch = RectF::new(c_in_x, 322.0, 98.0, 28.0);
        let manual_dl_hue = RectF::new(c_in_x + 108.0, 328.0, c_in_w - 108.0, 16.0);
        let manual_ul_swatch = RectF::new(c_in_x, 376.0, 98.0, 28.0);
        let manual_ul_hue = RectF::new(c_in_x + 108.0, 382.0, c_in_w - 108.0, 16.0);

        // Setting -> System sub-tab
        let sys_pos_card = RectF::new(pad, 96.0, inner_w, 116.0);
        let pos_w = 216.0;
        let sys_pos_track = RectF::new(c_in_x, 124.0, pos_w, 28.0);
        let pb_w = pos_w / 3.0;
        let pos_btns = [
            RectF::new(c_in_x, 124.0, pb_w, 28.0),
            RectF::new(c_in_x + pb_w, 124.0, pb_w, 28.0),
            RectF::new(c_in_x + pb_w * 2.0, 124.0, pb_w, 28.0),
        ];
        let off_right = c_in_x + c_in_w;
        let offset_plus = RectF::new(off_right - 28.0, 124.0, 28.0, 28.0);
        let offset_minus = RectF::new(off_right - 114.0, 124.0, 28.0, 28.0);

        let sys_monitor = RectF::new(c_in_x, 172.0, 152.0, 28.0);
        let sys_int_track = RectF::new(c_in_x + 164.0, 172.0, c_in_w - 164.0, 28.0);
        let iw = sys_int_track.w * 0.5;
        let sys_int_1000 = RectF::new(sys_int_track.x, 172.0, iw, 28.0);
        let sys_int_500 = RectF::new(sys_int_track.x + iw, 172.0, iw, 28.0);

        let sys_unit_card = RectF::new(pad, 220.0, inner_w, 62.0);
        let sys_unit_track = RectF::new(c_in_x, 246.0, c_in_w, 28.0);
        let uw = c_in_w / 3.0;
        let unit_btns = [
            RectF::new(c_in_x, 246.0, uw, 28.0),
            RectF::new(c_in_x + uw, 246.0, uw, 28.0),
            RectF::new(c_in_x + uw * 2.0, 246.0, uw, 28.0),
        ];

        let sys_lang_card = RectF::new(pad, 290.0, inner_w, 46.0);
        let lang_w = 172.0;
        let sys_lang_track = RectF::new(c_in_x + c_in_w - lang_w, 299.0, lang_w, 28.0);
        let lw = lang_w * 0.5;
        let lang_btns = [
            RectF::new(sys_lang_track.x, 299.0, lw, 28.0),
            RectF::new(sys_lang_track.x + lw, 299.0, lw, 28.0),
        ];

        let sys_toggles_card = RectF::new(pad, 344.0, inner_w, 132.0);
        let row_ping = RectF::new(pad, 344.0, inner_w, 44.0);
        let row_fullscreen = RectF::new(pad, 388.0, inner_w, 44.0);
        let row_autostart = RectF::new(pad, 432.0, inner_w, 44.0);

        Self {
            header_tabs_track,
            tab_monitor,
            tab_history,
            tab_settings,
            btn_close,
            adapter_pill,
            reset_btn,
            card_download,
            card_upload,
            graph_card,
            graph_plot,
            session_strip,
            quick_unit,
            quick_display,
            quick_pos,
            quick_quit,
            hist_today_card,
            hist_month_card,
            hist_chart_card,
            hist_chart_plot,
            hist_apps_card,
            hist_export_btn,
            hist_resmon_btn,
            hist_refresh_btn,
            set_subnav_track,
            set_subnav_btns,
            disp_widget_card,
            disp_main_card,
            disp_mode_track,
            display_btns,
            disp_ind_track,
            indicator_btns,
            disp_order_track,
            order_up_btn,
            order_dl_btn,
            disp_opacity_card,
            opacity_slider,
            disp_scale_card,
            col_theme_card,
            col_theme_track,
            theme_btns,
            col_preset_card,
            preset_btns,
            col_manual_card,
            manual_dl_swatch,
            manual_dl_hue,
            manual_ul_swatch,
            manual_ul_hue,
            sys_pos_card,
            sys_pos_track,
            pos_btns,
            offset_minus,
            offset_plus,
            sys_monitor,
            sys_int_track,
            sys_int_1000,
            sys_int_500,
            sys_unit_card,
            sys_unit_track,
            unit_btns,
            sys_lang_card,
            sys_lang_track,
            lang_btns,
            sys_toggles_card,
            row_ping,
            row_fullscreen,
            row_autostart,
        }
    }
}
