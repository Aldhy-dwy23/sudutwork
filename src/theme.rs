use serde::{Deserialize, Serialize};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD, RegCloseKey, RegGetValueW, RegOpenKeyExW,
};
use windows::core::w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Win32 COLORREF is 0x00BBGGRR
    pub const fn to_colorref(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }

    pub const fn from_colorref(cr: u32) -> Self {
        Self {
            r: (cr & 0xFF) as u8,
            g: ((cr >> 8) & 0xFF) as u8,
            b: ((cr >> 16) & 0xFF) as u8,
        }
    }

    pub fn to_d2d(self, alpha: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r as f32 / 255.0,
            g: self.g as f32 / 255.0,
            b: self.b as f32 / 255.0,
            a: alpha,
        }
    }

    /// Convert HSV (h: 0..360, s: 0..1, v: 0..1) to RGB for smooth Hue picker bar.
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h.rem_euclid(360.0);
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        Self {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }

    pub fn to_hue(self) -> f32 {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        if delta < 1e-4 {
            return 0.0;
        }
        let h = if (max - r).abs() < 1e-4 {
            60.0 * (((g - b) / delta) % 6.0)
        } else if (max - g).abs() < 1e-4 {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };
        h.rem_euclid(360.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorPreset {
    #[default]
    FluentCyan,
    ClassicEmber,
    EmeraldPulse,
    IndigoCoral,
    GraphiteMono,
    Custom,
}

impl ColorPreset {
    pub const BUILTIN: [ColorPreset; 5] = [
        ColorPreset::FluentCyan,
        ColorPreset::ClassicEmber,
        ColorPreset::EmeraldPulse,
        ColorPreset::IndigoCoral,
        ColorPreset::GraphiteMono,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ColorPreset::FluentCyan => "Fluent Cyan",
            ColorPreset::ClassicEmber => "Classic Ember",
            ColorPreset::EmeraldPulse => "Emerald Pulse",
            ColorPreset::IndigoCoral => "Indigo Coral",
            ColorPreset::GraphiteMono => "Monochrome",
            ColorPreset::Custom => "Manual",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            ColorPreset::FluentCyan => "Cyan",
            ColorPreset::ClassicEmber => "Ember",
            ColorPreset::EmeraldPulse => "Emerald",
            ColorPreset::IndigoCoral => "Indigo",
            ColorPreset::GraphiteMono => "Mono",
            ColorPreset::Custom => "Custom",
        }
    }

    pub fn colors(self, is_dark: bool, custom_down: Rgb, custom_up: Rgb) -> (Rgb, Rgb) {
        match self {
            ColorPreset::FluentCyan => {
                if is_dark {
                    (Rgb::new(56, 189, 248), Rgb::new(251, 191, 36))
                } else {
                    (Rgb::new(2, 132, 199), Rgb::new(217, 119, 6))
                }
            }
            ColorPreset::ClassicEmber => {
                if is_dark {
                    (Rgb::new(251, 146, 60), Rgb::new(250, 204, 21))
                } else {
                    (Rgb::new(234, 88, 12), Rgb::new(202, 138, 4))
                }
            }
            ColorPreset::EmeraldPulse => {
                if is_dark {
                    (Rgb::new(52, 211, 153), Rgb::new(96, 165, 250))
                } else {
                    (Rgb::new(5, 150, 105), Rgb::new(37, 99, 235))
                }
            }
            ColorPreset::IndigoCoral => {
                if is_dark {
                    (Rgb::new(129, 140, 248), Rgb::new(251, 113, 133))
                } else {
                    (Rgb::new(79, 70, 229), Rgb::new(225, 29, 72))
                }
            }
            ColorPreset::GraphiteMono => {
                if is_dark {
                    (Rgb::new(244, 244, 245), Rgb::new(161, 161, 170))
                } else {
                    (Rgb::new(24, 24, 27), Rgb::new(113, 113, 122))
                }
            }
            ColorPreset::Custom => (custom_down, custom_up),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedPalette {
    pub is_dark: bool,
    pub download: Rgb,
    pub upload: Rgb,
    pub text_primary: D2D1_COLOR_F,
    pub text_secondary: D2D1_COLOR_F,
    pub text_muted: D2D1_COLOR_F,
    pub taskbar_hover_bg: D2D1_COLOR_F,
    pub taskbar_hover_border: D2D1_COLOR_F,
    pub floating_bg: D2D1_COLOR_F,
    pub flyout_tint: D2D1_COLOR_F,
    pub card_bg: D2D1_COLOR_F,
    pub card_border: D2D1_COLOR_F,
    pub control_bg: D2D1_COLOR_F,
    pub control_hover_bg: D2D1_COLOR_F,
    pub control_active_bg: D2D1_COLOR_F,
    pub divider: D2D1_COLOR_F,
    pub graph_grid: D2D1_COLOR_F,
    pub online_dot: D2D1_COLOR_F,
    pub offline_dot: D2D1_COLOR_F,
}

impl ResolvedPalette {
    pub fn build(is_dark: bool, preset: ColorPreset, custom_down: Rgb, custom_up: Rgb) -> Self {
        let (download, upload) = preset.colors(is_dark, custom_down, custom_up);
        if is_dark {
            Self {
                is_dark,
                download,
                upload,
                text_primary: rgba(244, 244, 246, 0.96),
                text_secondary: rgba(196, 200, 210, 0.78),
                text_muted: rgba(164, 170, 184, 0.56),
                taskbar_hover_bg: rgba(255, 255, 255, 0.08),
                taskbar_hover_border: rgba(255, 255, 255, 0.11),
                floating_bg: rgba(24, 25, 29, 0.88),
                flyout_tint: rgba(22, 24, 29, 0.76),
                card_bg: rgba(255, 255, 255, 0.05),
                card_border: rgba(255, 255, 255, 0.09),
                control_bg: rgba(255, 255, 255, 0.06),
                control_hover_bg: rgba(255, 255, 255, 0.12),
                control_active_bg: download.to_d2d(0.24),
                divider: rgba(255, 255, 255, 0.08),
                graph_grid: rgba(255, 255, 255, 0.07),
                online_dot: rgba(52, 211, 153, 1.0),
                offline_dot: rgba(148, 163, 184, 0.7),
            }
        } else {
            Self {
                is_dark,
                download,
                upload,
                text_primary: rgba(20, 22, 27, 0.94),
                text_secondary: rgba(63, 68, 80, 0.82),
                text_muted: rgba(98, 104, 118, 0.65),
                taskbar_hover_bg: rgba(0, 0, 0, 0.06),
                taskbar_hover_border: rgba(0, 0, 0, 0.09),
                floating_bg: rgba(246, 247, 250, 0.92),
                flyout_tint: rgba(244, 246, 250, 0.80),
                card_bg: rgba(0, 0, 0, 0.035),
                card_border: rgba(0, 0, 0, 0.08),
                control_bg: rgba(0, 0, 0, 0.045),
                control_hover_bg: rgba(0, 0, 0, 0.09),
                control_active_bg: download.to_d2d(0.18),
                divider: rgba(0, 0, 0, 0.08),
                graph_grid: rgba(0, 0, 0, 0.07),
                online_dot: rgba(16, 185, 129, 1.0),
                offline_dot: rgba(148, 163, 184, 0.8),
            }
        }
    }
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Reads Windows 11 taskbar theme (`SystemUsesLightTheme`: 0 = Dark, 1 = Light).
pub fn system_uses_dark_theme() -> bool {
    // SAFETY: Reading a standard HKCU registry DWORD value with valid null-terminated UTF-16 literals.
    unsafe {
        let mut hkey = Default::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            0,
            KEY_READ,
            &mut hkey,
        );
        if status.is_err() {
            return true;
        }
        let mut val: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let get_status = RegGetValueW(
            hkey,
            None,
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut val as *mut u32 as *mut _),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if get_status.is_err() {
            true
        } else {
            val == 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let c = Rgb::from_hex("#38BDF8").expect("valid hex");
        assert_eq!(c, Rgb::new(0x38, 0xBD, 0xF8));
        assert_eq!(c.to_hex(), "#38BDF8");
        assert!(Rgb::from_hex("invalid").is_none());
    }

    #[test]
    fn colorref_roundtrip() {
        let c = Rgb::new(251, 146, 60);
        assert_eq!(Rgb::from_colorref(c.to_colorref()), c);
    }

    #[test]
    fn hsv_primary_hues() {
        assert_eq!(Rgb::from_hsv(0.0, 1.0, 1.0), Rgb::new(255, 0, 0));
        assert_eq!(Rgb::from_hsv(120.0, 1.0, 1.0), Rgb::new(0, 255, 0));
        assert_eq!(Rgb::from_hsv(240.0, 1.0, 1.0), Rgb::new(0, 0, 255));
    }

    #[test]
    fn presets_count_is_five() {
        assert_eq!(ColorPreset::BUILTIN.len(), 5);
    }
}
