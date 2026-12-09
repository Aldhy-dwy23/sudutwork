#![windows_subsystem = "windows"]

mod app_traffic;
mod autostart;
mod config;
mod connections;
mod error;
mod format;
mod i18n;
mod metrics;
mod net;
mod ping;
mod render;
mod storage;
mod taskbar;
mod theme;
mod ui;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, LPARAM, WPARAM,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, RegisterWindowMessageW};
use windows::core::{PCWSTR, w};

pub const SHOW_WINDOW_MSG_NAME: PCWSTR = w!("SudutWorkShowWindowMsg");

/// Guards single-instance execution via a named Win32 Mutex.
struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    fn acquire() -> Option<Self> {
        // SAFETY: Creating a named mutex for single-instance protection.
        unsafe {
            let handle =
                CreateMutexW(None, false, w!("Local\\SudutWorkNetworkMonitorMutex")).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return None;
            }
            Some(Self { handle })
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.0.is_null() {
            // SAFETY: Closing our owned mutex handle on exit.
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}

struct ComGuard;

impl ComGuard {
    fn init() -> Self {
        // SAFETY: Initializing STA COM on the main UI thread.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        Self
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        // SAFETY: Matching CoUninitialize on main thread exit.
        unsafe {
            CoUninitialize();
        }
    }
}

fn notify_existing_instance() {
    // SAFETY: Standard Win32 window lookup + custom message wake-up (allowed via ChangeWindowMessageFilterEx).
    unsafe {
        let msg = RegisterWindowMessageW(SHOW_WINDOW_MSG_NAME);
        if msg != 0
            && let Ok(hwnd) = FindWindowW(w!("SudutWorkBarClass"), PCWSTR::null())
            && !hwnd.0.is_null()
        {
            let _ = PostMessageW(hwnd, msg, WPARAM(0), LPARAM(0));
        }
    }
}

fn main() {
    // Hardening: restrict DLL loading strictly to System32 before loading any OS subsystem DLLs
    // (defeats DLL search-order hijacking / DLL planting when running elevated).
    // SAFETY: Standard Win32 process-wide DLL search policy initialization.
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }

    let background_launch = std::env::args().any(|a| a == "--background");

    let Some(_instance) = SingleInstanceGuard::acquire() else {
        if !background_launch {
            notify_existing_instance();
        }
        return;
    };

    // Enable crisp Per-Monitor V2 High-DPI scaling before creating any window.
    // SAFETY: Standard Win32 DPI awareness initialization at process startup.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let _com = ComGuard::init();

    if let Err(err) = ui::app::run(!background_launch) {
        eprintln!("SudutWork error: {err}");
    }
}
