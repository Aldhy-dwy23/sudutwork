use windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F;
use windows::Win32::Graphics::Direct2D::{D2D1_ROUNDED_RECT, ID2D1RenderTarget};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};

use crate::config::AppConfig;
use crate::connections::AppConnSummary;
use crate::format::{format_speed_compact, format_total_bytes};
use crate::i18n::tr;
use crate::metrics::NetworkSnapshot;
use crate::render::context::GraphicsContext;
use crate::render::primitives::{draw_card, draw_pill_button};
use crate::theme::ResolvedPalette;
use crate::ui::layout::{FlyoutLayout, HitAction, RectF};

#[allow(clippy::too_many_arguments)]
pub fn paint_history_tab(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    layout: &FlyoutLayout,
    snap: &NetworkSnapshot,
    cfg: &AppConfig,
    pal: &ResolvedPalette,
    active_apps: &[AppConnSummary],
    etw_live: bool,
    export_feedback: Option<&str>,
    hovered: Option<HitAction>,
    mouse_x: f32,
    mouse_y: f32,
) {
    let usage = &snap.usage;
    let t = tr(cfg.language);

    // 1. Today & This Month Summary Cards
    draw_usage_card(
        rt,
        gfx,
        layout.hist_today_card,
        t.today,
        usage.today.rx_bytes,
        usage.today.tx_bytes,
        pal,
    );
    draw_usage_card(
        rt,
        gfx,
        layout.hist_month_card,
        t.this_month,
        usage.month.rx_bytes,
        usage.month.tx_bytes,
        pal,
    );

    // 2. 7-Day Stacked Bar Chart Card
    draw_card(rt, layout.hist_chart_card, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        t.usage_7d,
        &gfx.fmt_caption,
        RectF::new(
            layout.hist_chart_card.x + 12.0,
            layout.hist_chart_card.y + 6.0,
            175.0,
            16.0,
        ),
        pal.text_muted,
    );

    let max_day_bytes = usage
        .last_7_days
        .iter()
        .map(|d| d.rx_bytes.saturating_add(d.tx_bytes))
        .max()
        .unwrap_or(0)
        .max(1024 * 1024); // >= 1 MB scale floor

    let max_lbl = format_total_bytes(max_day_bytes);
    gfx.draw_text_aligned(
        rt,
        &max_lbl,
        &gfx.fmt_caption,
        RectF::new(
            layout.hist_chart_card.right() - 88.0,
            layout.hist_chart_card.y + 6.0,
            76.0,
            16.0,
        ),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    let plot = layout.hist_chart_plot;
    // Baseline & midline
    // SAFETY: Direct2D horizontal gridlines.
    unsafe {
        if let Ok(grid) = rt.CreateSolidColorBrush(&pal.graph_grid, None) {
            for frac in [0.0_f32, 0.5, 1.0] {
                let y = plot.y + plot.h * frac;
                rt.DrawLine(
                    D2D_POINT_2F { x: plot.x, y },
                    D2D_POINT_2F { x: plot.right(), y },
                    &grid,
                    0.8,
                    None,
                );
            }
        }
    }

    let col_w = plot.w / 7.0;
    let bar_w = (col_w * 0.52).clamp(12.0, 24.0);
    let mut hovered_day: Option<usize> = None;

    for (i, day) in usage.last_7_days.iter().enumerate() {
        let cx = plot.x + col_w * (i as f32 + 0.5);
        let col_rect = RectF::new(plot.x + col_w * i as f32, plot.y, col_w, plot.h + 18.0);
        let is_bar_hov = col_rect.contains(mouse_x, mouse_y);
        if is_bar_hov {
            hovered_day = Some(i);
        }

        let total = day.rx_bytes.saturating_add(day.tx_bytes);
        let total_h = ((total as f64 / max_day_bytes as f64).clamp(0.0, 1.0) as f32) * plot.h;
        let dl_h = ((day.rx_bytes as f64 / max_day_bytes as f64).clamp(0.0, 1.0) as f32) * plot.h;
        let ul_h = (total_h - dl_h).max(0.0);

        let bx = cx - bar_w * 0.5;
        // SAFETY: Direct2D stacked rounded bars.
        unsafe {
            if is_bar_hov && let Ok(hb) = rt.CreateSolidColorBrush(&pal.control_bg, None) {
                let bg = D2D1_ROUNDED_RECT {
                    rect: RectF::new(bx - 4.0, plot.y, bar_w + 8.0, plot.h).to_d2d(),
                    radiusX: 4.0,
                    radiusY: 4.0,
                };
                rt.FillRoundedRectangle(&bg, &hb);
            }
            if total > 0 {
                let dl_alpha = if i == 6 || is_bar_hov { 0.95 } else { 0.72 };
                let ul_alpha = if i == 6 || is_bar_hov { 0.92 } else { 0.70 };
                if dl_h >= 1.0
                    && let Ok(b_dl) = rt.CreateSolidColorBrush(&pal.download.to_d2d(dl_alpha), None)
                {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: RectF::new(bx, plot.bottom() - dl_h, bar_w, dl_h).to_d2d(),
                        radiusX: 3.0,
                        radiusY: 3.0,
                    };
                    rt.FillRoundedRectangle(&rr, &b_dl);
                }
                if ul_h >= 1.0
                    && let Ok(b_ul) = rt.CreateSolidColorBrush(&pal.upload.to_d2d(ul_alpha), None)
                {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: RectF::new(bx, plot.bottom() - dl_h - ul_h, bar_w, ul_h).to_d2d(),
                        radiusX: 3.0,
                        radiusY: 3.0,
                    };
                    rt.FillRoundedRectangle(&rr, &b_ul);
                }
            }
        }

        if let Some(d) = day.date {
            let lbl = if i == 6 {
                t.today.to_string()
            } else {
                d.short_label()
            };
            gfx.draw_text_aligned(
                rt,
                &lbl,
                &gfx.fmt_caption,
                RectF::new(plot.x + col_w * i as f32, plot.bottom() + 3.0, col_w, 15.0),
                if i == 6 || is_bar_hov {
                    pal.text_primary
                } else {
                    pal.text_muted
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
        }
    }

    if let Some(idx) = hovered_day {
        let d = usage.last_7_days[idx];
        let date_s = d.date.map(|k| k.short_label()).unwrap_or_default();
        let tip = format!(
            "{date_s} · ↓ {} · ↑ {}",
            format_total_bytes(d.rx_bytes),
            format_total_bytes(d.tx_bytes)
        );
        gfx.draw_text_aligned(
            rt,
            &tip,
            &gfx.fmt_caption,
            RectF::new(
                layout.hist_chart_card.x + 12.0,
                layout.hist_chart_card.y + 6.0,
                layout.hist_chart_card.w - 102.0,
                16.0,
            ),
            pal.text_primary,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
        );
    }

    // 3. Per-App Live Traffic (ETW) or Active TCP & UDP Connections (Portable Fallback)
    draw_card(rt, layout.hist_apps_card, pal, 10.0);
    let apps_title = if etw_live {
        t.apps_live_title
    } else {
        t.apps_conn_title
    };
    gfx.draw_text_tabular(
        rt,
        apps_title,
        &gfx.fmt_caption,
        RectF::new(
            layout.hist_apps_card.x + 12.0,
            layout.hist_apps_card.y + 7.0,
            215.0,
            16.0,
        ),
        pal.text_secondary,
    );
    gfx.draw_text_aligned(
        rt,
        if etw_live {
            t.apps_live_badge
        } else {
            t.apps_conn_badge
        },
        &gfx.fmt_caption,
        RectF::new(
            layout.hist_apps_card.right() - 104.0,
            layout.hist_apps_card.y + 7.0,
            92.0,
            16.0,
        ),
        if etw_live { pal.online_dot } else { pal.text_muted },
        DWRITE_TEXT_ALIGNMENT_TRAILING,
    );

    if active_apps.is_empty() {
        gfx.draw_text_aligned(
            rt,
            t.apps_empty,
            &gfx.fmt_caption,
            RectF::new(
                layout.hist_apps_card.x + 12.0,
                layout.hist_apps_card.y + 72.0,
                layout.hist_apps_card.w - 24.0,
                22.0,
            ),
            pal.text_muted,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
    } else {
        for (idx, app) in active_apps.iter().take(6).enumerate() {
            let ry = layout.hist_apps_card.y + 29.0 + idx as f32 * 23.0;
            if let (Some(dl), Some(ul)) = (app.dl_bps, app.ul_bps) {
                gfx.draw_text_aligned(
                    rt,
                    &app.process_name,
                    &gfx.fmt_body,
                    RectF::new(
                        layout.hist_apps_card.x + 12.0,
                        ry,
                        layout.hist_apps_card.w - 178.0,
                        18.0,
                    ),
                    pal.text_primary,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                );
                let dl_f = format_speed_compact(dl, cfg.unit_mode);
                let ul_f = format_speed_compact(ul, cfg.unit_mode);
                let dl_txt = format!("↓ {} {}", dl_f.value, dl_f.unit);
                let ul_txt = format!("↑ {} {}", ul_f.value, ul_f.unit);
                let dl_col = if dl > 0.0 {
                    pal.download.to_d2d(0.98)
                } else {
                    pal.download.to_d2d(0.72)
                };
                let ul_col = if ul > 0.0 {
                    pal.upload.to_d2d(0.98)
                } else {
                    pal.upload.to_d2d(0.72)
                };
                gfx.draw_text_aligned(
                    rt,
                    &dl_txt,
                    &gfx.fmt_caption,
                    RectF::new(
                        layout.hist_apps_card.right() - 164.0,
                        ry + 1.0,
                        76.0,
                        18.0,
                    ),
                    dl_col,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                );
                gfx.draw_text_aligned(
                    rt,
                    &ul_txt,
                    &gfx.fmt_caption,
                    RectF::new(
                        layout.hist_apps_card.right() - 84.0,
                        ry + 1.0,
                        72.0,
                        18.0,
                    ),
                    ul_col,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                );
            } else {
                gfx.draw_text_aligned(
                    rt,
                    &app.process_name,
                    &gfx.fmt_body,
                    RectF::new(
                        layout.hist_apps_card.x + 12.0,
                        ry,
                        layout.hist_apps_card.w - 134.0,
                        18.0,
                    ),
                    pal.text_primary,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                );
                let conn_str = app.badge_text();
                gfx.draw_text_aligned(
                    rt,
                    &conn_str,
                    &gfx.fmt_caption,
                    RectF::new(
                        layout.hist_apps_card.right() - 122.0,
                        ry + 1.0,
                        110.0,
                        18.0,
                    ),
                    pal.download.to_d2d(0.92),
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                );
            }
        }
    }

    // 4. Bottom Export CSV, Windows Resource Monitor & Refresh Buttons
    let export_lbl = if export_feedback.is_some() {
        t.saved_short
    } else {
        t.export_csv
    };
    draw_pill_button(
        rt,
        gfx,
        layout.hist_export_btn,
        export_lbl,
        export_feedback.is_some(),
        hovered == Some(HitAction::ExportCsv),
        pal,
        8.0,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.hist_resmon_btn,
        "Resource Monitor",
        false,
        hovered == Some(HitAction::OpenResourceMonitor),
        pal,
        8.0,
    );
    draw_pill_button(
        rt,
        gfx,
        layout.hist_refresh_btn,
        t.refresh,
        false,
        hovered == Some(HitAction::RefreshApps),
        pal,
        8.0,
    );
}

fn draw_usage_card(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    rect: RectF,
    title: &str,
    rx_bytes: u64,
    tx_bytes: u64,
    pal: &ResolvedPalette,
) {
    draw_card(rt, rect, pal, 10.0);
    gfx.draw_text_tabular(
        rt,
        title,
        &gfx.fmt_caption,
        RectF::new(rect.x + 12.0, rect.y + 6.0, rect.w - 24.0, 15.0),
        pal.text_muted,
    );
    let total = format_total_bytes(rx_bytes.saturating_add(tx_bytes));
    gfx.draw_text_tabular(
        rt,
        &total,
        &gfx.fmt_title,
        RectF::new(rect.x + 12.0, rect.y + 21.0, rect.w - 24.0, 22.0),
        pal.text_primary,
    );
    let detail = format!("↓ {} · ↑ {}", format_total_bytes(rx_bytes), format_total_bytes(tx_bytes));
    gfx.draw_text_tabular(
        rt,
        &detail,
        &gfx.fmt_caption,
        RectF::new(rect.x + 12.0, rect.bottom() - 20.0, rect.w - 20.0, 15.0),
        pal.text_secondary,
    );
}
