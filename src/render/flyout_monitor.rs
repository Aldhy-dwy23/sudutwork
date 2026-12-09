use windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F;
use windows::Win32::Graphics::Direct2D::ID2D1RenderTarget;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::config::{AdapterSelection, AppConfig};
use crate::format::{format_scale_label, format_speed_detailed, format_total_bytes};
use crate::i18n::tr;
use crate::metrics::{HISTORY_LEN, NetworkSnapshot};
use crate::render::context::GraphicsContext;
use crate::render::primitives::{draw_card, draw_hero_card, draw_pill_button, draw_surface_pill};
use crate::theme::ResolvedPalette;
use crate::ui::layout::{FlyoutLayout, HitAction, RectF};

#[allow(clippy::too_many_arguments)]
pub fn paint_monitor_tab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    snap: &NetworkSnapshot,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    hovered: Option<HitAction>,
    mouse_x: f32,
    mouse_y: f32,
) {
    let t = tr(cfg.language);
    // 1. Adapter switcher pill + Reset button
    let adapter_text = match &cfg.adapter {
        AdapterSelection::Auto => format!("Adapter: Auto ({})", snap.active_adapter_name),
        AdapterSelection::All => t.adapter_all.to_string(),
        AdapterSelection::Named(n) => format!("Adapter: {n}"),
    };
    draw_surface_pill(
        rt,
        layout.adapter_pill,
        hovered == Some(HitAction::CycleAdapter),
        false,
        pal,
        7.0,
    );
    gfx.draw_text_aligned(
        rt,
        &adapter_text,
        &gfx.fmt_caption,
        RectF::new(
            layout.adapter_pill.x + 10.0,
            layout.adapter_pill.y,
            layout.adapter_pill.w - 22.0,
            layout.adapter_pill.h,
        ),
        pal.text_secondary,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    gfx.draw_text_aligned(
        rt,
        "▾",
        &gfx.fmt_caption,
        RectF::new(
            layout.adapter_pill.right() - 18.0,
            layout.adapter_pill.y,
            14.0,
            layout.adapter_pill.h,
        ),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );

    draw_pill_button(
        rt,
        gfx,
        layout.reset_btn,
        t.reset,
        false,
        hovered == Some(HitAction::ResetSession),
        pal,
        7.0,
    );

    // 2. Hero Speed Cards
    let dl_det = format_speed_detailed(snap.download_bps, cfg.unit_mode);
    let ul_det = format_speed_detailed(snap.upload_bps, cfg.unit_mode);
    let dl_peak = format_speed_detailed(snap.peak_download_bps, cfg.unit_mode);
    let ul_peak = format_speed_detailed(snap.peak_upload_bps, cfg.unit_mode);

    draw_hero_card(
        rt,
        gfx,
        layout.card_download,
        t.download,
        false,
        &dl_det.value,
        dl_det.unit,
        &format!("{} {}", t.peak_prefix, dl_peak.combined()),
        pal.download,
        pal,
    );
    draw_hero_card(
        rt,
        gfx,
        layout.card_upload,
        t.upload,
        true,
        &ul_det.value,
        ul_det.unit,
        &format!("{} {}", t.peak_prefix, ul_peak.combined()),
        pal.upload,
        pal,
    );

    // 3. 60s Dual-Series Graph Card
    draw_card(rt, layout.graph_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.activity_60s,
        &gfx.fmt_caption,
        RectF::new(
            layout.graph_card.x + 12.0,
            layout.graph_card.y + 6.0,
            140.0,
            16.0,
        ),
        pal.text_muted,
    );
    let scale_lbl = format_scale_label(snap.graph_scale_bps, cfg.unit_mode);
    gfx.draw_text_aligned(
        rt,
        &scale_lbl,
        &gfx.fmt_caption,
        RectF::new(
            layout.graph_card.right() - 88.0,
            layout.graph_card.y + 6.0,
            76.0,
            16.0,
        ),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    // SAFETY: Direct2D horizontal gridlines on UI thread.
    unsafe {
        if let Ok(grid) = rt.CreateSolidColorBrush(&pal.graph_grid, None) {
            for frac in [0.0_f32, 0.5, 1.0] {
                let y = layout.graph_plot.y + layout.graph_plot.h * frac;
                rt.DrawLine(
                    D2D_POINT_2F {
                        x: layout.graph_plot.x,
                        y,
                    },
                    D2D_POINT_2F {
                        x: layout.graph_plot.right(),
                        y,
                    },
                    &grid,
                    0.8,
                    None,
                );
            }
        }
    }

    // SAFETY: Direct2D solid brush for 60s dual-series curves.
    unsafe {
        if let Ok(curve_brush) = rt.CreateSolidColorBrush(&pal.download.to_d2d(1.0), None) {
            gfx.draw_series_curve_cached(
                rt,
                &curve_brush,
                layout.graph_plot,
                &snap.history,
                false,
                snap.graph_scale_bps,
                pal.download,
                1.8,
                0.28,
                0.96,
            );
            gfx.draw_series_curve_cached(
                rt,
                &curve_brush,
                layout.graph_plot,
                &snap.history,
                true,
                snap.graph_scale_bps,
                pal.upload,
                1.4,
                0.10,
                0.88,
            );
        }
    }

    // Interactive hover crosshair on 60s graph
    if layout.graph_plot.contains(mouse_x, mouse_y) {
        let ratio = layout.graph_plot.x_ratio(mouse_x);
        let idx = ((ratio * (HISTORY_LEN - 1) as f32).round() as usize).min(HISTORY_LEN - 1);
        let sample = snap.history[idx];
        let cx =
            layout.graph_plot.x + (idx as f32 / (HISTORY_LEN - 1) as f32) * layout.graph_plot.w;
        // SAFETY: Direct2D crosshair line.
        unsafe {
            if let Ok(line_b) = rt.CreateSolidColorBrush(&pal.text_muted, None) {
                rt.DrawLine(
                    D2D_POINT_2F {
                        x: cx,
                        y: layout.graph_plot.y,
                    },
                    D2D_POINT_2F {
                        x: cx,
                        y: layout.graph_plot.bottom(),
                    },
                    &line_b,
                    0.9,
                    None,
                );
            }
        }
        let hover_dl = format_speed_detailed(sample.download_bps, cfg.unit_mode).combined();
        let hover_ul = format_speed_detailed(sample.upload_bps, cfg.unit_mode).combined();
        let secs_ago = HISTORY_LEN - 1 - idx;
        let tip = format!(
            "-{secs_ago}{} · ↓ {hover_dl} · ↑ {hover_ul}",
            t.sec_unit_short
        );
        gfx.draw_text_aligned(
            rt,
            &tip,
            &gfx.fmt_caption,
            RectF::new(
                layout.graph_card.x + 12.0,
                layout.graph_card.bottom() - 18.0,
                layout.graph_card.w - 24.0,
                15.0,
            ),
            pal.text_secondary,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
    } else {
        gfx.draw_text_tabular(
            rt,
            t.ago_60s,
            &gfx.fmt_caption,
            RectF::new(
                layout.graph_card.x + 12.0,
                layout.graph_card.bottom() - 18.0,
                70.0,
                15.0,
            ),
            pal.text_muted,
        );
        gfx.draw_text_aligned(
            rt,
            t.now,
            &gfx.fmt_caption,
            RectF::new(
                layout.graph_card.right() - 82.0,
                layout.graph_card.bottom() - 18.0,
                70.0,
                15.0,
            ),
            pal.text_muted,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
        );
    }

    // 4. Session + Today Strip (2 tidy rows inside session_strip)
    draw_card(rt, layout.session_strip, pal, 8.0);
    let half_h = layout.session_strip.h * 0.5;
    let r1_y = layout.session_strip.y + 1.0;
    let r2_y = layout.session_strip.y + half_h - 1.0;

    gfx.draw_text_tabular(
        rt,
        t.session,
        &gfx.fmt_caption,
        RectF::new(layout.session_strip.x + 12.0, r1_y, 58.0, half_h),
        pal.text_muted,
    );
    let rx_str = format!("↓ {}", format_total_bytes(snap.session_rx_bytes));
    let tx_str = format!("↑ {}", format_total_bytes(snap.session_tx_bytes));
    let ul_col_x = layout.session_strip.right() - 12.0 - 122.0;
    let dl_col_x = ul_col_x - 122.0;
    gfx.draw_text_aligned(
        rt,
        &rx_str,
        &gfx.fmt_caption,
        RectF::new(dl_col_x, r1_y, 116.0, half_h),
        pal.download.to_d2d(0.95),
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );
    gfx.draw_text_aligned(
        rt,
        &tx_str,
        &gfx.fmt_caption,
        RectF::new(ul_col_x, r1_y, 122.0, half_h),
        pal.upload.to_d2d(0.95),
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    gfx.draw_text_tabular(
        rt,
        t.today,
        &gfx.fmt_caption,
        RectF::new(layout.session_strip.x + 12.0, r2_y, 58.0, half_h),
        pal.text_muted,
    );
    let today_dl = format!("↓ {}", format_total_bytes(snap.usage.today.rx_bytes));
    let today_ul = format!("↑ {}", format_total_bytes(snap.usage.today.tx_bytes));
    gfx.draw_text_aligned(
        rt,
        &today_dl,
        &gfx.fmt_caption,
        RectF::new(dl_col_x, r2_y, 116.0, half_h),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );
    gfx.draw_text_aligned(
        rt,
        &today_ul,
        &gfx.fmt_caption,
        RectF::new(ul_col_x, r2_y, 122.0, half_h),
        pal.text_secondary,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    // 5. Quick controls strip
    draw_pill_button(
        rt,
        gfx,
        layout.quick_unit,
        cfg.unit_mode.label(),
        false,
        hovered == Some(HitAction::QuickUnit),
        pal,
        8.0,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.quick_display,
        cfg.display_mode.tr_label(cfg.language),
        cfg.display_mode.has_graph(),
        hovered == Some(HitAction::QuickDisplayMode),
        pal,
        8.0,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.quick_pos,
        cfg.position.tr_label(cfg.language),
        false,
        hovered == Some(HitAction::QuickPosition),
        pal,
        8.0,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.quick_quit,
        t.quit,
        false,
        hovered == Some(HitAction::QuitApp),
        pal,
        8.0,
    );
}
