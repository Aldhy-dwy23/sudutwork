use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLEARTYPE_NATURAL_QUALITY, CLIP_DEFAULT_PRECIS,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_LEFT, DT_NOCLIP,
    DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_TOP, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW,
    FW_BOLD, FW_NORMAL, HBITMAP, HDC, HFONT, HGDIOBJ, OUT_TT_PRECIS, SelectObject, SetBkMode,
    SetTextColor, TRANSPARENT,
};
use windows::core::w;

/// Pre-allocated 32-bit premultiplied BGRA pixel surface + GDI alpha-text mask.
/// Zero heap allocations per frame and zero Direct2D/WARP DLL overhead.
pub struct PixelCanvas {
    pub dc: HDC,
    bitmap: HBITMAP,
    old_bmp: HGDIOBJ,
    bits: *mut u32,
    mask_dc: HDC,
    mask_bmp: HBITMAP,
    mask_old: HGDIOBJ,
    mask_bits: *mut u32,
    pub width: i32,
    pub height: i32,
    font_dpi: u32,
    pub font_num: HFONT,
    pub font_bold: HFONT,
    pub font_scale: HFONT,
}

impl PixelCanvas {
    pub fn new() -> Self {
        // SAFETY: Creating lightweight memory DCs on UI thread.
        let (dc, mask_dc) = unsafe {
            let dc = CreateCompatibleDC(HDC::default());
            let mask_dc = CreateCompatibleDC(HDC::default());
            SetBkMode(mask_dc, TRANSPARENT);
            SetTextColor(mask_dc, COLORREF(0x00FF_FFFF));
            (dc, mask_dc)
        };
        Self {
            dc,
            bitmap: HBITMAP::default(),
            old_bmp: HGDIOBJ::default(),
            bits: std::ptr::null_mut(),
            mask_dc,
            mask_bmp: HBITMAP::default(),
            mask_old: HGDIOBJ::default(),
            mask_bits: std::ptr::null_mut(),
            width: 0,
            height: 0,
            font_dpi: 0,
            font_num: HFONT::default(),
            font_bold: HFONT::default(),
            font_scale: HFONT::default(),
        }
    }

    pub fn ensure(&mut self, w: i32, h: i32, dpi: u32) -> bool {
        let w = w.max(1);
        let h = h.max(1);
        if self.width != w || self.height != h || self.bits.is_null() {
            self.recreate_dibs(w, h);
        }
        if self.font_dpi != dpi || self.font_num.0.is_null() {
            self.recreate_fonts(dpi);
        }
        !self.bits.is_null() && !self.mask_bits.is_null()
    }

    fn recreate_dibs(&mut self, w: i32, h: i32) {
        // SAFETY: Replacing GDI DIBSections owned exclusively by `self`.
        unsafe {
            if !self.bitmap.0.is_null() {
                SelectObject(self.dc, self.old_bmp);
                let _ = DeleteObject(self.bitmap);
                self.bitmap = HBITMAP::default();
                self.bits = std::ptr::null_mut();
            }
            if !self.mask_bmp.0.is_null() {
                SelectObject(self.mask_dc, self.mask_old);
                let _ = DeleteObject(self.mask_bmp);
                self.mask_bmp = HBITMAP::default();
                self.mask_bits = std::ptr::null_mut();
            }

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down 32-bit BGRA
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut p1: *mut core::ffi::c_void = std::ptr::null_mut();
            if let Ok(b1) = CreateDIBSection(self.dc, &bmi, DIB_RGB_COLORS, &mut p1, None, 0) {
                self.old_bmp = SelectObject(self.dc, b1);
                self.bitmap = b1;
                self.bits = p1 as *mut u32;
            }
            let mut p2: *mut core::ffi::c_void = std::ptr::null_mut();
            if let Ok(b2) = CreateDIBSection(self.mask_dc, &bmi, DIB_RGB_COLORS, &mut p2, None, 0) {
                self.mask_old = SelectObject(self.mask_dc, b2);
                self.mask_bmp = b2;
                self.mask_bits = p2 as *mut u32;
            }
            self.width = w;
            self.height = h;
        }
    }

    fn recreate_fonts(&mut self, dpi: u32) {
        let scale = (dpi.max(96) as f32) / 96.0;
        let make = |pt: f32, weight: u32| -> HFONT {
            let h = -((pt * scale).round() as i32).max(8);
            // SAFETY: Creating standard Segoe UI GDI font with grayscale anti-aliasing.
            unsafe {
                CreateFontW(
                    h,
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    0,
                    OUT_TT_PRECIS.0 as u32,
                    CLIP_DEFAULT_PRECIS.0 as u32,
                    CLEARTYPE_NATURAL_QUALITY,
                    0,
                    w!("Segoe UI"),
                )
            }
        };
        // SAFETY: Freeing previous fonts owned exclusively by `self`.
        unsafe {
            if !self.font_num.0.is_null() {
                let _ = DeleteObject(self.font_num);
            }
            if !self.font_bold.0.is_null() {
                let _ = DeleteObject(self.font_bold);
            }
            if !self.font_scale.0.is_null() {
                let _ = DeleteObject(self.font_scale);
            }
        }
        self.font_num = make(13.0, FW_NORMAL.0);
        self.font_bold = make(13.0, FW_BOLD.0);
        self.font_scale = make(12.5, FW_NORMAL.0);
        self.font_dpi = dpi;
    }

    pub fn clear_with(&mut self, fill_bgra: u32) {
        if self.bits.is_null() {
            return;
        }
        // SAFETY: `bits` points to `width * height` valid `u32` pixels.
        unsafe {
            std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize)
                .fill(fill_bgra);
        }
    }

    #[inline(always)]
    pub(super) fn blend_px(&mut self, x: i32, y: i32, r: f32, g: f32, b: f32, a: f32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || a <= 0.001 {
            return;
        }
        let a = a.min(1.0);
        let idx = (y * self.width + x) as usize;
        // SAFETY: Bounds checked above against `width * height`.
        let dst = unsafe { *self.bits.add(idx) };
        let da = ((dst >> 24) & 0xFF) as f32 / 255.0;
        let dr = ((dst >> 16) & 0xFF) as f32 / 255.0;
        let dg = ((dst >> 8) & 0xFF) as f32 / 255.0;
        let db = (dst & 0xFF) as f32 / 255.0;

        let inv = 1.0 - a;
        let out_a = (a + da * inv).clamp(0.0, 1.0);
        let out_r = (r * a + dr * inv).clamp(0.0, 1.0);
        let out_g = (g * a + dg * inv).clamp(0.0, 1.0);
        let out_b = (b * a + db * inv).clamp(0.0, 1.0);

        let px = (((out_a * 255.0 + 0.5) as u32) << 24)
            | (((out_r * 255.0 + 0.5) as u32) << 16)
            | (((out_g * 255.0 + 0.5) as u32) << 8)
            | ((out_b * 255.0 + 0.5) as u32);
        // SAFETY: Bounds checked above.
        unsafe {
            *self.bits.add(idx) = px;
        }
    }

    /// Crisp GDI alpha-masked text compositing onto transparent premultiplied BGRA surface.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_alpha(
        &mut self,
        text: &str,
        font: HFONT,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        right_align: bool,
        top_align: bool,
        color: D2D1_COLOR_F,
    ) {
        if text.is_empty() || self.mask_bits.is_null() {
            return;
        }
        let x0 = x.clamp(0, self.width);
        let y0 = y.clamp(0, self.height);
        let x1 = (x + w).clamp(0, self.width);
        let y1 = (y + h).clamp(0, self.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }

        let mut wide = [0u16; 32];
        let mut len = 0usize;
        for u in text.encode_utf16() {
            if len >= wide.len() {
                break;
            }
            wide[len] = u;
            len += 1;
        }

        // Clear only the text bounding box inside mask DIB
        for py in y0..y1 {
            let row = (py * self.width) as usize;
            // SAFETY: Bounds clamped to `0..width` and `0..height`.
            unsafe {
                std::slice::from_raw_parts_mut(
                    self.mask_bits.add(row + x0 as usize),
                    (x1 - x0) as usize,
                )
                .fill(0);
            }
        }

        let mut rc = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let mut flags = DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP;
        flags |= if right_align { DT_RIGHT } else { DT_LEFT };
        flags |= if top_align { DT_TOP } else { DT_VCENTER };

        // SAFETY: Valid GDI DC, font, and UTF-16 stack slice.
        unsafe {
            let old = SelectObject(self.mask_dc, font);
            let _ = DrawTextW(self.mask_dc, &mut wide[..len], &mut rc, flags);
            SelectObject(self.mask_dc, old);
        }

        // Composite ClearType subpixel luminance with sRGB-aware contrast lift (t^0.75)
        for py in y0..y1 {
            let row = (py * self.width) as usize;
            for px in x0..x1 {
                // SAFETY: Bounds clamped above.
                let m = unsafe { *self.mask_bits.add(row + px as usize) };
                let mr = (m >> 16) & 0xFF;
                let mg = (m >> 8) & 0xFF;
                let mb = m & 0xFF;
                let lum = (mr * 77 + mg * 150 + mb * 29) >> 8;
                if lum > 0 {
                    let t = lum as f32 / 255.0;
                    let cov = (t * t.sqrt()).sqrt();
                    self.blend_px(px, py, color.r, color.g, color.b, cov * color.a);
                }
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn bgra_pixels(&self) -> Option<&[u32]> {
        if self.bits.is_null() || self.width <= 0 || self.height <= 0 {
            return None;
        }
        let len = (self.width * self.height) as usize;
        // SAFETY: `self.bits` points to `width * height` valid premultiplied BGRA pixels owned by `self`.
        Some(unsafe { std::slice::from_raw_parts(self.bits, len) })
    }
}

impl Drop for PixelCanvas {
    fn drop(&mut self) {
        // SAFETY: Releasing all GDI resources owned exclusively by `self`.
        unsafe {
            if !self.bitmap.0.is_null() {
                SelectObject(self.dc, self.old_bmp);
                let _ = DeleteObject(self.bitmap);
            }
            if !self.mask_bmp.0.is_null() {
                SelectObject(self.mask_dc, self.mask_old);
                let _ = DeleteObject(self.mask_bmp);
            }
            if !self.font_num.0.is_null() {
                let _ = DeleteObject(self.font_num);
            }
            if !self.font_bold.0.is_null() {
                let _ = DeleteObject(self.font_bold);
            }
            if !self.font_scale.0.is_null() {
                let _ = DeleteObject(self.font_scale);
            }
            if !self.dc.0.is_null() {
                let _ = DeleteDC(self.dc);
            }
            if !self.mask_dc.0.is_null() {
                let _ = DeleteDC(self.mask_dc);
            }
        }
    }
}
