use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::config::{AppConfig, IndicatorStyle, TaskbarDisplayMode, ThemeMode};
use crate::connections::AppConnSummary;
use crate::i18n::Language;
use crate::metrics::{AdapterInfo, HISTORY_LEN, NetworkSnapshot, SpeedSample};
use crate::render::{FlyoutRenderer, GraphicsContext, LayeredBarRenderer, bar_logical_size};
use crate::storage::{DailyTotals, DateKey, DayBar, UsageSummary};
use crate::theme::{ColorPreset, ResolvedPalette};
use crate::ui::layout::{FLYOUT_HEIGHT, FLYOUT_WIDTH, FlyoutLayout, FlyoutTab, SettingsSubTab};

fn save_bmp_rgba(path: &Path, bgra: &[u32], width: i32, height: i32) {
    let w = width as u32;
    let h = height as u32;
    let pixel_bytes = w * h * 4;
    let file_size = 54 + pixel_bytes;

    let mut hdr = [0u8; 54];
    hdr[0..2].copy_from_slice(b"BM");
    hdr[2..6].copy_from_slice(&file_size.to_le_bytes());
    hdr[10..14].copy_from_slice(&54u32.to_le_bytes());
    hdr[14..18].copy_from_slice(&40u32.to_le_bytes());
    hdr[18..22].copy_from_slice(&width.to_le_bytes());
    hdr[22..26].copy_from_slice(&(-height).to_le_bytes()); // top-down
    hdr[26..28].copy_from_slice(&1u16.to_le_bytes());
    hdr[28..30].copy_from_slice(&32u16.to_le_bytes());
    hdr[34..38].copy_from_slice(&pixel_bytes.to_le_bytes());

    let mut f = File::create(path).expect("create bmp");
    f.write_all(&hdr).expect("write hdr");
    // SAFETY: `bgra` slice covers `pixel_bytes` contiguous bytes in premultiplied BGRA layout.
    let raw =
        unsafe { std::slice::from_raw_parts(bgra.as_ptr() as *const u8, pixel_bytes as usize) };
    f.write_all(raw).expect("write pixels");
}

fn sample_snapshot() -> NetworkSnapshot {
    let mut history = [SpeedSample::default(); HISTORY_LEN];
    for (i, slot) in history.iter_mut().enumerate() {
        let t = i as f64;
        let dl_mb =
            (14.0 + 18.0 * (t * 0.16).sin() + 9.0 * (t * 0.37).cos() + 0.35 * t).clamp(2.5, 48.0);
        let ul_mb = (3.0 + 3.2 * (t * 0.21 + 1.0).cos() + 1.8 * (t * 0.43).sin()).clamp(0.6, 11.5);
        *slot = SpeedSample {
            download_bps: dl_mb * 1_048_576.0,
            upload_bps: ul_mb * 1_048_576.0,
        };
    }
    let dl_now = 42.8 * 1_048_576.0;
    let ul_now = 6.4 * 1_048_576.0;
    let today = DateKey {
        year: 2026,
        month: 12,
        day: 9,
    };
    let mut days = [DayBar::default(); 7];
    let rx_gbs = [2.1, 3.8, 1.9, 6.4, 5.2, 3.1, 4.82];
    let tx_gbs = [0.35, 0.62, 0.28, 0.91, 0.84, 0.49, 0.78];
    let mut d = today;
    for i in (0..7).rev() {
        days[i] = DayBar {
            date: Some(d),
            rx_bytes: (rx_gbs[i] * 1_073_741_824.0) as u64,
            tx_bytes: (tx_gbs[i] * 1_073_741_824.0) as u64,
        };
        d = d.prev_day();
    }

    NetworkSnapshot {
        download_bps: dl_now,
        upload_bps: ul_now,
        peak_download_bps: 48.4 * 1_048_576.0,
        peak_upload_bps: 11.2 * 1_048_576.0,
        graph_scale_bps: 50.0 * 1_048_576.0,
        session_rx_bytes: (3.46_f64 * 1_073_741_824.0) as u64,
        session_tx_bytes: (518.0_f64 * 1_048_576.0) as u64,
        is_online: true,
        active_adapter_name: "Wi-Fi (Intel Wi-Fi 6E AX211)".to_string(),
        adapters: vec![AdapterInfo {
            name: "Wi-Fi".to_string(),
            description: "Intel Wi-Fi 6E AX211 160MHz".to_string(),
            is_up: true,
            link_speed_mbps: 1200,
        }],
        history,
        usage: UsageSummary {
            today: DailyTotals {
                rx_bytes: (4.82_f64 * 1_073_741_824.0) as u64,
                tx_bytes: (798.0_f64 * 1_048_576.0) as u64,
            },
            month: DailyTotals {
                rx_bytes: (128.4_f64 * 1_073_741_824.0) as u64,
                tx_bytes: (18.9_f64 * 1_073_741_824.0) as u64,
            },
            last_7_days: days,
        },
    }
}

fn sample_apps() -> Vec<AppConnSummary> {
    vec![
        AppConnSummary {
            process_name: "steam.exe".into(),
            tcp_count: 6,
            udp_count: 2,
            dl_bps: Some(28.4 * 1_048_576.0),
            ul_bps: Some(1.2 * 1_048_576.0),
        },
        AppConnSummary {
            process_name: "chrome.exe".into(),
            tcp_count: 14,
            udp_count: 4,
            dl_bps: Some(11.6 * 1_048_576.0),
            ul_bps: Some(2.1 * 1_048_576.0),
        },
        AppConnSummary {
            process_name: "Discord.exe".into(),
            tcp_count: 3,
            udp_count: 5,
            dl_bps: Some(1.8 * 1_048_576.0),
            ul_bps: Some(1.9 * 1_048_576.0),
        },
        AppConnSummary {
            process_name: "Code.exe".into(),
            tcp_count: 5,
            udp_count: 0,
            dl_bps: Some(640.0 * 1024.0),
            ul_bps: Some(820.0 * 1024.0),
        },
        AppConnSummary {
            process_name: "svchost.exe".into(),
            tcp_count: 4,
            udp_count: 8,
            dl_bps: Some(210.0 * 1024.0),
            ul_bps: Some(95.0 * 1024.0),
        },
    ]
}

#[test]
#[ignore]
fn render_readme_screenshots() {
    let out_dir = Path::new(
        r"C:\Users\aldhy_dw2\.gemini\antigravity\brain\29580102-6f68-4916-8ecf-3b0c8a26ea14\scratch\ui_shots",
    );
    std::fs::create_dir_all(out_dir).expect("mkdir ui_shots");

    let gfx = GraphicsContext::new().expect("d2d/dwrite");
    let layout = FlyoutLayout::build();
    let snap = sample_snapshot();
    let apps = sample_apps();
    let mut cfg = AppConfig {
        language: Language::English,
        ..AppConfig::default()
    };
    let mut flyout = FlyoutRenderer::new();

    let dpi = 192u32; // Crisp 2x HiDPI
    let scale = dpi as f32 / 96.0;
    let fw = (FLYOUT_WIDTH * scale).round() as i32;
    let fh = (FLYOUT_HEIGHT * scale).round() as i32;

    let mut render_fly =
        |filename: &str, tab: FlyoutTab, sub: SettingsSubTab, dark: bool, preset: ColorPreset| {
            cfg.color_preset = preset;
            cfg.theme_mode = if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            let pal = ResolvedPalette::build(
                dark,
                preset,
                cfg.custom_download_rgb(),
                cfg.custom_upload_rgb(),
            );
            flyout.render_to_dc(
                &gfx, &layout, tab, sub, &snap, &cfg, &pal, true, 1, 14, &apps, true, None, None,
                -999.0, -999.0, dpi,
            );
            if let Some(px) = flyout.bgra_pixels() {
                save_bmp_rgba(&out_dir.join(filename), px, fw, fh);
            }
        };

    render_fly(
        "flyout_monitor_dark.bmp",
        FlyoutTab::Monitor,
        SettingsSubTab::Display,
        true,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_monitor_light.bmp",
        FlyoutTab::Monitor,
        SettingsSubTab::Display,
        false,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_riwayat_dark.bmp",
        FlyoutTab::History,
        SettingsSubTab::Display,
        true,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_riwayat_light.bmp",
        FlyoutTab::History,
        SettingsSubTab::Display,
        false,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_setting_tampilan.bmp",
        FlyoutTab::Settings,
        SettingsSubTab::Display,
        true,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_setting_warna.bmp",
        FlyoutTab::Settings,
        SettingsSubTab::Color,
        true,
        ColorPreset::FluentCyan,
    );
    render_fly(
        "flyout_setting_sistem.bmp",
        FlyoutTab::Settings,
        SettingsSubTab::System,
        true,
        ColorPreset::FluentCyan,
    );

    // Render 4 crisp taskbar widget variants using realistic 5.0 MB/s scale so labels fit cleanly
    let mut bar_snap = sample_snapshot();
    bar_snap.download_bps = 3.8 * 1_048_576.0;
    bar_snap.upload_bps = 0.6 * 1_048_576.0;
    bar_snap.graph_scale_bps = 5.0 * 1_048_576.0;
    for slot in bar_snap.history.iter_mut() {
        slot.download_bps *= 0.095;
        slot.upload_bps *= 0.095;
    }

    let mut bar = LayeredBarRenderer::new();
    let bar_cases = [
        (
            "bar_dark_both.bmp",
            true,
            TaskbarDisplayMode::Both,
            IndicatorStyle::Triangle,
            ColorPreset::FluentCyan,
        ),
        (
            "bar_dark_du.bmp",
            true,
            TaskbarDisplayMode::SpeedOnly,
            IndicatorStyle::LetterDU,
            ColorPreset::ClassicEmber,
        ),
        (
            "bar_dark_graph.bmp",
            true,
            TaskbarDisplayMode::GraphOnly,
            IndicatorStyle::Triangle,
            ColorPreset::EmeraldPulse,
        ),
        (
            "bar_light_both.bmp",
            false,
            TaskbarDisplayMode::Both,
            IndicatorStyle::Both,
            ColorPreset::FluentCyan,
        ),
    ];
    for (fname, dark, mode, style, preset) in bar_cases {
        let bcfg = AppConfig {
            language: Language::English,
            display_mode: mode,
            indicator_style: style,
            color_preset: preset,
            ..AppConfig::default()
        };
        let pal = ResolvedPalette::build(
            dark,
            preset,
            bcfg.custom_download_rgb(),
            bcfg.custom_upload_rgb(),
        );
        let (lw, lh) = bar_logical_size(&bcfg);
        let bw = (lw * scale).round() as i32;
        let bh = (lh * scale).round() as i32;
        bar.render_frame(&bar_snap, &bcfg, &pal, false, 0, 0, bw, bh, dpi);
        if let Some(px) = bar.bgra_pixels() {
            save_bmp_rgba(&out_dir.join(fname), px, bw, bh);
        }
    }
}

#[test]
fn docked_widget_has_nonzero_alpha_hitbox_at_rest() {
    let mut bar = LayeredBarRenderer::new();
    let cfg = AppConfig::default();
    let snap = NetworkSnapshot::default();
    let pal = ResolvedPalette::build(
        true,
        ColorPreset::FluentCyan,
        cfg.custom_download_rgb(),
        cfg.custom_upload_rgb(),
    );
    assert!(bar.render_frame(&snap, &cfg, &pal, false, 0, 0, 166, 48, 96));
    let px = bar.bgra_pixels().expect("dib pixels");
    assert!(
        px.iter().all(|p| ((p >> 24) & 0xFF) >= 8),
        "every pixel inside docked taskbar widget must have alpha >= 8 for instant hit-testing"
    );
}
