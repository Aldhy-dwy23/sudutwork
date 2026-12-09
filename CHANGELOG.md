# Changelog

All notable changes to **SudutWork** by **RareCeh.Dev** are documented in this file.

## [0.3.7] - 2026-12-09

Portable cross-PC compatibility release: removes all third-party toolchain DLL dependencies and adapts defaults for Windows 10 and OneDrive-backed Desktops.

### Added

- **Full Windows 10 (64-bit) Adaptation**: Automatically detects Windows 10 vs Windows 11 (`is_windows_11()`), placing the initial taskbar widget cleanly on the right near the system tray on Windows 10 and falling back gracefully from `Segoe UI Variable Small` to `Segoe UI` in DirectWrite.
- **OneDrive & Redirected Desktop Export**: Usage CSV export now resolves the real `Desktop` path via Windows `User Shell Folders` instead of assuming `%USERPROFILE%\Desktop`.
- **Installer OS Guard**: Sets `MinVersion=10.0.15063` (`64-bit`) in `SudutWork.iss` so unsupported legacy Windows editions receive a clean message.

### Changed

- **100% Static CRT & Unwind Linking**: Configured `[target.*.rustflags]` with `-C target-feature=+crt-static` in `.cargo/config.toml`, eliminating `libunwind.dll` so `sudutwork.exe` runs standalone on any Windows 10/11 PC with zero external DLLs.

---

## [0.3.6] - 2026-12-09

Custom transparent brand icon release.

### Added

- **Horizon HUD (3E-4 Bold Impact) Icon**: Multi-resolution `assets/sudutwork.ico` (`16`, `24`, `32`, `48`, `64` px 32-bit DIB+AND mask and `256` px PNG) with a transparent background — crisp in Task Manager, Taskbar, and Desktop.

---

## [0.3.5] - 2026-12-09

Elevated post-install launch and single-instance UX refinements.

### Fixed

- **Desktop Shortcut & Single-Instance Wake-Up**: Desktop and Start Menu shortcuts now target `sudutwork.exe` directly; launching a second copy wakes the running window via `SudutWorkShowWindowMsg` (`ChangeWindowMessageFilterEx`) even from a non-admin Desktop click.
- **Silent Logon Flag (`--background`)**: Scheduled autostart tasks launch silently into the taskbar while normal double-clicks open the floating control panel.
- **Direct Elevated Post-Install Launch**: Fixed Inno Setup `[Run]` with `runascurrentuser` so live per-app ETW bandwidth monitoring works immediately after finishing Setup.

---

## [0.3.4] - 2026-12-09

### Added

- **Taskbar Widget Master Toggle**: Show or hide the taskbar speed overlay directly from the Setting tab (`Widget di Taskbar`) without exiting the tray app.

---

## [0.3.3] - 2026-12-09

### Added

- **RareCeh.Dev Attribution & Release Pipeline**: Added `RareCeh.Dev` publisher branding across the Setting footer, Win32 version resources (`sudutwork.rc`), `Cargo.toml`, and `SudutWork.iss`.
- **Automated Release Tooling**: Added `scripts/release.ps1` (tests, clippy `-D warnings`, release build, Inno Setup installer, portable binary, and `SHA256SUMS.txt`) and `.github/workflows/release.yml`.

---

## [0.3.2] - 2026-12-09

Functional audit and security hardening release.

### Security

- Locked DLL search path to `System32` at startup via `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`.
- Added NTFS reparse/symlink protection and file-size ceilings (`safe_read_to_string`, `safe_write_file`).
- Replaced shell invocations with explicit `GetSystemDirectoryW` + `CreateProcessW` calls (`resmon.exe`, `schtasks.exe`).
- Added bounds checking for `GetExtendedTcpTable` / `GetExtendedUdpTable` FFI buffers, 8-byte alignment for `ICMP_ECHO_REPLY`, and `AppConfig::sanitize()`.

### Fixed

- Added proper `WM_DPICHANGED` window resizing and `WM_CAPTURECHANGED` drag-state cleanup on both windows.
- Enabled character-level ellipsis trimming in DirectWrite layouts to avoid label overflow.

---

## [0.3.1] - 2026-12-09

### Changed

- **Fluent Setting Redesign**: Replaced the legacy `Atur` grid with a clean Windows 11 Fluent 3-subpage **Setting** tab (`Tampilan` | `Warna` | `Sistem`) featuring grouped cards, segmented pills, and native toggle switches.

---

## [0.3.0] - 2026-12-09

### Added

- **Live Per-App Speed Monitor (ETW)**: On-demand kernel network tracer (`Microsoft-Windows-Kernel-Network`, TCP/UDP, IPv4/IPv6) showing live Download/Upload rates per executable in the **Riwayat** tab when elevated, with automatic TCP/UDP socket count fallback when unprivileged.
- **Commercial Installer Scripts**: Added Inno Setup 6 (`installer/SudutWork.iss`) and PowerShell install/uninstall scripts.

### Fixed

- Resolved `PID` process name resolution using `CreateToolhelp32Snapshot` when `OpenProcess` is denied on protected processes.

---

## [0.2.0] - 2026-12-09

### Added

- Persistent daily/monthly bandwidth history (`%APPDATA%\SudutWork\usage_daily.tsv`) with 7-day breakdown chart and 1-click Desktop CSV export.
- Multi-monitor taskbar selection, on-demand live ICMP ping probe, configurable 500ms / 1000ms polling, and Windows 11 ClearType/GDI crisp taskbar typography (`48 DIP` height, vertical symmetry).
- 5 indicator styles (`▲ ▼`, `U: D:`, `▲U: ▼D:`, `↑ ↓`, `● ●`), display modes (`Lengkap`, `Angka`, `Grafik`, `Unduh`), row order swap, Dark/Light/Auto themes, and 20%–100% taskbar opacity slider.

---

## [0.1.0] - 2026-12-09

Initial Pure Rust + Win32 implementation with realtime `GetIfTable2` network counter delta sampling, Direct2D floating panel, layered taskbar widget, 5 color presets + manual Hue spectrum, and ~1–4 MB idle working set tuning.
