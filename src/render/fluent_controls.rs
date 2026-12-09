use windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F;
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT, ID2D1RenderTarget};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};

use crate::render::context::GraphicsContext;
use crate::theme::{ResolvedPalette, rgba};
use crate::ui::layout::RectF;

/// Recessed Fluent trough that houses segmented control items cleanly without noisy outlines.
pub fn draw_segmented_track(
    rt: &ID2D1RenderTarget,
    rect: RectF,
    pal: &ResolvedPalette,
    radius: f32,
) {
    let bg_col = if pal.is_dark {
        rgba(0, 0, 0, 0.24)
    } else {
        rgba(15, 23, 42, 0.06)
    };
    let border_col = if pal.is_dark {
        rgba(255, 255, 255, 0.06)
    } else {
        rgba(15, 23, 42, 0.08)
    };
    // SAFETY: Direct2D rounded rectangle fill & hairline border.
    unsafe {
        let rr = D2D1_ROUNDED_RECT {
            rect: rect.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        if let Ok(bg) = rt.CreateSolidColorBrush(&bg_col, None) {
            rt.FillRoundedRectangle(&rr, &bg);
        }
        if let Ok(b) = rt.CreateSolidColorBrush(&border_col, None) {
            rt.DrawRoundedRectangle(&rr, &b, 1.0, None);
        }
    }
}

/// Single segment inside a recessed segmented control track.
/// Only the active segment elevates into a crisp floating pill; inactive segments stay clean & flat.
#[allow(clippy::too_many_arguments)]
pub fn draw_segment_item(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    rect: RectF,
    label: &str,
    active: bool,
    hovered: bool,
    pal: &ResolvedPalette,
    radius: f32,
) {
    let inset = RectF::new(rect.x + 2.0, rect.y + 2.0, rect.w - 4.0, rect.h - 4.0);
    // SAFETY: Direct2D rounded pill fill for active or hovered segment.
    unsafe {
        if active {
            let fill = if pal.is_dark {
                rgba(255, 255, 255, 0.13)
            } else {
                rgba(255, 255, 255, 0.96)
            };
            let accent_edge = pal.download.to_d2d(if pal.is_dark { 0.55 } else { 0.50 });
            let rr = D2D1_ROUNDED_RECT {
                rect: inset.to_d2d(),
                radiusX: radius,
                radiusY: radius,
            };
            if let Ok(b) = rt.CreateSolidColorBrush(&fill, None) {
                rt.FillRoundedRectangle(&rr, &b);
            }
            if let Ok(e) = rt.CreateSolidColorBrush(&accent_edge, None) {
                rt.DrawRoundedRectangle(&rr, &e, 1.0, None);
            }
        } else if hovered {
            let hover_fill = if pal.is_dark {
                rgba(255, 255, 255, 0.06)
            } else {
                rgba(15, 23, 42, 0.05)
            };
            let rr = D2D1_ROUNDED_RECT {
                rect: inset.to_d2d(),
                radiusX: radius,
                radiusY: radius,
            };
            if let Ok(b) = rt.CreateSolidColorBrush(&hover_fill, None) {
                rt.FillRoundedRectangle(&rr, &b);
            }
        }
    }

    let text_col = if active || hovered {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    gfx.draw_text_aligned(
        rt,
        label,
        if active {
            &gfx.fmt_body_med
        } else {
            &gfx.fmt_body
        },
        rect,
        text_col,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );
}

/// Borderless Windows 11 Fluent close icon button (`✕`) with soft red hover pill.
pub fn draw_close_button(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    rect: RectF,
    hovered: bool,
    pal: &ResolvedPalette,
) {
    if hovered {
        // SAFETY: Direct2D soft red hover pill.
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: rect.to_d2d(),
                radiusX: 6.0,
                radiusY: 6.0,
            };
            if let Ok(bg) = rt.CreateSolidColorBrush(&rgba(232, 17, 35, 0.85), None) {
                rt.FillRoundedRectangle(&rr, &bg);
            }
        }
    }
    gfx.draw_text_aligned(
        rt,
        "✕",
        &gfx.fmt_body_med,
        rect,
        if hovered {
            rgba(255, 255, 255, 0.98)
        } else {
            pal.text_secondary
        },
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );
}

/// Genuine Windows 11 Fluent Toggle Switch (`38 x 20` capsule + crisp knob).
pub fn draw_toggle_switch(
    rt: &ID2D1RenderTarget,
    x: f32,
    y: f32,
    on: bool,
    hovered: bool,
    pal: &ResolvedPalette,
) {
    let w = 38.0;
    let h = 20.0;
    let rr = D2D1_ROUNDED_RECT {
        rect: RectF::new(x, y, w, h).to_d2d(),
        radiusX: 10.0,
        radiusY: 10.0,
    };
    // SAFETY: Direct2D capsule + circular knob rendering.
    unsafe {
        if on {
            let fill = pal.download.to_d2d(if hovered { 1.0 } else { 0.88 });
            if let Ok(b) = rt.CreateSolidColorBrush(&fill, None) {
                rt.FillRoundedRectangle(&rr, &b);
            }
            let knob_col = if pal.is_dark {
                rgba(15, 23, 42, 0.96)
            } else {
                rgba(255, 255, 255, 0.98)
            };
            if let Ok(k) = rt.CreateSolidColorBrush(&knob_col, None) {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F {
                            x: x + w - 10.0,
                            y: y + h * 0.5,
                        },
                        radiusX: 6.6,
                        radiusY: 6.6,
                    },
                    &k,
                );
            }
        } else {
            let fill = if hovered {
                pal.control_hover_bg
            } else if pal.is_dark {
                rgba(255, 255, 255, 0.04)
            } else {
                rgba(15, 23, 42, 0.05)
            };
            if let Ok(b) = rt.CreateSolidColorBrush(&fill, None) {
                rt.FillRoundedRectangle(&rr, &b);
            }
            if let Ok(border) = rt.CreateSolidColorBrush(&pal.text_muted, None) {
                rt.DrawRoundedRectangle(&rr, &border, 1.1, None);
            }
            let knob_col = if hovered {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            if let Ok(k) = rt.CreateSolidColorBrush(&knob_col, None) {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F {
                            x: x + 10.0,
                            y: y + h * 0.5,
                        },
                        radiusX: 6.0,
                        radiusY: 6.0,
                    },
                    &k,
                );
            }
        }
    }
}

/// Full-width clickable Windows 11 Settings toggle row (title + subtitle on left, switch on right).
#[allow(clippy::too_many_arguments)]
pub fn draw_setting_toggle_row(
    rt: &ID2D1RenderTarget,
    gfx: &GraphicsContext,
    row: RectF,
    title: &str,
    subtitle: &str,
    on: bool,
    hovered: bool,
    pal: &ResolvedPalette,
) {
    if hovered {
        let hover_bg = if pal.is_dark {
            rgba(255, 255, 255, 0.045)
        } else {
            rgba(15, 23, 42, 0.04)
        };
        // SAFETY: Direct2D subtle full-row hover tint.
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: RectF::new(row.x + 4.0, row.y + 3.0, row.w - 8.0, row.h - 6.0).to_d2d(),
                radiusX: 7.0,
                radiusY: 7.0,
            };
            if let Ok(b) = rt.CreateSolidColorBrush(&hover_bg, None) {
                rt.FillRoundedRectangle(&rr, &b);
            }
        }
    }

    gfx.draw_text_aligned(
        rt,
        title,
        &gfx.fmt_body_med,
        RectF::new(row.x + 14.0, row.y + 8.0, row.w - 72.0, 17.0),
        pal.text_primary,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    gfx.draw_text_aligned(
        rt,
        subtitle,
        &gfx.fmt_caption,
        RectF::new(row.x + 14.0, row.y + 26.0, row.w - 72.0, 15.0),
        pal.text_muted,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    draw_toggle_switch(
        rt,
        row.right() - 52.0,
        row.y + (row.h - 20.0) * 0.5,
        on,
        hovered,
        pal,
    );
}

/// Subtle 1px hairline horizontal divider inside a Fluent Settings Card.
pub fn draw_row_divider(rt: &ID2D1RenderTarget, x0: f32, x1: f32, y: f32, pal: &ResolvedPalette) {
    // SAFETY: Direct2D 1px hairline separator.
    unsafe {
        if let Ok(b) = rt.CreateSolidColorBrush(&pal.divider, None) {
            rt.DrawLine(
                D2D_POINT_2F { x: x0, y },
                D2D_POINT_2F { x: x1, y },
                &b,
                1.0,
                None,
            );
        }
    }
}
