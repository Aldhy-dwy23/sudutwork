# Contributing to SudutWork

Thanks for your interest in improving **SudutWork** by **RareCeh.Dev**!

## Development Setup

- **Rust Toolchain**: Stable (Edition 2024) targeting `x86_64-pc-windows-gnullvm` or `x86_64-pc-windows-msvc`.
- **OS**: Windows 10 or Windows 11 (64-bit).
- **Optional Installer Tooling**: [Inno Setup 6](https://jrsoftware.org/isinfo.php) if modifying `installer/SudutWork.iss` or running `scripts/release.ps1`.

## Coding Guidelines

- Keep individual `.rs` modules focused and under 500 lines.
- Keep idle RAM overhead minimal — avoid background heap allocations in render/paint loops.
- Before opening a pull request, run:

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```

- When updating the application version, keep `Cargo.toml`, `assets/sudutwork.rc`, and `installer/SudutWork.iss` synchronized.
