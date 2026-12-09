# SudutWork

<p align="center">
  <img src="docs/images/logo.png" alt="SudutWork logo" width="140">
</p>

<h3 align="center">Realtime Windows 10 &amp; 11 taskbar speed monitor in Pure Rust. Ultra-light, zero bloat.</h3>

<p align="center">
  Built from scratch with native Win32, GDI, Direct2D &amp; Windows ETW by <b>RareCeh.Dev</b>.<br>
  No background services, no kernel drivers, no Electron, no runtime installers. Available in <b>English</b> &amp; <b>Indonesian</b>.
</p>

<p align="center">
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/badge/Download%20for-Windows%20(64--bit)-0ea5e9?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0yIDMuNWw4LjUtMS4ydjguMkgyek0xMS41IDIuMkwyMiAuOHY5LjdIMTEuNXpNMiAxMS41aDguNXY4LjJMMiAxOC41ek0xMS41IDExLjVIMjJ2OS43bC0xMC41LTEuNHoiLz48L3N2Zz4%3D" alt="Download for Windows (64-bit)" height="34"></a>
  &nbsp;
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/badge/Portable%20Single%20EXE-0.77%20MB-10b981?style=flat-square" alt="Portable Single EXE" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases/latest"><img src="https://img.shields.io/github/v/release/Aldhy-dwy23/sudutwork?logo=github" alt="Latest release"></a>
  <a href="https://github.com/Aldhy-dwy23/sudutwork/releases"><img src="https://img.shields.io/github/downloads/Aldhy-dwy23/sudutwork/total?logo=github" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/tests-19%20passed-22c55e?logo=rust" alt="19 tests passing">
  <img src="https://img.shields.io/badge/clippy-0%20warnings-22c55e?logo=rust" alt="Clippy clean">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20(x64)-0078D6?logo=windows" alt="Windows 10 and 11 x64">
  <img src="https://img.shields.io/badge/Rust-Pure%20Native-orange?logo=rust" alt="Pure Rust">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#why-sudutwork">Why SudutWork</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#architecture--security">Architecture &amp; Security</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<table align="center">
  <tr>
    <td align="center" width="210"><h1>~1.7 MB</h1><b>Working Set RAM</b><br><sub>single lightweight process, zero idle CPU</sub></td>
    <td align="center" width="210"><h1>0.77 MB</h1><b>Standalone Binary</b><br><sub>0 third-party DLLs, no VC++ / .NET needed</sub></td>
    <td align="center" width="210"><h1>ETW Live</h1><b>Per-App Speeds</b><br><sub>kernel network tracing + TCP/UDP fallback</sub></td>
    <td align="center" width="210"><h1>EN / ID</h1><b>Bilingual UI</b><br><sub>switch anytime in Settings or system tray</sub></td>
  </tr>
</table>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
    <img src="docs/images/hero-light.png" alt="SudutWork floating Fluent control panel showing the Monitor tab (live speed, 60s activity graph, ping) and History tab (7-day bandwidth history and live per-app ETW speeds)" width="900">
  </picture>
</p>

---

## Why SudutWork?

Windows 11 removed third-party taskbar DeskBands, forcing most traffic monitors either into heavy web-based overlays or oversized floating boxes. **SudutWork** pairs a zero-allocation `UpdateLayeredWindow` ClearType/GDI taskbar widget with an on-demand Direct2D Fluent control panel — delivering classic **~1.7–4.5 MB** RAM efficiency alongside modern theming, live per-app bandwidth inspection, instant click responsiveness, and full Windows 11 & Windows 10 layout controls.

| Feature | **SudutWork** | Classic DeskBand Monitors | Windows Task Manager |
| :--- | :---: | :---: | :---: |
| **Native Windows 11 & Windows 10 Taskbar** | **Yes** (left, right, or free dock) | Legacy DeskBand / workaround | Separate full window |
| **Memory Footprint (Working Set)** | **~1.7 – 4.5 MB** | ~4 MB | ~35+ MB |
| **External Runtime / Third-Party DLLs** | **0** (100% static Rust binary) | Varies | OS built-in |
| **Background Services / Kernel Drivers** | **0** (single `sudutwork.exe`) | Often installs service | OS built-in |
| **Per-App Live Download / Upload Speed** | **Yes** (on-demand ETW) | Partial / separate tool | Yes (heavy full window) |
| **Themes, Custom Colors & Opacity** | **Auto / Dark / Light + 5 presets + Hue + 20–100%** | Basic colors | Static |
| **7-Day History + Desktop CSV Export** | **Yes** (`usage_daily.tsv`) | Yes | Last 60s only |
| **Bilingual UI (English / Indonesian)** | **Yes** (auto-detected + 1-click toggle) | Varies | OS language |
| **Open Source** | **Yes (MIT)** | Proprietary / Paid | No |

---

## Download

Pick the release asset that matches your workflow from the [Releases page](https://github.com/Aldhy-dwy23/sudutwork/releases/latest):

| File | Size | Choose it when |
| :--- | :---: | :--- |
| **[`SudutWork_Setup_0.3.9.exe`](https://github.com/Aldhy-dwy23/sudutwork/releases/download/v0.3.9/SudutWork_Setup_0.3.9.exe)** | `2.34 MB` | **Recommended for most users.** Clean installer (`Program Files`), Desktop & Start Menu shortcuts, and an optional UAC-free logon task so live per-app ETW bandwidth monitoring works immediately. |
| **[`SudutWork_Portable_0.3.9.exe`](https://github.com/Aldhy-dwy23/sudutwork/releases/download/v0.3.9/SudutWork_Portable_0.3.9.exe)** | `0.77 MB` | **Zero-install portable binary.** Run directly from any folder or USB drive with zero external DLLs. Settings and history are saved under `%APPDATA%\SudutWork`. |
| **[`SHA256SUMS.txt`](https://github.com/Aldhy-dwy23/sudutwork/releases/download/v0.3.9/SHA256SUMS.txt)** | `204 B` | Official cryptographic SHA-256 hashes for verifying downloaded binaries. |

<details>
<summary><b>Verify SHA-256 Checksums (v0.3.9)</b></summary>

```text
07d0684eb60c1d6041ab7fd011b9cbfec2289fa05c16134bdc71bf09af435421  SudutWork_Setup_0.3.9.exe
e205fcfadbbe7eb8d8fc93917c026612638749d1f0c325b5e3206c3c63523864  SudutWork_Portable_0.3.9.exe
```

```powershell
Get-FileHash .\SudutWork_Setup_0.3.9.exe -Algorithm SHA256
Get-FileHash .\SudutWork_Portable_0.3.9.exe -Algorithm SHA256
```

</details>

> [!NOTE]
> **Windows SmartScreen:** Because indie releases are not yet signed with a paid Authenticode certificate, Windows Defender SmartScreen may display *"Windows protected your PC"* on first launch. Verify your file against [`SHA256SUMS.txt`](https://github.com/Aldhy-dwy23/sudutwork/releases/download/v0.3.9/SHA256SUMS.txt) (see [SECURITY.md](SECURITY.md)), then click **More info** → **Run anyway**.

### System Requirements

- **OS:** Windows 10 (build 15063+) or Windows 11, **64-bit (`x64`)** (also compatible with Windows 11 ARM64 via x64 emulation)
- **Dependencies:** **None** (`+crt-static`, imports built-in Windows OS DLLs only)
- **Privileges:** Standard user works out of the box for taskbar speed, charts, history, and active TCP/UDP app counts. **Live per-app Download/Upload speeds (ETW)** require elevation — handled automatically without daily UAC prompts when using the installer's logon task option.

---

## Screenshots

### Taskbar Widget Modes (Dark & Light Taskbar)

<p align="center">
  <img src="docs/images/shot-taskbar-modes.png" alt="SudutWork taskbar widget rendered on Windows 11 Dark and Light taskbars in Full, Speed, and Graph modes" width="900"><br>
  <sub>Hardware-composited transparent taskbar overlay with ClearType subpixel contrast tuning, customizable indicators, 5 color presets, instant click hitbox, and adjustable opacity (20%–100%).</sub>
</p>

### Fluent Control Panel

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/shot-monitor.png" alt="Monitor tab showing download and upload speed cards, 60-second chart, adapter selector, and live ICMP ping"><br>
      <sub><b>Monitor Tab</b> — Realtime Download/Upload cards (<code>MB/s</code>, <code>Auto B/s</code>, <code>Mbps</code>), peak tracking, 60-second dual-series sparkline, active adapter switcher, and live ICMP ping.</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/shot-riwayat.png" alt="History tab showing daily/monthly totals, 7-day bar chart, and live ETW per-application bandwidth usage"><br>
      <sub><b>History Tab</b> — Daily &amp; monthly totals, 7-day stacked bar breakdown, 1-click Desktop CSV export (supports OneDrive Desktop), and live color-coded per-app ETW speeds.</sub>
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" valign="top">
      <img src="docs/images/shot-setting-tampilan.png" alt="Settings Display subtab for taskbar widget toggle, display mode, indicator style, row order, and opacity slider"><br>
      <sub><b>Settings → Display</b> — Toggle taskbar widget, switch 4 layout modes (<code>Full</code>, <code>Speed</code>, <code>Graph</code>, <code>Down</code>), pick 5 indicator styles, swap rows, and dial opacity (20%–100%).</sub>
    </td>
    <td width="33.3%" valign="top">
      <img src="docs/images/shot-setting-warna.png" alt="Settings Colors subtab showing Auto/Dark/Light theme selector, 5 color presets, and manual Hue sliders"><br>
      <sub><b>Settings → Colors</b> — Auto/Dark/Light theme, 5 curated presets (Cyan, Ember, Emerald, Indigo, Mono), live Hue sliders, and native Win32 color picker.</sub>
    </td>
    <td width="33.3%" valign="top">
      <img src="docs/images/shot-setting-sistem.png" alt="Settings System subtab for taskbar docking, X offset, monitor selection, polling interval, unit mode, language selector, and autostart"><br>
      <sub><b>Settings → System</b> — Left/Right/Float dock, pixel X offset, multi-monitor picker, 500/1000 ms polling, speed units, <b>English / Indonesian language switcher</b>, and autostart.</sub>
    </td>
  </tr>
</table>

---

## What It Does

- **Taskbar Speed Widget (`LayeredBarRenderer`)**
  - **4 Display Modes**: `Full` (speeds + realtime sparkline graph), `Speed` (speed readout only), `Graph` (graph only), or `Down` (download speed only).
  - **5 Indicator Styles**: `▲ ▼`, bold `U: D:`, bold `▲U: ▼D:`, `↑ ↓`, or minimalist dots `● ●`.
  - **Flexible Placement**: Dock left (`Left`), dock right near the system tray (`Right` — default on Windows 10), nudge horizontally (`Offset X`), swap row order, pick target monitor, or drag freely (`Float`).
  - **Discreet Focus Controls**: Adjust taskbar widget opacity (`20%`–`100%`) and auto-hide automatically when fullscreen games or videos cover the monitor.
- **Persistent Usage, Bilingual UI & Per-App Visibility**
  - **Bilingual (`EN / ID`)**: Auto-detects Windows UI language on first launch (`0x0421` → Indonesian, otherwise English) and lets you switch instantly in **Settings → System** or the tray menu.
  - Stores compact daily totals in `%APPDATA%\SudutWork\usage_daily.tsv` and settings in `%APPDATA%\SudutWork\config.toml`.
  - Exports full history to `SudutWork_Usage.csv` on the user's real Desktop (`User Shell Folders`, compatible with OneDrive Desktop backup).
  - Tracks live per-process Download/Upload rates on demand via `Microsoft-Windows-Kernel-Network` ETW only while the **History** tab is open (zero idle overhead when closed).

---

## Architecture & Security

SudutWork is modular, strictly audited, and self-contained across focused Rust modules:

```text
src/
├── main.rs            # System32 DLL hardening, Per-Monitor V2 DPI, single-instance wake-up
├── i18n.rs            # Zero-allocation English & Indonesian localization tables + OS auto-detect
├── net/               # GetIfTable2 counter delta engine + adapter enumeration
├── app_traffic.rs     # On-demand Microsoft-Windows-Kernel-Network ETW per-PID tracer
├── connections.rs     # Bounded TCP/UDP socket table + Toolhelp32 process name resolver
├── metrics.rs         # 60-sample ring buffer & exponential graph auto-scaling
├── ping.rs            # On-demand IcmpSendEcho latency probe (8-byte aligned reply buffer)
├── storage.rs         # Symlink/reparse-safe usage store & Desktop CSV exporter
├── config.rs          # TOML config persistence, sanitization & Windows 10/11 defaults
├── autostart.rs       # HKCU Run & elevated Scheduled Task startup management
├── taskbar.rs         # Multi-monitor Shell_TrayWnd discovery & fullscreen detection
├── theme.rs           # Auto/Dark/Light palette & HSV color space math
├── render/            # GDI ClearType DIB taskbar rasterizer + Direct2D Fluent flyout
└── ui/                # Win32 message loops, tray icon, hit-testing & action handlers
```

- **Zero listening network ports**, **zero hidden background services**, **zero telemetry**.
- **DLL Search-Order Hardening**: Calls `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` before loading subsystem DLLs.
- **NTFS Reparse/Symlink Protection**: File reads/writes inspect `FILE_ATTRIBUTE_REPARSE_POINT` and open with `FILE_FLAG_OPEN_REPARSE_POINT`.
- **Static Linking**: `.cargo/config.toml` links CRT & `libunwind` statically (`-C target-feature=+crt-static`) — **0 external DLL dependencies**.

See [SECURITY.md](SECURITY.md) for the complete security architecture and verification steps.

---

## Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (Edition 2024, `x86_64-pc-windows-gnullvm` or `x86_64-pc-windows-msvc`) and optionally [Inno Setup 6](https://jrsoftware.org/isinfo.php) to build the installer.

```powershell
# Run all 19 unit tests & strict clippy lints
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings

# Build standalone 0.77 MB portable binary
cargo build --release

# Full local release pipeline (tests + clippy + release EXE + Inno Setup + SHA256SUMS.txt)
powershell -ExecutionPolicy Bypass -File .\scripts\release.ps1
```

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

---

<p align="center">
  Made with care by <b>RareCeh.Dev</b> · Licensed under <a href="LICENSE">MIT</a>
</p>
