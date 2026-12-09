# SudutWork

<p align="center">
  <img src="docs/images/logo.png" alt="SudutWork logo" width="144">
</p>

<h3 align="center">Realtime Windows 10 &amp; 11 taskbar speed monitor in Pure Rust. Ultra-light, zero bloat.</h3>

<p align="center">
  Built with native Win32, GDI, Direct2D &amp; ETW by <b>RareCeh.Dev</b>.<br>
  No background services, no kernel drivers, no Electron, no runtime installers.
</p>

<p align="center">
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/badge/Download%20for-Windows%20(64--bit)-0ea5e9?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0yIDMuNWw4LjUtMS4ydjguMkgyek0xMS41IDIuMkwyMiAuOHY5LjdIMTEuNXpNMiAxMS41aDguNXY4LjJMMiAxOC41ek0xMS41IDExLjVIMjJ2OS43bC0xMC41LTEuNHoiLz48L3N2Zz4%3D" alt="Download for Windows (64-bit)" height="34"></a>
  &nbsp;
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/badge/Portable%20Single%20EXE-0.76%20MB-10b981?style=flat-square" alt="Portable Single EXE" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/github/v/release/Aldhy-dwy23/sudutwork?logo=github" alt="Latest release"></a>
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases"><img src="https://img.shields.io/github/downloads/Aldhy-dwy23/sudutwork/total?logo=github" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/tests-17%20passed-22c55e?logo=rust" alt="17 tests passing">
  <img src="https://img.shields.io/badge/clippy-0%20warnings-22c55e?logo=rust" alt="Clippy clean">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20(x64)-0078D6?logo=windows" alt="Windows 10 and 11 x64">
  <img src="https://img.shields.io/badge/Rust-Pure%20Native-orange?logo=rust" alt="Pure Rust">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#why-sudutwork">Why SudutWork</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#security--privacy">Security</a> ·
  <a href="#contributors">Contributors</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<table align="center">
  <tr>
    <td align="center" width="210"><h1>~1.7 MB</h1><b>Working Set RAM</b><br><sub>single lightweight process, zero idle CPU</sub></td>
    <td align="center" width="210"><h1>0.76 MB</h1><b>Standalone Binary</b><br><sub>0 third-party DLLs, no VC++ / .NET needed</sub></td>
    <td align="center" width="210"><h1>ETW Live</h1><b>Per-App Speeds</b><br><sub>kernel network tracing + TCP/UDP fallback</sub></td>
    <td align="center" width="210"><h1>100% Free</h1><b>MIT Open Source</b><br><sub>no ads, no telemetry, no nag screens</sub></td>
  </tr>
</table>

---

## Why SudutWork?

Modern Windows 11 removed native third-party taskbar DeskBands, forcing most traffic monitors either into bulky floating boxes or heavy web-based overlays. **SudutWork** uses a hardware-composited `UpdateLayeredWindow` ClearType/GDI taskbar overlay paired with an on-demand Direct2D Windows 11 Fluent control panel — matching classic tools like NetWorx in footprint while adding modern theming, per-app live bandwidth inspection, and full Windows 11 & Windows 10 layout controls.

| Feature | **SudutWork** | Classic DeskBand Monitors | Windows Task Manager |
| :--- | :---: | :---: | :---: |
| **Native Windows 11 & Windows 10 Taskbar** | **Yes** (left, right, or free dock) | Legacy DeskBand / workaround | Separate full window |
| **Memory Footprint (Working Set)** | **~1.7 – 4.5 MB** | ~4 MB | ~35+ MB |
| **Background Services / Drivers** | **0** (single process) | Often installs service | OS built-in |
| **Per-App Live Download / Upload Speed** | **Yes** (on-demand ETW) | Partial / separate tool | Yes (inside heavy UI) |
| **Themes, Custom Colors & Opacity** | **Dark / Light / Auto + 5 presets + Hue + 20–100%** | Basic colors | Static |
| **7-Day History + Desktop CSV Export** | **Yes** (`usage_daily.tsv`) | Yes | Last 60s only |
| **Open Source** | **Yes (MIT)** | Proprietary / Paid | No |

---

## Download

Pick the package that fits your workflow on the [Releases page](https://github.com/Aldhy-dwy23/sudutwork/releases/latest):

| File | Size | Best for |
| :--- | :---: | :--- |
| **`SudutWork_Setup_<ver>.exe`** | `~2.3 MB` | **Recommended for most users.** Installs cleanly to `Program Files`, creates Desktop & Start Menu shortcuts, and optionally configures a UAC-free logon task so live per-app ETW speeds work out of the box. |
| **`SudutWork_Portable_<ver>.exe`** | `~0.76 MB` | **Zero-install portable binary.** Run directly from any folder or USB drive with zero external DLLs. Settings and history are stored under `%APPDATA%\SudutWork`. |
| **`SHA256SUMS.txt`** | `< 1 KB` | Cryptographic SHA-256 hashes to verify download integrity. |

> [!NOTE]
> **Windows SmartScreen:** SudutWork releases are not yet signed with a paid Authenticode certificate, so Windows Defender SmartScreen may show *"Windows protected your PC"* on first launch. Verify your file against `SHA256SUMS.txt` (see [SECURITY.md](SECURITY.md)), then click **More info** -> **Run anyway**.

### System Requirements

- **OS:** Windows 10 (build 15063+) or Windows 11, **64-bit (`x64`)**
- **Dependencies:** None (100% static CRT/unwind, built-in Windows DLLs only)
- **Live Per-App Bandwidth (ETW):** Requires administrator privileges (handled seamlessly via the installer's optional logon task). Without admin privileges, SudutWork runs normally and automatically falls back to showing active TCP/UDP connection counts per app.

---

## What It Does

### Taskbar Speed Widget
- **4 Display Modes**: `Lengkap` (speeds + realtime sparkline graph), `Angka` (speed readout only), `Grafik` (graph only), or `Unduh` (download speed only).
- **5 Indicator Styles**: `▲ ▼`, bold `U: D:`, bold `▲U: ▼D:`, `↑ ↓`, or minimalist dots `● ●`.
- **Flexible Positioning**: Dock left (`Kiri`), dock right next to the system tray (`Kanan`), fine-tune `Geser X`, swap Download/Upload row order, choose target monitor, or drag freely (`Bebas`) anywhere on screen.
- **Discreet Focus Mode**: Smooth taskbar opacity/brightness slider (`20%` – `100%`) plus optional `Auto-Hide` when another app goes fullscreen.

### Fluent Control Panel (`Monitor` · `Riwayat` · `Setting`)
- **Monitor Tab**: Realtime Download & Upload hero numbers (`MB/s` default, `Auto B/s`, or `Mbps`), live scrolling dual-series chart, active adapter info, and on-demand live ICMP ping (`1.1.1.1`).
- **Riwayat Tab**: Today's and monthly totals, 7-day bar summary, 1-click Desktop CSV export (OneDrive Desktop supported), and **Aplikasi Aktif** showing live per-process Download/Upload speed via Windows Kernel Network ETW.
- **Setting Tab**: Clean Windows 11 Fluent 3-subpage controls (`Tampilan` | `Warna` | `Sistem`) with 5 curated color presets + live custom Hue spectrum & Win32 color picker.

---

## Security & Privacy

SudutWork is engineered to do one job without exposing your machine:
- **Zero listening ports**, **zero hidden services**, **zero telemetry**.
- Calls `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` on startup to prevent DLL search-order hijacking.
- Uses reparse-point-aware file I/O (`FILE_FLAG_OPEN_REPARSE_POINT`) to resist NTFS symlink/junction attacks, and resolves `%SystemRoot%\System32` binaries explicitly.

Read the full security breakdown and hash verification steps in [SECURITY.md](SECURITY.md).

---

## Contributors

<table>
  <tr>
    <td align="center" width="280">
      <a href="https://github.com/Aldhy-dwy23">
        <img src="https://avatars.githubusercontent.com/u/112638460?v=4&s=128" width="76" height="76" alt="Aldhy-dwy23"><br>
        <b>@Aldhy-dwy23</b>
      </a><br>
      <sub><b>RareCeh.Dev</b> · <b>60%</b></sub><br>
      <sub>Project Creator, Product Direction, UI/UX Specs, Benchmarking &amp; Verification</sub>
    </td>
    <td align="center" width="280">
      <img src="docs/images/gemini.svg" width="76" height="76" alt="Google Gemini"><br>
      <b>Google Gemini</b><br>
      <sub><b>Antigravity AI</b> · <b>40%</b></sub><br>
      <sub>Rust/Win32 Architecture, Implementation, Packaging &amp; Security Hardening</sub>
    </td>
  </tr>
</table>

---

## Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (Edition 2024, `x86_64-pc-windows-gnullvm` or `x86_64-pc-windows-msvc`) and optionally [Inno Setup 6](https://jrsoftware.org/isinfo.php) to compile the installer.

```powershell
# Run unit tests & lint checks
cargo test
cargo clippy --all-targets -- -D warnings

# Build standalone portable release EXE
cargo build --release

# Full local release pipeline (tests + clippy + release EXE + Inno Setup + SHA256SUMS)
powershell -ExecutionPolicy Bypass -File .\scripts\release.ps1
```

---

<p align="center">
  Made with care by <b>RareCeh.Dev</b> · Licensed under <a href="LICENSE">MIT</a>
</p>
