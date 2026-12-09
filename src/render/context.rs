use windows::Win32::Graphics::Direct2D::Common::{
    D2D_POINT_2F, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_LINE_JOIN_ROUND,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_STROKE_STYLE_PROPERTIES, D2D1CreateFactory,
    ID2D1Factory, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_FEATURE, DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_RANGE,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection, IDWriteTextFormat,
    IDWriteTypography,
};
use windows::core::{PCWSTR, w};

use crate::error::Result;
use crate::metrics::{HISTORY_LEN, SpeedSample};
use crate::theme::Rgb;
use crate::ui::layout::RectF;

/// Device-independent Direct2D & DirectWrite resources shared by both windows.
pub struct GraphicsContext {
    pub d2d: ID2D1Factory,
    pub dwrite: IDWriteFactory,
    pub tabular: IDWriteTypography,
    pub round_stroke: ID2D1StrokeStyle,
    pub fmt_title: IDWriteTextFormat,
    pub fmt_section: IDWriteTextFormat,
    pub fmt_hero_num: IDWriteTextFormat,
    pub fmt_hero_unit: IDWriteTextFormat,
    pub fmt_body: IDWriteTextFormat,
    pub fmt_body_med: IDWriteTextFormat,
    pub fmt_caption: IDWriteTextFormat,
}

impl GraphicsContext {
    pub fn new() -> Result<Self> {
        // SAFETY: Standard Direct2D and DirectWrite factory creation on the UI thread.
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let tabular = dwrite.CreateTypography()?;
            tabular.AddFontFeature(DWRITE_FONT_FEATURE {
                nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
                parameter: 1,
            })?;

            let round_stroke = d2d.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    ..Default::default()
                },
                None,
            )?;

            // Use Segoe UI Variable Small on Windows 11, cleanly falling back to Segoe UI on Windows 10.
            let mut ui_font: PCWSTR = w!("Segoe UI");
            let mut sys_fonts: Option<IDWriteFontCollection> = None;
            if dwrite
                .GetSystemFontCollection(&mut sys_fonts, false)
                .is_ok()
                && let Some(coll) = sys_fonts
            {
                let mut idx = 0u32;
                let mut exists = windows::Win32::Foundation::BOOL(0);
                if coll
                    .FindFamilyName(w!("Segoe UI Variable Small"), &mut idx, &mut exists)
                    .is_ok()
                    && exists.as_bool()
                {
                    ui_font = w!("Segoe UI Variable Small");
                }
            }

            let make_fmt = |size: f32,
                            weight: DWRITE_FONT_WEIGHT,
                            align: DWRITE_TEXT_ALIGNMENT,
                            valign: DWRITE_PARAGRAPH_ALIGNMENT|
             -> Result<IDWriteTextFormat> {
                let fmt = dwrite.CreateTextFormat(
                    ui_font,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!("en-us"),
                )?;
                fmt.SetTextAlignment(align)?;
                fmt.SetParagraphAlignment(valign)?;
                fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if let Ok(ellipsis) = dwrite.CreateEllipsisTrimmingSign(&fmt) {
                    let trim = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    let _ = fmt.SetTrimming(&trim, &ellipsis);
                }
                Ok(fmt)
            };

            Ok(Self {
                fmt_title: make_fmt(
                    13.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_section: make_fmt(
                    11.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_hero_num: make_fmt(
                    22.0,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_hero_unit: make_fmt(
                    11.5,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_body: make_fmt(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_body_med: make_fmt(
                    11.2,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                fmt_caption: make_fmt(
                    10.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                )?,
                d2d,
                dwrite,
                tabular,
                round_stroke,
            })
        }
    }

    /// Zero-allocation tabular text draw reusing a cached `ID2D1SolidColorBrush` and stack UTF-16 buffer.
    pub fn draw_text_tabular_cached(
        &self,
        rt: &ID2D1RenderTarget,
        brush: &ID2D1SolidColorBrush,
        text: &str,
        fmt: &IDWriteTextFormat,
        rect: RectF,
        color: D2D1_COLOR_F,
    ) {
        let mut buf = [0u16; 64];
        let mut len = 0usize;
        for u in text.encode_utf16() {
            if len >= buf.len() {
                break;
            }
            buf[len] = u;
            len += 1;
        }
        // SAFETY: Valid COM objects created from the same factories on the UI thread.
        unsafe {
            let Ok(layout) =
                self.dwrite
                    .CreateTextLayout(&buf[..len], fmt, rect.w.max(1.0), rect.h.max(1.0))
            else {
                return;
            };
            let _ = layout.SetTypography(
                &self.tabular,
                DWRITE_TEXT_RANGE {
                    startPosition: 0,
                    length: len as u32,
                },
            );
            brush.SetColor(&color);
            rt.DrawTextLayout(
                D2D_POINT_2F {
                    x: rect.x,
                    y: rect.y,
                },
                &layout,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_arrow_cached(
        &self,
        rt: &ID2D1RenderTarget,
        brush: &ID2D1SolidColorBrush,
        cx: f32,
        cy: f32,
        half_w: f32,
        half_h: f32,
        pointing_up: bool,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Creating a tiny triangle path and filling with our cached brush.
        unsafe {
            let Ok(geo) = self.d2d.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = geo.Open() else {
                return;
            };
            let (p0, p1, p2) = if pointing_up {
                (
                    D2D_POINT_2F {
                        x: cx,
                        y: cy - half_h,
                    },
                    D2D_POINT_2F {
                        x: cx + half_w,
                        y: cy + half_h,
                    },
                    D2D_POINT_2F {
                        x: cx - half_w,
                        y: cy + half_h,
                    },
                )
            } else {
                (
                    D2D_POINT_2F {
                        x: cx - half_w,
                        y: cy - half_h,
                    },
                    D2D_POINT_2F {
                        x: cx + half_w,
                        y: cy - half_h,
                    },
                    D2D_POINT_2F {
                        x: cx,
                        y: cy + half_h,
                    },
                )
            };
            sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLines(&[p1, p2]);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            if sink.Close().is_err() {
                return;
            }
            brush.SetColor(&color);
            rt.FillGeometry(&geo, brush, None);
        }
    }

    /// Zero-allocation sparkline curve using a stack-allocated point array and cached brush.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_series_curve_cached(
        &self,
        rt: &ID2D1RenderTarget,
        brush: &ID2D1SolidColorBrush,
        plot: RectF,
        samples: &[SpeedSample],
        is_upload: bool,
        max_scale: f64,
        color: Rgb,
        stroke_width: f32,
        fill_top_alpha: f32,
        stroke_alpha: f32,
    ) {
        let n = samples.len().min(HISTORY_LEN);
        if n < 2 || max_scale <= 0.0 {
            return;
        }
        let step_x = plot.w / (n - 1) as f32;
        let baseline_y = plot.bottom();

        let mut pts = [D2D_POINT_2F::default(); HISTORY_LEN];
        let mut any_nonzero = false;
        for (i, sample) in samples[..n].iter().enumerate() {
            let v = if is_upload {
                sample.upload_bps
            } else {
                sample.download_bps
            };
            if v > 0.0 {
                any_nonzero = true;
            }
            let norm = (v / max_scale).clamp(0.0, 1.0) as f32;
            pts[i] = D2D_POINT_2F {
                x: plot.x + i as f32 * step_x,
                y: baseline_y - norm * plot.h,
            };
        }
        let pts_slice = &pts[..n];

        // SAFETY: Direct2D path geometry & cached brush draw calls on UI thread.
        unsafe {
            if any_nonzero
                && fill_top_alpha > 0.001
                && let (Ok(fill_geo), Ok(stops)) = (
                    self.d2d.CreatePathGeometry(),
                    rt.CreateGradientStopCollection(
                        &[
                            D2D1_GRADIENT_STOP {
                                position: 0.0,
                                color: color.to_d2d(fill_top_alpha),
                            },
                            D2D1_GRADIENT_STOP {
                                position: 1.0,
                                color: color.to_d2d(0.01),
                            },
                        ],
                        D2D1_GAMMA_2_2,
                        D2D1_EXTEND_MODE_CLAMP,
                    ),
                )
                && let Ok(sink) = fill_geo.Open()
            {
                sink.BeginFigure(
                    D2D_POINT_2F {
                        x: plot.x,
                        y: baseline_y,
                    },
                    D2D1_FIGURE_BEGIN_FILLED,
                );
                sink.AddLines(pts_slice);
                sink.AddLine(D2D_POINT_2F {
                    x: plot.right(),
                    y: baseline_y,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                if sink.Close().is_ok()
                    && let Ok(grad_brush) = rt.CreateLinearGradientBrush(
                        &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                            startPoint: D2D_POINT_2F {
                                x: plot.x,
                                y: plot.y,
                            },
                            endPoint: D2D_POINT_2F {
                                x: plot.x,
                                y: baseline_y,
                            },
                        },
                        None,
                        &stops,
                    )
                {
                    rt.FillGeometry(&fill_geo, &grad_brush, None);
                }
            }

            if let Ok(stroke_geo) = self.d2d.CreatePathGeometry()
                && let Ok(sink) = stroke_geo.Open()
            {
                sink.BeginFigure(pts_slice[0], D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLines(&pts_slice[1..]);
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                if sink.Close().is_ok() {
                    brush.SetColor(&color.to_d2d(stroke_alpha));
                    rt.DrawGeometry(&stroke_geo, brush, stroke_width, &self.round_stroke);
                }
            }
        }
    }

    /// Draw text with OpenType `tnum` (tabular numerals) so numbers never jitter horizontally.
    pub fn draw_text_tabular(
        &self,
        rt: &ID2D1RenderTarget,
        text: &str,
        fmt: &IDWriteTextFormat,
        rect: RectF,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Valid Direct2D render target on the UI thread.
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color, None) {
                self.draw_text_tabular_cached(rt, &brush, text, fmt, rect, color);
            }
        }
    }

    pub fn draw_text_aligned(
        &self,
        rt: &ID2D1RenderTarget,
        text: &str,
        fmt: &IDWriteTextFormat,
        rect: RectF,
        color: D2D1_COLOR_F,
        align: DWRITE_TEXT_ALIGNMENT,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: Valid COM objects on the UI thread.
        unsafe {
            let Ok(layout) =
                self.dwrite
                    .CreateTextLayout(&wide, fmt, rect.w.max(1.0), rect.h.max(1.0))
            else {
                return;
            };
            let _ = layout.SetTextAlignment(align);
            let _ = layout.SetTypography(
                &self.tabular,
                DWRITE_TEXT_RANGE {
                    startPosition: 0,
                    length: wide.len() as u32,
                },
            );
            let Ok(brush) = rt.CreateSolidColorBrush(&color, None) else {
                return;
            };
            rt.DrawTextLayout(
                D2D_POINT_2F {
                    x: rect.x,
                    y: rect.y,
                },
                &layout,
                &brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_arrow_triangle(
        &self,
        rt: &ID2D1RenderTarget,
        cx: f32,
        cy: f32,
        half_w: f32,
        half_h: f32,
        pointing_up: bool,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Valid Direct2D render target on the UI thread.
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color, None) {
                self.draw_arrow_cached(rt, &brush, cx, cy, half_w, half_h, pointing_up, color);
            }
        }
    }
}
