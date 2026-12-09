use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::config::{AppConfig, DockPosition, UnitMode};
use crate::i18n::{Language, tr};
use crate::render::context::GraphicsContext;
use crate::render::fluent_controls::{
    draw_row_divider, draw_segment_item, draw_segmented_track, draw_setting_toggle_row,
};
use crate::render::primitives::{draw_card, draw_pill_button};
use crate::theme::ResolvedPalette;
use crate::ui::layout::{FlyoutLayout, HitAction, RectF};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_system_subtab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    autostart: bool,
    monitor_count: usize,
    hovered: Option<HitAction>,
) {
    let t = tr(cfg.language);
    let x0 = layout.sys_pos_card.x + 12.0;
    let x1 = layout.sys_pos_card.right() - 12.0;

    // Card 1: Taskbar Position + Offset X + Monitor + Poll Interval
    draw_card(rt, layout.sys_pos_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.taskbar_pos_sec,
        &gfx.fmt_section,
        RectF::new(x0, 103.0, 160.0, 16.0),
        pal.text_secondary,
    );
    gfx.draw_text_aligned(
        rt,
        t.offset_x,
        &gfx.fmt_caption,
        RectF::new(x1 - 114.0, 103.0, 114.0, 16.0),
        pal.text_secondary,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    draw_segmented_track(rt, layout.sys_pos_track, pal, 7.0);
    for (rect, pos) in layout.pos_btns.iter().zip(DockPosition::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            pos.tr_label(cfg.language),
            cfg.position == pos,
            hovered == Some(HitAction::SetPosition(pos)),
            pal,
            5.0,
        );
    }

    draw_pill_button(
        rt,
        gfx,
        layout.offset_minus,
        "−",
        false,
        hovered == Some(HitAction::OffsetMinus),
        pal,
        6.0,
    );
    let off_label = format!("{:+}", cfg.horizontal_offset);
    gfx.draw_text_aligned(
        rt,
        &off_label,
        &gfx.fmt_body,
        RectF::new(
            layout.offset_minus.right(),
            layout.offset_minus.y,
            layout.offset_plus.x - layout.offset_minus.right(),
            layout.offset_minus.h,
        ),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.offset_plus,
        "+",
        false,
        hovered == Some(HitAction::OffsetPlus),
        pal,
        6.0,
    );

    draw_row_divider(rt, x0, x1, 161.0, pal);

    let mon_total = monitor_count.max(1);
    let mon_idx = cfg.monitor_index.min(mon_total - 1) + 1;
    let mon_lbl = if mon_total == 1 {
        t.monitor_single.to_string()
    } else {
        format!("{} {mon_idx}/{mon_total}", t.monitor_multi_prefix)
    };
    draw_pill_button(
        rt,
        gfx,
        layout.sys_monitor,
        &mon_lbl,
        mon_idx > 1,
        hovered == Some(HitAction::CycleMonitor),
        pal,
        7.0,
    );

    draw_segmented_track(rt, layout.sys_int_track, pal, 7.0);
    draw_segment_item(
        rt,
        gfx,
        layout.sys_int_1000,
        "1000 ms",
        cfg.poll_interval_ms > 500,
        hovered == Some(HitAction::SetPollInterval(1000)),
        pal,
        5.0,
    );
    draw_segment_item(
        rt,
        gfx,
        layout.sys_int_500,
        "500 ms",
        cfg.poll_interval_ms <= 500,
        hovered == Some(HitAction::SetPollInterval(500)),
        pal,
        5.0,
    );

    // Card 2: Speed Unit
    draw_card(rt, layout.sys_unit_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.speed_unit_sec,
        &gfx.fmt_section,
        RectF::new(x0, 227.0, 200.0, 16.0),
        pal.text_secondary,
    );
    draw_segmented_track(rt, layout.sys_unit_track, pal, 7.0);
    for (rect, mode) in layout.unit_btns.iter().zip(UnitMode::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            mode.label(),
            cfg.unit_mode == mode,
            hovered == Some(HitAction::SetUnit(mode)),
            pal,
            5.0,
        );
    }

    // Card 3: Language Switcher (Indonesia / English)
    draw_card(rt, layout.sys_lang_card, pal, 10.0);
    gfx.draw_text_aligned(
        rt,
        t.language_title,
        &gfx.fmt_body_med,
        RectF::new(
            x0,
            layout.sys_lang_card.y,
            162.0,
            layout.sys_lang_card.h,
        ),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    draw_segmented_track(rt, layout.sys_lang_track, pal, 7.0);
    for (rect, lang) in layout.lang_btns.iter().zip(Language::ALL) {
        draw_segment_item(
            rt,
            gfx,
            *rect,
            lang.label(),
            cfg.language == lang,
            hovered == Some(HitAction::SetLanguage(lang)),
            pal,
            5.0,
        );
    }

    // Card 4: Native Windows 11 Toggle Switch Rows
    draw_card(rt, layout.sys_toggles_card, pal, 10.0);
    draw_setting_toggle_row(
        rt,
        gfx,
        layout.row_ping,
        t.ping_title,
        t.ping_desc,
        cfg.ping_enabled,
        hovered == Some(HitAction::TogglePing),
        pal,
    );
    draw_row_divider(rt, x0, x1, layout.row_fullscreen.y, pal);
    draw_setting_toggle_row(
        rt,
        gfx,
        layout.row_fullscreen,
        t.fullscreen_title,
        t.fullscreen_desc,
        cfg.hide_on_fullscreen,
        hovered == Some(HitAction::ToggleFullscreenHide),
        pal,
    );
    draw_row_divider(rt, x0, x1, layout.row_autostart.y, pal);
    draw_setting_toggle_row(
        rt,
        gfx,
        layout.row_autostart,
        t.autostart_title,
        t.autostart_desc,
        autostart,
        hovered == Some(HitAction::ToggleAutostart),
        pal,
    );

    super::paint_version_footer(rt, gfx, pal);
}
