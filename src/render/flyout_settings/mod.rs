mod system;

use windows::Win32::Graphics::Direct2D::{D2D1_ROUNDED_RECT, ID2D1RenderTarget};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::config::{AppConfig, IndicatorStyle, TaskbarDisplayMode, ThemeMode};
use crate::i18n::tr;
use crate::render::context::GraphicsContext;
use crate::render::fluent_controls::{
    draw_row_divider, draw_segment_item, draw_segmented_track, draw_setting_toggle_row,
};
use crate::render::primitives::{
    draw_card, draw_manual_color_row, draw_opacity_slider, draw_surface_pill,
};
use crate::theme::{ColorPreset, ResolvedPalette};
use crate::ui::layout::{FLYOUT_WIDTH, FlyoutLayout, HitAction, RectF, SettingsSubTab};

#[allow(clippy::too_many_arguments)]
pub fn paint_settings_tab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    subtab: SettingsSubTab,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    autostart: bool,
    monitor_count: usize,
    hovered: Option<HitAction>,
) {
    // Sub-navigation segmented bar (Display | Colors | System)
    draw_segmented_track(rt, layout.set_subnav_track, pal, 8.0);
    for (rect, st) in layout.set_subnav_btns.iter().zip(SettingsSubTab::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            st.tr_label(cfg.language),
            subtab == st,
            hovered == Some(HitAction::SetSettingsSubTab(st)),
            pal,
            6.0,
        );
    }

    match subtab {
        SettingsSubTab::Display => paint_display_subtab(rt, gfx, layout, cfg, pal, hovered),
        SettingsSubTab::Color => paint_color_subtab(rt, gfx, layout, cfg, pal, hovered),
        SettingsSubTab::System => system::paint_system_subtab(
            rt,
            gfx,
            layout,
            cfg,
            pal,
            autostart,
            monitor_count,
            hovered,
        ),
    }
}

fn paint_display_subtab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    hovered: Option<HitAction>,
) {
    let t = tr(cfg.language);
    let x0 = layout.disp_main_card.x + 12.0;
    let x1 = layout.disp_main_card.right() - 12.0;

    // Card 0: Master toggle for Widget di Taskbar
    draw_card(rt, layout.disp_widget_card, pal, 10.0);
    draw_setting_toggle_row(
        rt,
        gfx,
        layout.disp_widget_card,
        t.widget_toggle_title,
        t.widget_toggle_desc,
        cfg.show_taskbar_widget,
        hovered == Some(HitAction::ToggleTaskbarWidget),
        pal,
    );

    // Card 1: Display Mode + Indicator + Top Row
    draw_card(rt, layout.disp_main_card, pal, 10.0);

    gfx.draw_text_tabular(
        rt,
        t.display_mode_sec,
        &gfx.fmt_section,
        RectF::new(x0, 162.0, 200.0, 16.0),
        pal.text_secondary,
    );
    draw_segmented_track(rt, layout.disp_mode_track, pal, 7.0);
    for (rect, mode) in layout.display_btns.iter().zip(TaskbarDisplayMode::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            mode.tr_label(cfg.language),
            cfg.display_mode == mode,
            hovered == Some(HitAction::SetDisplayMode(mode)),
            pal,
            5.0,
        );
    }

    draw_row_divider(rt, x0, x1, 217.0, pal);

    gfx.draw_text_tabular(
        rt,
        t.indicator_sec,
        &gfx.fmt_section,
        RectF::new(x0, 223.0, 200.0, 16.0),
        pal.text_secondary,
    );
    draw_segmented_track(rt, layout.disp_ind_track, pal, 7.0);
    for (rect, style) in layout.indicator_btns.iter().zip(IndicatorStyle::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            style.label(),
            cfg.indicator_style == style,
            hovered == Some(HitAction::SetIndicator(style)),
            pal,
            5.0,
        );
    }

    draw_row_divider(rt, x0, x1, 279.0, pal);

    gfx.draw_text_aligned(
        rt,
        t.top_row,
        &gfx.fmt_body_med,
        RectF::new(x0, 290.0, 120.0, 28.0),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    draw_segmented_track(rt, layout.disp_order_track, pal, 7.0);
    draw_segment_item(
        rt,
        gfx,
        layout.order_up_btn,
        t.row_upload,
        !cfg.download_on_top,
        hovered == Some(HitAction::SetRowOrder(false)),
        pal,
        5.0,
    );
    draw_segment_item(
        rt,
        gfx,
        layout.order_dl_btn,
        t.row_download,
        cfg.download_on_top,
        hovered == Some(HitAction::SetRowOrder(true)),
        pal,
        5.0,
    );

    // Card 2: Taskbar Opacity slider
    draw_card(rt, layout.disp_opacity_card, pal, 10.0);
    gfx.draw_text_aligned(
        rt,
        t.opacity_title,
        &gfx.fmt_body_med,
        RectF::new(x0, 344.0, 210.0, 17.0),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    gfx.draw_text_aligned(
        rt,
        t.opacity_desc,
        &gfx.fmt_caption,
        RectF::new(x0, 362.0, 260.0, 15.0),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    let op_lbl = format!("{}%", cfg.bar_opacity.clamp(20, 100));
    gfx.draw_text_aligned(
        rt,
        &op_lbl,
        &gfx.fmt_body_med,
        RectF::new(x1 - 56.0, 346.0, 56.0, 18.0),
        pal.download.to_d2d(0.95),
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );
    draw_opacity_slider(rt, layout.opacity_slider, cfg.bar_opacity, pal);

    // Card 3: Toggle Graph Scale Label
    draw_card(rt, layout.disp_scale_card, pal, 10.0);
    draw_setting_toggle_row(
        rt,
        gfx,
        layout.disp_scale_card,
        t.scale_title,
        t.scale_desc,
        cfg.show_graph_scale,
        hovered == Some(HitAction::ToggleGraphScale),
        pal,
    );

    paint_version_footer(rt, gfx, pal);
}

fn paint_color_subtab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    hovered: Option<HitAction>,
) {
    let t = tr(cfg.language);
    let x0 = layout.col_theme_card.x + 12.0;
    let x1 = layout.col_theme_card.right() - 12.0;

    // Card 1: Theme
    draw_card(rt, layout.col_theme_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.theme_sec,
        &gfx.fmt_section,
        RectF::new(x0, 104.0, 220.0, 16.0),
        pal.text_secondary,
    );
    draw_segmented_track(rt, layout.col_theme_track, pal, 7.0);
    for (rect, theme) in layout.theme_btns.iter().zip(ThemeMode::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            theme.tr_label(cfg.language),
            cfg.theme_mode == theme,
            hovered == Some(HitAction::SetTheme(theme)),
            pal,
            5.0,
        );
    }

    // Card 2: 5 Color Presets
    draw_card(rt, layout.col_preset_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.preset_sec,
        &gfx.fmt_section,
        RectF::new(x0, 182.0, 140.0, 16.0),
        pal.text_secondary,
    );
    let preset_lbl = if cfg.color_preset == ColorPreset::Custom {
        t.preset_custom
    } else {
        cfg.color_preset.label()
    };
    gfx.draw_text_aligned(
        rt,
        preset_lbl,
        &gfx.fmt_caption,
        RectF::new(x1 - 140.0, 182.0, 140.0, 16.0),
        pal.download.to_d2d(0.92),
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    for (rect, preset) in layout.preset_btns.iter().zip(ColorPreset::BUILTIN) {
        let active = cfg.color_preset == preset;
        let is_hov = hovered == Some(HitAction::SetPreset(preset));
        draw_surface_pill(rt, *rect, is_hov, active, pal, 8.0);

        let (dl_c, ul_c) = preset.colors(
            pal.is_dark,
            cfg.custom_download_rgb(),
            cfg.custom_upload_rgb(),
        );
        // SAFETY: Direct2D dual-tone horizontal color swatch pills.
        unsafe {
            let sw_w = 18.0;
            let sw_h = 13.0;
            let cx = rect.x + rect.w * 0.5;
            let sy = rect.y + 13.0;
            if let Ok(b_dl) = rt.CreateSolidColorBrush(&dl_c.to_d2d(1.0), None) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: RectF::new(cx - sw_w - 1.5, sy, sw_w, sw_h).to_d2d(),
                    radiusX: 4.5,
                    radiusY: 4.5,
                };
                rt.FillRoundedRectangle(&rr, &b_dl);
            }
            if let Ok(b_ul) = rt.CreateSolidColorBrush(&ul_c.to_d2d(1.0), None) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: RectF::new(cx + 1.5, sy, sw_w, sw_h).to_d2d(),
                    radiusX: 4.5,
                    radiusY: 4.5,
                };
                rt.FillRoundedRectangle(&rr, &b_ul);
            }
        }
        gfx.draw_text_aligned(
            rt,
            preset.short_label(),
            if active {
                &gfx.fmt_body_med
            } else {
                &gfx.fmt_caption
            },
            RectF::new(rect.x, rect.y + 33.0, rect.w, 16.0),
            if active {
                pal.text_primary
            } else {
                pal.text_secondary
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
    }

    // Card 3: Custom Colors (Download & Upload)
    draw_card(rt, layout.col_manual_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.manual_color_sec,
        &gfx.fmt_section,
        RectF::new(x0, 294.0, 120.0, 16.0),
        pal.text_secondary,
    );
    gfx.draw_text_aligned(
        rt,
        t.manual_color_hint,
        &gfx.fmt_caption,
        RectF::new(x1 - 210.0, 294.0, 210.0, 16.0),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    draw_manual_color_row(
        rt,
        gfx,
        layout.manual_dl_swatch,
        layout.manual_dl_hue,
        t.download,
        pal.download,
        hovered == Some(HitAction::PickManualDownload),
        pal,
    );
    draw_row_divider(rt, x0, x1, 362.0, pal);
    draw_manual_color_row(
        rt,
        gfx,
        layout.manual_ul_swatch,
        layout.manual_ul_hue,
        t.upload,
        pal.upload,
        hovered == Some(HitAction::PickManualUpload),
        pal,
    );

    paint_version_footer(rt, gfx, pal);
}

pub(super) fn paint_version_footer(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    pal: &ResolvedPalette,
) {
    let ver = concat!(
        "SudutWork v",
        env!("CARGO_PKG_VERSION"),
        " · by RareCeh.Dev"
    );
    gfx.draw_text_aligned(
        rt,
        ver,
        &gfx.fmt_caption,
        RectF::new(16.0, 486.0, FLYOUT_WIDTH - 32.0, 16.0),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );
}
