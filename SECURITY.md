# Security Policy

**SudutWork** by **RareCeh.Dev** is designed as a single-process, offline-first system utility.

## Architectural Security Guarantees

- **Zero Background Services or Kernel Drivers**: SudutWork installs no Windows Services, no scheduled updaters, and no NDIS/WFP kernel drivers. It runs as a single `sudutwork.exe` process.
- **Zero Open Network Ports**: No HTTP/WebSocket server, no listening sockets, and no telemetry or analytics beacons. The only outbound packet ever sent is standard ICMP Echo (`1.1.1.1`) when the optional live ping probe is enabled by the user while the floating window is open.
- **Zero External Runtime Dependencies**: Compiled in Pure Rust with `+crt-static` (`libunwind` and CRT statically linked) — imports only core built-in Windows OS DLLs (`kernel32`, `user32`, `gdi32`, `advapi32`, `shell32`, `dwmapi`, `d2d1`, `dwrite`, `iphlpapi`, etc.).
- **DLL Search-Order Hardening**: Calls `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` on startup before subsystem initialization to block DLL planting attacks when running elevated.
- **Filesystem Symlink / Junction Protection**: `safe_write_file` and `safe_read_to_string` check `FILE_ATTRIBUTE_REPARSE_POINT` and open files with `FILE_FLAG_OPEN_REPARSE_POINT`, preventing NTFS symlink/junction overwrite exploits and bounded config reads.
- **Exact System Paths & Bounds Checking**: Launches `resmon.exe` and `schtasks.exe` strictly via `GetSystemDirectoryW` + `CreateProcessW` (no shell search or `cmd.exe`), clamps config values (`sanitize()`), and bounds-checks Win32 TCP/UDP/MIB FFI table slices.
- **UIPI-Safe Wake-Up**: Only the single non-privileged `SudutWorkShowWindowMsg` wake-up message is permitted through `ChangeWindowMessageFilterEx` so double-clicking the Desktop shortcut can raise the floating panel without exposing privileged controls.

## Verifying Your Download (SHA-256)

Every official release includes `SHA256SUMS.txt`. Before running any downloaded binary, compare its SHA-256 hash against the release's `SHA256SUMS.txt`:

```powershell
Get-FileHash .\SudutWork_Setup_0.3.7.exe -Algorithm SHA256
Get-FileHash .\SudutWork_Portable_0.3.7.exe -Algorithm SHA256
```

Or via Command Prompt:

```cmd
certutil -hashfile SudutWork_Setup_0.3.7.exe SHA256
```

## Windows SmartScreen Note

Current releases are not signed with a commercial Authenticode EV/OV certificate. Windows Defender SmartScreen may display *"Windows protected your PC"* on first run for new binaries. If the SHA-256 matches `SHA256SUMS.txt`, click **More info** -> **Run anyway**.

## Reporting a Vulnerability

Please report security issues privately through GitHub Security Advisories rather than opening a public issue. Include the SudutWork version, Windows build, and reproduction steps.
