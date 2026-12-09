use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_POINT_2F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, ID2D1DCRenderTarget, ID2D1RenderTarget,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, EndPaint, HBITMAP, HDC, HGDIOBJ,
    PAINTSTRUCT, SRCCOPY, SelectObject,
};
use windows::core::Interface;

use crate::config::AppConfig;
use crate::connections::AppConnSummary;
use crate::i18n::tr;
use crate::metrics::NetworkSnapshot;
use crate::ping::{PING_IDLE, PING_TIMEOUT};
use crate::render::context::GraphicsContext;
use crate::render::fluent_controls::{draw_close_button, draw_segment_item, draw_segmented_track};
use crate::render::flyout_history::paint_history_tab;
use crate::render::flyout_monitor::paint_monitor_tab;
use crate::render::flyout_settings::paint_settings_tab;
use crate::theme::{ResolvedPalette, rgba};
use crate::ui::layout::{
    FLYOUT_HEIGHT, FLYOUT_WIDTH, FlyoutLayout, FlyoutTab, HitAction, RectF, SettingsSubTab,
};

/// Software Direct2D DC renderer for the Windows 11 Acrylic Flyout.
pub struct FlyoutRenderer {
    dc_target: Option<ID2D1DCRenderTarget>,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u32,
    width_px: i32,
    height_px: i32,
}

impl FlyoutRenderer {
    pub fn new() -> Self {
        Self {
            dc_target: None,
            mem_dc: HDC::default(),
            bitmap: HBITMAP::default(),
            old_obj: HGDIOBJ::default(),
            bits: std::ptr::null_mut(),
            width_px: 0,
            height_px: 0,
        }
    }

    pub fn discard(&mut self) {
        self.dc_target = None;
        // SAFETY: Releasing GDI handles owned exclusively by `self`.
        unsafe {
            if !self.bitmap.0.is_null() {
                SelectObject(self.mem_dc, self.old_obj);
                let _ = DeleteObject(self.bitmap);
                self.bitmap = HBITMAP::default();
            }
            if !self.mem_dc.0.is_null() {
                let _ = DeleteDC(self.mem_dc);
                self.mem_dc = HDC::default();
            }
        }
        self.bits = std::ptr::null_mut();
        self.width_px = 0;
        self.height_px = 0;
    }

    fn ensure_resources(&mut self, gfx: &GraphicsContext, w_px: i32, h_px: i32) -> bool {
        // SAFETY: Creating pure software DC render target and 32-bit premultiplied DIBSection.
        unsafe {
            if self.dc_target.is_none() {
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    usage: D2D1_RENDER_TARGET_USAGE_NONE,
                    minLevel: Default::default(),
                };
                let Ok(rt) = gfx.d2d.CreateDCRenderTarget(&props) else {
                    return false;
                };
                rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                self.dc_target = Some(rt);
            }

            if self.mem_dc.0.is_null() {
                self.mem_dc = CreateCompatibleDC(HDC::default());
                if self.mem_dc.0.is_null() {
                    return false;
                }
            }

            if self.width_px != w_px || self.height_px != h_px || self.bitmap.0.is_null() {
                if !self.bitmap.0.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                    let _ = DeleteObject(self.bitmap);
                    self.bitmap = HBITMAP::default();
                }
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w_px.max(1),
                        biHeight: -(h_px.max(1)),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
                let Ok(bmp) =
                    CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                else {
                    return false;
                };
                self.old_obj = SelectObject(self.mem_dc, bmp);
                self.bitmap = bmp;
                self.bits = bits as *mut u32;
                self.width_px = w_px;
                self.height_px = h_px;
            }
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_to_dc(
        &mut self,
        gfx: &GraphicsContext,
        layout: &FlyoutLayout,
        tab: FlyoutTab,
        settings_subtab: SettingsSubTab,
        snap: &NetworkSnapshot,
        cfg: &AppConfig,
        pal: &ResolvedPalette,
        autostart: bool,
        monitor_count: usize,
        ping_ms: i32,
        active_apps: &[AppConnSummary],
        etw_live: bool,
        export_feedback: Option<&str>,
        hovered: Option<HitAction>,
        mouse_x: f32,
        mouse_y: f32,
        dpi: u32,
    ) -> Option<(i32, i32)> {
        let scale = (dpi.max(96) as f32) / 96.0;
        let w_px = (FLYOUT_WIDTH * scale).round() as i32;
        let h_px = (FLYOUT_HEIGHT * scale).round() as i32;

        // SAFETY: Software Direct2D DC rendering into self-owned DIBSection.
        unsafe {
            if !self.ensure_resources(gfx, w_px, h_px) {
                return None;
            }
            let dc_rt = self.dc_target.as_ref()?;
            let sub_rect = RECT {
                left: 0,
                top: 0,
                right: w_px,
                bottom: h_px,
            };
            if dc_rt.BindDC(self.mem_dc, &sub_rect).is_err() {
                return None;
            }
            let rt: ID2D1RenderTarget = dc_rt.cast().unwrap();
            rt.SetDpi(dpi as f32, dpi as f32);
            rt.BeginDraw();
            rt.Clear(Some(&pal.flyout_tint));

            // Header status dot + brand title + optional Live Ping pill
            let dot_color = if snap.is_online {
                pal.online_dot
            } else {
                pal.offline_dot
            };
            if let Ok(dot_brush) = rt.CreateSolidColorBrush(&dot_color, None) {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: 20.0, y: 26.0 },
                        radiusX: 4.0,
                        radiusY: 4.0,
                    },
                    &dot_brush,
                );
            }
            gfx.draw_text_tabular(
                &rt,
                "SudutWork",
                &gfx.fmt_title,
                RectF::new(30.0, 14.0, 82.0, 24.0),
                pal.text_primary,
            );

            if cfg.ping_enabled && ping_ms != PING_IDLE {
                let (ping_txt, ping_col) = if ping_ms == PING_TIMEOUT {
                    ("timeout".to_string(), rgba(248, 113, 113, 0.90))
                } else if ping_ms < 50 {
                    (format!("{ping_ms} ms"), pal.online_dot)
                } else if ping_ms < 120 {
                    (format!("{ping_ms} ms"), rgba(251, 191, 36, 0.95))
                } else {
                    (format!("{ping_ms} ms"), rgba(248, 113, 113, 0.95))
                };
                gfx.draw_text_tabular(
                    &rt,
                    &ping_txt,
                    &gfx.fmt_caption,
                    RectF::new(112.0, 16.0, 52.0, 20.0),
                    ping_col,
                );
            }

            // Header recessed segmented tabs (Monitor | Riwayat/History | Setting/Settings)
            let t = tr(cfg.language);
            draw_segmented_track(&rt, layout.header_tabs_track, pal, 7.0);
            draw_segment_item(
                &rt,
                gfx,
                layout.tab_monitor,
                t.tab_monitor,
                tab == FlyoutTab::Monitor,
                hovered == Some(HitAction::TabMonitor),
                pal,
                5.0,
            );
            draw_segment_item(
                &rt,
                gfx,
                layout.tab_history,
                t.tab_history,
                tab == FlyoutTab::History,
                hovered == Some(HitAction::TabHistory),
                pal,
                5.0,
            );
            draw_segment_item(
                &rt,
                gfx,
                layout.tab_settings,
                t.tab_settings,
                tab == FlyoutTab::Settings,
                hovered == Some(HitAction::TabSettings),
                pal,
                5.0,
            );
            draw_close_button(
                &rt,
                gfx,
                layout.btn_close,
                hovered == Some(HitAction::CloseFlyout),
                pal,
            );

            // Header divider
            if let Ok(div) = rt.CreateSolidColorBrush(&pal.divider, None) {
                rt.DrawLine(
                    D2D_POINT_2F { x: 14.0, y: 45.0 },
                    D2D_POINT_2F {
                        x: FLYOUT_WIDTH - 14.0,
                        y: 45.0,
                    },
                    &div,
                    1.0,
                    None,
                );
            }

            match tab {
                FlyoutTab::Monitor => {
                    paint_monitor_tab(
                        &rt, gfx, layout, snap, cfg, pal, hovered, mouse_x, mouse_y,
                    );
                }
                FlyoutTab::History => {
                    paint_history_tab(
                        &rt,
                        gfx,
                        layout,
                        snap,
                        cfg,
                        pal,
                        active_apps,
                        etw_live,
                        export_feedback,
                        hovered,
                        mouse_x,
                        mouse_y,
                    );
                }
                FlyoutTab::Settings => {
                    paint_settings_tab(
                        &rt,
                        gfx,
                        layout,
                        settings_subtab,
                        cfg,
                        pal,
                        autostart,
                        monitor_count,
                        hovered,
                    );
                }
            }

            if rt.EndDraw(None, None).is_ok() {
                Some((w_px, h_px))
            } else {
                self.discard();
                None
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn bgra_pixels(&self) -> Option<&[u32]> {
        if self.bits.is_null() || self.width_px <= 0 || self.height_px <= 0 {
            return None;
        }
        let len = (self.width_px * self.height_px) as usize;
        // SAFETY: `self.bits` points to `width_px * height_px` valid 32-bit pixels owned by `self`.
        Some(unsafe { std::slice::from_raw_parts(self.bits, len) })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        hwnd: HWND,
        gfx: &GraphicsContext,
        layout: &FlyoutLayout,
        tab: FlyoutTab,
        settings_subtab: SettingsSubTab,
        snap: &NetworkSnapshot,
        cfg: &AppConfig,
        pal: &ResolvedPalette,
        autostart: bool,
        monitor_count: usize,
        ping_ms: i32,
        active_apps: &[AppConnSummary],
        etw_live: bool,
        export_feedback: Option<&str>,
        hovered: Option<HitAction>,
        mouse_x: f32,
        mouse_y: f32,
        dpi: u32,
    ) {
        // SAFETY: Standard Win32 BeginPaint/EndPaint paired with software Direct2D DC rendering.
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if hdc.0.is_null() {
                return;
            }
            if let Some((w_px, h_px)) = self.render_to_dc(
                gfx,
                layout,
                tab,
                settings_subtab,
                snap,
                cfg,
                pal,
                autostart,
                monitor_count,
                ping_ms,
                active_apps,
                etw_live,
                export_feedback,
                hovered,
                mouse_x,
                mouse_y,
                dpi,
            ) {
                let _ = BitBlt(hdc, 0, 0, w_px, h_px, self.mem_dc, 0, 0, SRCCOPY);
            }
            let _ = EndPaint(hwnd, &ps);
        }
    }
}

impl Drop for FlyoutRenderer {
    fn drop(&mut self) {
        self.discard();
    }
}
