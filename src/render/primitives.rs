use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D1_GRADIENT_STOP};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT, ID2D1RenderTarget,
};

use crate::render::context::GraphicsContext;
use crate::theme::{ResolvedPalette, Rgb, rgba};
use crate::ui::layout::RectF;

pub fn draw_card(rt: &ID2D1RenderTarget, rect: RectF, pal: &ResolvedPalette, radius: f32) {
    // SAFETY: Direct2D rounded rectangle fill & border on UI thread.
    unsafe {
        let rr = D2D1_ROUNDED_RECT {
            rect: rect.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        if let Ok(bg) = rt.CreateSolidColorBrush(&pal.card_bg, None) {
            rt.FillRoundedRectangle(&rr, &bg);
        }
        if let Ok(border) = rt.CreateSolidColorBrush(&pal.card_border, None) {
            rt.DrawRoundedRectangle(&rr, &border, 1.0, None);
        }
    }
}

pub fn draw_surface_pill(
    rt: &ID2D1RenderTarget,
    rect: RectF,
    hovered: bool,
    active: bool,
    pal: &ResolvedPalette,
    radius: f32,
) {
    let fill = if active {
        pal.control_active_bg
    } else if hovered {
        pal.control_hover_bg
    } else {
        pal.control_bg
    };
    let border_col = if active {
        pal.download.to_d2d(0.62)
    } else {
        pal.card_border
    };
    // SAFETY: Direct2D rounded rectangle fill & border.
    unsafe {
        let rr = D2D1_ROUNDED_RECT {
            rect: rect.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        if let Ok(bg) = rt.CreateSolidColorBrush(&fill, None) {
            rt.FillRoundedRectangle(&rr, &bg);
        }
        if let Ok(border) = rt.CreateSolidColorBrush(&border_col, None) {
            rt.DrawRoundedRectangle(&rr, &border, 1.0, None);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pill_button(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    rect: RectF,
    label: &str,
    active: bool,
    hovered: bool,
    pal: &ResolvedPalette,
    radius: f32,
) {
    draw_surface_pill(rt, rect, hovered, active, pal, radius);
    gfx.draw_text_tabular(
        rt,
        label,
        &gfx.fmt_body_med,
        rect,
        if active || hovered {
            pal.text_primary
        } else {
            pal.text_secondary
        },
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_hero_card(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    rect: RectF,
    title: &str,
    pointing_up: bool,
    value: &str,
    unit: &str,
    peak_label: &str,
    accent: Rgb,
    pal: &ResolvedPalette,
) {
    draw_card(rt, rect, pal, 10.0);
    gfx.draw_arrow_triangle(
        rt,
        rect.x + 15.0,
        rect.y + 16.0,
        3.8,
        2.8,
        pointing_up,
        accent.to_d2d(1.0),
    );
    gfx.draw_text_tabular(
        rt,
        title,
        &gfx.fmt_caption,
        RectF::new(rect.x + 24.0, rect.y + 8.0, 90.0, 16.0),
        pal.text_secondary,
    );

    gfx.draw_text_tabular(
        rt,
        value,
        &gfx.fmt_hero_num,
        RectF::new(rect.x + 12.0, rect.y + 24.0, 86.0, 30.0),
        accent.to_d2d(1.0),
    );
    gfx.draw_text_tabular(
        rt,
        unit,
        &gfx.fmt_hero_unit,
        RectF::new(rect.x + 98.0, rect.y + 32.0, 48.0, 20.0),
        pal.text_secondary,
    );

    gfx.draw_text_tabular(
        rt,
        peak_label,
        &gfx.fmt_caption,
        RectF::new(rect.x + 12.0, rect.bottom() - 21.0, rect.w - 20.0, 16.0),
        pal.text_muted,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_manual_color_row(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    swatch_rect: RectF,
    hue_rect: RectF,
    label: &str,
    color: Rgb,
    swatch_hovered: bool,
    pal: &ResolvedPalette,
) {
    draw_surface_pill(rt, swatch_rect, swatch_hovered, false, pal, 7.0);
    // SAFETY: Direct2D rounded rectangle & spectrum gradient bar.
    unsafe {
        let dot = D2D1_ROUNDED_RECT {
            rect: RectF::new(swatch_rect.x + 7.0, swatch_rect.y + 6.0, 14.0, 14.0).to_d2d(),
            radiusX: 4.0,
            radiusY: 4.0,
        };
        if let Ok(cb) = rt.CreateSolidColorBrush(&color.to_d2d(1.0), None) {
            rt.FillRoundedRectangle(&dot, &cb);
        }
        gfx.draw_text_tabular(
            rt,
            label,
            &gfx.fmt_caption,
            RectF::new(
                swatch_rect.x + 26.0,
                swatch_rect.y,
                swatch_rect.w - 30.0,
                swatch_rect.h,
            ),
            pal.text_primary,
        );

        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: Rgb::from_hsv(0.0, 0.85, 0.98).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0 / 6.0,
                color: Rgb::from_hsv(60.0, 0.85, 0.98).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 2.0 / 6.0,
                color: Rgb::from_hsv(120.0, 0.85, 0.95).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 3.0 / 6.0,
                color: Rgb::from_hsv(180.0, 0.85, 0.95).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 4.0 / 6.0,
                color: Rgb::from_hsv(240.0, 0.85, 0.98).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 5.0 / 6.0,
                color: Rgb::from_hsv(300.0, 0.85, 0.98).to_d2d(1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: Rgb::from_hsv(360.0, 0.85, 0.98).to_d2d(1.0),
            },
        ];

        if let Ok(col) =
            rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            && let Ok(brush) = rt.CreateLinearGradientBrush(
                &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: D2D_POINT_2F {
                        x: hue_rect.x,
                        y: hue_rect.y,
                    },
                    endPoint: D2D_POINT_2F {
                        x: hue_rect.right(),
                        y: hue_rect.y,
                    },
                },
                None,
                &col,
            )
        {
            let bar_rr = D2D1_ROUNDED_RECT {
                rect: RectF::new(hue_rect.x, hue_rect.y + 4.0, hue_rect.w, 8.0).to_d2d(),
                radiusX: 4.0,
                radiusY: 4.0,
            };
            rt.FillRoundedRectangle(&bar_rr, &brush);
        }

        let hue_frac = (color.to_hue() / 360.0).clamp(0.0, 1.0);
        let thumb_x = hue_rect.x + hue_frac * hue_rect.w;
        let thumb_y = hue_rect.y + hue_rect.h * 0.5;
        if let Ok(outer) = rt.CreateSolidColorBrush(&rgba(255, 255, 255, 0.96), None) {
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: thumb_x,
                        y: thumb_y,
                    },
                    radiusX: 6.5,
                    radiusY: 6.5,
                },
                &outer,
            );
        }
        if let Ok(inner) = rt.CreateSolidColorBrush(&color.to_d2d(1.0), None) {
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: thumb_x,
                        y: thumb_y,
                    },
                    radiusX: 4.2,
                    radiusY: 4.2,
                },
                &inner,
            );
        }
    }
}

/// Smooth Fluent brightness/opacity slider (20%..100%) for taskbar stealth dimming.
pub fn draw_opacity_slider(
    rt: &ID2D1RenderTarget,
    slider_rect: RectF,
    opacity_pct: u8,
    pal: &ResolvedPalette,
) {
    let frac = ((opacity_pct.clamp(20, 100) as f32) - 20.0) / 80.0;
    let bar_y = slider_rect.y + 4.0;
    let bar_h = 8.0;
    // SAFETY: Direct2D rounded track + active fill + circular thumb.
    unsafe {
        if let Ok(track) = rt.CreateSolidColorBrush(&pal.control_bg, None) {
            let rr = D2D1_ROUNDED_RECT {
                rect: RectF::new(slider_rect.x, bar_y, slider_rect.w, bar_h).to_d2d(),
                radiusX: 4.0,
                radiusY: 4.0,
            };
            rt.FillRoundedRectangle(&rr, &track);
        }
        let fill_w = (slider_rect.w * frac).max(8.0);
        if let Ok(fill) = rt.CreateSolidColorBrush(&pal.download.to_d2d(0.85), None) {
            let rr = D2D1_ROUNDED_RECT {
                rect: RectF::new(slider_rect.x, bar_y, fill_w, bar_h).to_d2d(),
                radiusX: 4.0,
                radiusY: 4.0,
            };
            rt.FillRoundedRectangle(&rr, &fill);
        }
        let thumb_x = slider_rect.x + frac * slider_rect.w;
        let thumb_y = slider_rect.y + slider_rect.h * 0.5;
        if let Ok(outer) = rt.CreateSolidColorBrush(&rgba(255, 255, 255, 0.96), None) {
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: thumb_x,
                        y: thumb_y,
                    },
                    radiusX: 6.5,
                    radiusY: 6.5,
                },
                &outer,
            );
        }
        if let Ok(inner) = rt.CreateSolidColorBrush(&pal.download.to_d2d(1.0), None) {
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: thumb_x,
                        y: thumb_y,
                    },
                    radiusX: 4.2,
                    radiusY: 4.2,
                },
                &inner,
            );
        }
    }
}
