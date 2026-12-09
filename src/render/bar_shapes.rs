use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::metrics::SpeedSample;
use crate::theme::Rgb;

use super::bar_raster::PixelCanvas;

impl PixelCanvas {
    /// Subpixel anti-aliased rounded rectangle fill + optional hairline border using exact SDF.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rounded_box(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        fill: D2D1_COLOR_F,
        border: D2D1_COLOR_F,
        border_w: f32,
    ) {
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let hx = (w * 0.5 - radius).max(0.0);
        let hy = (h * 0.5 - radius).max(0.0);

        let x0 = (x.floor() as i32 - 1).max(0);
        let y0 = (y.floor() as i32 - 1).max(0);
        let x1 = ((x + w).ceil() as i32 + 1).min(self.width - 1);
        let y1 = ((y + h).ceil() as i32 + 1).min(self.height - 1);

        for py in y0..=y1 {
            let dy = (py as f32 + 0.5 - cy).abs() - hy;
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - hx;
                let dist = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.001 {
                    self.blend_px(px, py, fill.r, fill.g, fill.b, fill.a * cov);
                    if border_w > 0.0 && border.a > 0.001 {
                        let inner_cov = (0.5 - (dist + border_w)).clamp(0.0, 1.0);
                        let ring = (cov - inner_cov).clamp(0.0, 1.0);
                        if ring > 0.001 {
                            self.blend_px(px, py, border.r, border.g, border.b, border.a * ring);
                        }
                    }
                }
            }
        }
    }

    pub fn draw_hline(&mut self, x0: f32, x1: f32, y: f32, color: D2D1_COLOR_F) {
        let py = y.round() as i32;
        let ix0 = (x0.floor() as i32).max(0);
        let ix1 = (x1.ceil() as i32).min(self.width - 1);
        for px in ix0..=ix1 {
            self.blend_px(px, py, color.r, color.g, color.b, color.a);
        }
    }

    /// Exact SDF anti-aliased solid circle (`●`).
    pub fn draw_circle(&mut self, cx: f32, cy: f32, radius: f32, color: D2D1_COLOR_F) {
        let x0 = ((cx - radius).floor() as i32 - 1).max(0);
        let x1 = ((cx + radius).ceil() as i32 + 1).min(self.width - 1);
        let y0 = ((cy - radius).floor() as i32 - 1).max(0);
        let y1 = ((cy + radius).ceil() as i32 + 1).min(self.height - 1);
        for py in y0..=y1 {
            let dy = py as f32 + 0.5 - cy;
            for px in x0..=x1 {
                let dx = px as f32 + 0.5 - cx;
                let dist = dx.hypot(dy) - radius;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.001 {
                    self.blend_px(px, py, color.r, color.g, color.b, color.a * cov);
                }
            }
        }
    }

    /// 4x4 supersampled anti-aliased triangle arrow (`▲` or `▼`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_triangle(
        &mut self,
        cx: f32,
        cy: f32,
        hw: f32,
        hh: f32,
        pointing_up: bool,
        color: D2D1_COLOR_F,
    ) {
        let x0 = ((cx - hw).floor() as i32 - 1).max(0);
        let x1 = ((cx + hw).ceil() as i32 + 1).min(self.width - 1);
        let y0 = ((cy - hh).floor() as i32 - 1).max(0);
        let y1 = ((cy + hh).ceil() as i32 + 1).min(self.height - 1);
        let top = cy - hh;
        let bot = cy + hh;
        let inv_h = 1.0 / (2.0 * hh).max(0.001);

        for py in y0..=y1 {
            for px in x0..=x1 {
                let mut hits = 0u32;
                for sy in 0..4 {
                    let y = py as f32 + (sy as f32 + 0.5) * 0.25;
                    if y < top || y > bot {
                        continue;
                    }
                    let t = if pointing_up {
                        (y - top) * inv_h
                    } else {
                        (bot - y) * inv_h
                    };
                    let span = hw * t;
                    for sx in 0..4 {
                        let x = px as f32 + (sx as f32 + 0.5) * 0.25;
                        if (x - cx).abs() <= span {
                            hits += 1;
                        }
                    }
                }
                if hits > 0 {
                    let cov = hits as f32 / 16.0;
                    self.blend_px(px, py, color.r, color.g, color.b, color.a * cov);
                }
            }
        }
    }

    /// Smooth anti-aliased sparkline with vertical gradient fill and distance-to-segment stroke.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sparkline(
        &mut self,
        px_x: f32,
        px_y: f32,
        px_w: f32,
        px_h: f32,
        samples: &[SpeedSample],
        is_upload: bool,
        max_scale: f64,
        color: Rgb,
        stroke_w: f32,
        fill_top_alpha: f32,
        stroke_alpha: f32,
    ) {
        let n = samples.len();
        if n < 2 || max_scale <= 0.0 || px_w <= 1.0 || px_h <= 1.0 {
            return;
        }
        let r = color.r as f32 / 255.0;
        let g = color.g as f32 / 255.0;
        let b = color.b as f32 / 255.0;
        let base_y = px_y + px_h;
        let step_x = px_w / (n - 1) as f32;

        // 1. Optional vertical alpha-gradient fill underneath curve
        if fill_top_alpha > 0.001 {
            let ix0 = (px_x.floor() as i32).max(0);
            let ix1 = ((px_x + px_w).ceil() as i32).min(self.width - 1);
            let iy1 = (base_y.ceil() as i32).min(self.height - 1);
            for ix in ix0..=ix1 {
                let fx = ((ix as f32 + 0.5 - px_x) / step_x).clamp(0.0, (n - 1) as f32);
                let i0 = (fx.floor() as usize).min(n - 2);
                let frac = fx - i0 as f32;
                let v0 = if is_upload {
                    samples[i0].upload_bps
                } else {
                    samples[i0].download_bps
                };
                let v1 = if is_upload {
                    samples[i0 + 1].upload_bps
                } else {
                    samples[i0 + 1].download_bps
                };
                let v = v0 + (v1 - v0) * frac as f64;
                if v <= 0.0 {
                    continue;
                }
                let norm = (v / max_scale).clamp(0.0, 1.0) as f32;
                let curve_y = base_y - norm * px_h;
                let iy0 = (curve_y.floor() as i32).max(0);
                for iy in iy0..=iy1 {
                    let y_center = iy as f32 + 0.5;
                    let cov = (y_center - curve_y + 0.5).clamp(0.0, 1.0);
                    if cov > 0.001 && y_center <= base_y + 0.5 {
                        let grad_t = ((base_y - y_center) / px_h).clamp(0.0, 1.0);
                        let a = (0.02 + grad_t * fill_top_alpha) * cov;
                        self.blend_px(ix, iy, r, g, b, a);
                    }
                }
            }
        }

        // 2. Smooth anti-aliased distance-field polyline stroke
        let half_w = stroke_w * 0.5;
        let pad = (half_w + 1.5).ceil() as i32;
        for i in 0..(n - 1) {
            let v0 = if is_upload {
                samples[i].upload_bps
            } else {
                samples[i].download_bps
            };
            let v1 = if is_upload {
                samples[i + 1].upload_bps
            } else {
                samples[i + 1].download_bps
            };
            let x0 = px_x + i as f32 * step_x;
            let x1 = px_x + (i + 1) as f32 * step_x;
            let y0 = base_y - (v0 / max_scale).clamp(0.0, 1.0) as f32 * px_h;
            let y1 = base_y - (v1 / max_scale).clamp(0.0, 1.0) as f32 * px_h;

            let min_x = (x0.min(x1).floor() as i32 - pad).max(0);
            let max_x = (x0.max(x1).ceil() as i32 + pad).min(self.width - 1);
            let min_y = (y0.min(y1).floor() as i32 - pad).max(0);
            let max_y = (y0.max(y1).ceil() as i32 + pad).min(self.height - 1);

            let dx = x1 - x0;
            let dy = y1 - y0;
            let len_sq = (dx * dx + dy * dy).max(1e-6);

            for iy in min_y..=max_y {
                let py = iy as f32 + 0.5;
                for ix in min_x..=max_x {
                    let px = ix as f32 + 0.5;
                    let t = (((px - x0) * dx + (py - y0) * dy) / len_sq).clamp(0.0, 1.0);
                    let cx = x0 + t * dx;
                    let cy = y0 + t * dy;
                    let dist = (px - cx).hypot(py - cy);
                    let cov = (half_w + 0.5 - dist).clamp(0.0, 1.0);
                    if cov > 0.001 {
                        self.blend_px(ix, iy, r, g, b, stroke_alpha * cov);
                    }
                }
            }
        }
    }
}
