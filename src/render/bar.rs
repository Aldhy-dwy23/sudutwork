use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, HDC};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

use crate::config::{AppConfig, DockPosition, IndicatorStyle, TaskbarDisplayMode, UnitMode};
use crate::format::{format_scale_label, format_speed_compact};
use crate::metrics::{HISTORY_LEN, NetworkSnapshot};
use crate::render::bar_raster::PixelCanvas;
use crate::theme::{ResolvedPalette, Rgb};

pub const BAR_LOGICAL_WIDTH_WITH_GRAPH: f32 = 166.0;
pub const BAR_LOGICAL_WIDTH_BOTH_NO_SCALE: f32 = 128.0;
pub const BAR_LOGICAL_WIDTH_GRAPH_ONLY: f32 = 106.0;
pub const BAR_LOGICAL_WIDTH_COMPACT: f32 = 72.0;
pub const BAR_LOGICAL_HEIGHT: f32 = 48.0;

/// Zero-allocation stack join of `"0.0"` + `" "` + `"MB"` -> `"0.0 MB"`.
fn join_speed_stack<'a>(buf: &'a mut [u8; 24], value: &str, unit: &str) -> &'a str {
    let mut len = 0usize;
    for chunk in [value.as_bytes(), b" ", unit.as_bytes()] {
        let take = chunk.len().min(buf.len() - len);
        buf[len..len + take].copy_from_slice(&chunk[..take]);
        len += take;
    }
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

fn indicator_extra_width(style: IndicatorStyle) -> f32 {
    match style {
        IndicatorStyle::LetterDU => 4.0,
        IndicatorStyle::Both => 12.0,
        _ => 0.0,
    }
}

pub fn bar_logical_size(cfg: &AppConfig) -> (f32, f32) {
    let extra = if cfg.display_mode != TaskbarDisplayMode::GraphOnly {
        indicator_extra_width(cfg.indicator_style)
    } else {
        0.0
    };
    let w = match cfg.display_mode {
        TaskbarDisplayMode::Both => {
            if cfg.show_graph_scale {
                BAR_LOGICAL_WIDTH_WITH_GRAPH + extra
            } else {
                BAR_LOGICAL_WIDTH_BOTH_NO_SCALE + extra
            }
        }
        TaskbarDisplayMode::SpeedOnly | TaskbarDisplayMode::DownloadOnly => {
            BAR_LOGICAL_WIDTH_COMPACT + extra
        }
        TaskbarDisplayMode::GraphOnly => {
            if cfg.show_graph_scale {
                BAR_LOGICAL_WIDTH_GRAPH_ONLY
            } else {
                BAR_LOGICAL_WIDTH_COMPACT
            }
        }
    };
    (w, BAR_LOGICAL_HEIGHT)
}

#[derive(PartialEq, Eq)]
struct IdleFrameKey {
    x_px: i32,
    y_px: i32,
    w_px: i32,
    h_px: i32,
    dpi: u32,
    hovered: bool,
    display_mode: TaskbarDisplayMode,
    indicator_style: IndicatorStyle,
    bar_opacity: u8,
    download_on_top: bool,
    show_graph_scale: bool,
    position: DockPosition,
    unit_mode: UnitMode,
    is_dark: bool,
    dl_color: Rgb,
    ul_color: Rgb,
    scale_kb: u64,
}

/// Pure-CPU zero-allocation SDF + GDI alpha-text renderer for the transparent Taskbar Widget.
/// Never loads Direct2D/WARP/DirectWrite DLLs, keeping RAM rock-solid around ~2-3 MB.
pub struct LayeredBarRenderer {
    canvas: PixelCanvas,
    last_idle_key: Option<IdleFrameKey>,
}

impl LayeredBarRenderer {
    pub fn new() -> Self {
        Self {
            canvas: PixelCanvas::new(),
            last_idle_key: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_and_present(
        &mut self,
        hwnd: HWND,
        snap: &NetworkSnapshot,
        cfg: &AppConfig,
        pal: &ResolvedPalette,
        hovered: bool,
        _flyout_open: bool,
        x_px: i32,
        y_px: i32,
        w_px: i32,
        h_px: i32,
        dpi: u32,
    ) {
        if !self.render_frame(snap, cfg, pal, hovered, x_px, y_px, w_px, h_px, dpi) {
            return;
        }

        // Present premultiplied 32-bit BGRA directly via UpdateLayeredWindow with hardware DWM opacity
        let eff_opacity = if hovered {
            cfg.bar_opacity.clamp(20, 100).max(85)
        } else {
            cfg.bar_opacity.clamp(20, 100)
        };
        let alpha_byte = ((eff_opacity as u32 * 255 + 50) / 100) as u8;
        let pt_dst = POINT { x: x_px, y: y_px };
        let size = SIZE { cx: w_px, cy: h_px };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha_byte,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: Valid layered HWND and premultiplied 32-bit DIB DC on UI thread.
        unsafe {
            let _ = UpdateLayeredWindow(
                hwnd,
                HDC::default(),
                Some(&pt_dst),
                Some(&size),
                self.canvas.dc,
                Some(&pt_src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }

    #[cfg(test)]
    pub(crate) fn bgra_pixels(&self) -> Option<&[u32]> {
        self.canvas.bgra_pixels()
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_frame(
        &mut self,
        snap: &NetworkSnapshot,
        cfg: &AppConfig,
        pal: &ResolvedPalette,
        hovered: bool,
        x_px: i32,
        y_px: i32,
        w_px: i32,
        h_px: i32,
        dpi: u32,
    ) -> bool {
        if !self.canvas.ensure(w_px, h_px, dpi) {
            return false;
        }

        let slice = &snap.history[HISTORY_LEN.saturating_sub(40)..];
        let has_graph = cfg.display_mode.has_graph();
        let all_idle = snap.download_bps < 1.0
            && snap.upload_bps < 1.0
            && (!has_graph
                || slice
                    .iter()
                    .all(|s| s.download_bps < 1.0 && s.upload_bps < 1.0));
        if all_idle {
            let key = IdleFrameKey {
                x_px,
                y_px,
                w_px,
                h_px,
                dpi,
                hovered,
                display_mode: cfg.display_mode,
                indicator_style: cfg.indicator_style,
                bar_opacity: cfg.bar_opacity,
                download_on_top: cfg.download_on_top,
                show_graph_scale: cfg.show_graph_scale,
                position: cfg.position,
                unit_mode: cfg.unit_mode,
                is_dark: pal.is_dark,
                dl_color: pal.download,
                ul_color: pal.upload,
                scale_kb: (snap.graph_scale_bps / 1024.0).round() as u64,
            };
            if self.last_idle_key.as_ref() == Some(&key) {
                return false;
            }
            self.last_idle_key = Some(key);
        } else {
            self.last_idle_key = None;
        }

        let s = (dpi.max(96) as f32) / 96.0;
        let logical_w = w_px as f32 / s;
        let logical_h = h_px as f32 / s;

        // Use an imperceptible alpha=8 surface on docked taskbar widgets so Windows routes mouse
        // hover & fast clicks anywhere inside the widget bounds immediately (never click-through),
        // even at minimum 20% opacity and before the hover pill paints.
        let hit_fill = if cfg.position == DockPosition::Floating {
            0
        } else if pal.is_dark {
            0x0801_0101 // alpha=8, R=1, G=1, B=1 (~0.3/255 change on dark taskbar)
        } else {
            0x0807_0708 // alpha=8, R=7, G=7, B=8 (~0.4/255 change on light taskbar)
        };
        self.canvas.clear_with(hit_fill);

        // 1. Background pill (transparent at rest on taskbar; Fluent rounded pill on hover/float)
        if cfg.position == DockPosition::Floating {
            self.canvas.draw_rounded_box(
                0.5 * s,
                0.5 * s,
                (logical_w - 1.0) * s,
                (logical_h - 1.0) * s,
                8.0 * s,
                pal.floating_bg,
                pal.card_border,
                1.0 * s,
            );
        } else if hovered {
            self.canvas.draw_rounded_box(
                0.5 * s,
                3.0 * s,
                (logical_w - 1.0) * s,
                (logical_h - 6.0) * s,
                6.0 * s,
                pal.taskbar_hover_bg,
                pal.taskbar_hover_border,
                0.9 * s,
            );
        }

        let f_num = self.canvas.font_num;
        let f_scale = self.canvas.font_scale;
        let extra = indicator_extra_width(cfg.indicator_style);
        let text_x = 17.5 + extra;

        // 2. Speed rows (unless GraphOnly mode) — NetWorx-proportioned spacing & sizing
        if cfg.display_mode != TaskbarDisplayMode::GraphOnly {
            let up_fmt = format_speed_compact(snap.upload_bps, cfg.unit_mode);
            let dl_fmt = format_speed_compact(snap.download_bps, cfg.unit_mode);

            let up_color = pal.upload.to_d2d(0.98);
            let dl_color = pal.download.to_d2d(0.98);

            let mut up_buf = [0u8; 24];
            let up_line = join_speed_stack(&mut up_buf, &up_fmt.value, up_fmt.unit);
            let mut dl_buf = [0u8; 24];
            let dl_line = join_speed_stack(&mut dl_buf, &dl_fmt.value, dl_fmt.unit);

            let row_h = 18.0_f32.min(logical_h * 0.42);
            let mid_y_center = logical_h * 0.5;
            if cfg.display_mode == TaskbarDisplayMode::DownloadOnly {
                let mid_y = mid_y_center - row_h * 0.5;
                self.draw_indicator(
                    cfg.indicator_style,
                    false,
                    mid_y_center,
                    mid_y,
                    row_h,
                    s,
                    dl_color,
                );
                self.canvas.draw_text_alpha(
                    dl_line,
                    f_num,
                    (text_x * s).round() as i32,
                    (mid_y * s).round() as i32,
                    (52.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    dl_color,
                );
            } else {
                // Exact symmetrical top/bottom vertical centering on taskbar (e.g. 48px -> 14 & 34)
                let row_offset = (logical_h * 0.21).round().max(8.0);
                let top_center = mid_y_center - row_offset;
                let bot_center = mid_y_center + row_offset;
                let (up_center, dl_center) = if cfg.download_on_top {
                    (bot_center, top_center)
                } else {
                    (top_center, bot_center)
                };
                let up_y = up_center - row_h * 0.5;
                let dl_y = dl_center - row_h * 0.5;

                self.draw_indicator(
                    cfg.indicator_style,
                    true,
                    up_center,
                    up_y,
                    row_h,
                    s,
                    up_color,
                );
                self.draw_indicator(
                    cfg.indicator_style,
                    false,
                    dl_center,
                    dl_y,
                    row_h,
                    s,
                    dl_color,
                );

                self.canvas.draw_text_alpha(
                    up_line,
                    f_num,
                    (text_x * s).round() as i32,
                    (up_y * s).round() as i32,
                    (50.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    up_color,
                );
                self.canvas.draw_text_alpha(
                    dl_line,
                    f_num,
                    (text_x * s).round() as i32,
                    (dl_y * s).round() as i32,
                    (50.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    dl_color,
                );
            }
        }

        // 3. Realtime anti-aliased Sparkline Graph + optional NetWorx-style inline scale label
        if has_graph {
            let gx = if cfg.display_mode == TaskbarDisplayMode::GraphOnly {
                5.0 * s
            } else {
                (66.0 + extra) * s
            };
            let right_reserve = if cfg.show_graph_scale {
                45.0 * s
            } else {
                5.0 * s
            };
            let gw = (logical_w * s - gx - right_reserve).max(24.0 * s);
            let v_pad = 10.0_f32.min(logical_h * 0.22);
            let gy = v_pad * s;
            let gh = (logical_h - v_pad * 2.0).max(16.0) * s;

            self.canvas.draw_hline(gx, gx + gw, gy, pal.graph_grid);
            self.canvas.draw_hline(gx, gx + gw, gy + gh, pal.graph_grid);

            if cfg.show_graph_scale {
                let scale_text = format_scale_label(snap.graph_scale_bps, cfg.unit_mode);
                let mut scale_color = pal.text_muted;
                scale_color.a = scale_color.a.max(0.78);
                self.canvas.draw_text_alpha(
                    &scale_text,
                    f_scale,
                    (gx + gw + 3.0 * s).round() as i32,
                    (gy - 9.0 * s).round() as i32,
                    (40.0 * s).round() as i32,
                    (18.0 * s).round() as i32,
                    false,
                    false,
                    scale_color,
                );
            }

            self.canvas.draw_sparkline(
                gx,
                gy,
                gw,
                gh,
                slice,
                false,
                snap.graph_scale_bps,
                pal.download,
                1.25 * s,
                0.24,
                0.96,
            );
            self.canvas.draw_sparkline(
                gx,
                gy,
                gw,
                gh,
                slice,
                true,
                snap.graph_scale_bps,
                pal.upload,
                1.0 * s,
                0.0,
                0.88,
            );
        }

        true
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_indicator(
        &mut self,
        style: IndicatorStyle,
        is_upload: bool,
        center_y: f32,
        row_y: f32,
        row_h: f32,
        s: f32,
        color: D2D1_COLOR_F,
    ) {
        let f_num = self.canvas.font_num;
        let f_bold = self.canvas.font_bold;
        let letter = if is_upload { "U:" } else { "D:" };
        match style {
            IndicatorStyle::Triangle => {
                self.canvas.draw_triangle(
                    8.5 * s,
                    center_y * s,
                    4.4 * s,
                    3.8 * s,
                    is_upload,
                    color,
                );
            }
            IndicatorStyle::LetterDU => {
                self.canvas.draw_text_alpha(
                    letter,
                    f_bold,
                    (4.5 * s).round() as i32,
                    (row_y * s).round() as i32,
                    (16.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    color,
                );
            }
            IndicatorStyle::Both => {
                self.canvas.draw_triangle(
                    7.0 * s,
                    center_y * s,
                    3.2 * s,
                    2.9 * s,
                    is_upload,
                    color,
                );
                self.canvas.draw_text_alpha(
                    letter,
                    f_bold,
                    (12.0 * s).round() as i32,
                    (row_y * s).round() as i32,
                    (16.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    color,
                );
            }
            IndicatorStyle::Arrow => {
                let glyph = if is_upload { "↑" } else { "↓" };
                self.canvas.draw_text_alpha(
                    glyph,
                    f_num,
                    (5.0 * s).round() as i32,
                    (row_y * s).round() as i32,
                    (11.0 * s).round() as i32,
                    (row_h * s).round() as i32,
                    false,
                    false,
                    color,
                );
            }
            IndicatorStyle::Dot => {
                self.canvas
                    .draw_circle(8.5 * s, center_y * s, 3.1 * s, color);
            }
        }
    }
}
