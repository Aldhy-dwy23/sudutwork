use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey,
    RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
};
use windows::core::{PCWSTR, PWSTR, w};

use crate::error::Result;

fn has_scheduled_autostart_task() -> bool {
    // SAFETY: Instant read-only HKLM lookup checking if installer registered `SudutWorkAutoStart`.
    unsafe {
        let mut hkey = Default::default();
        let ok = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Schedule\\TaskCache\\Tree\\SudutWorkAutoStart"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok();
        if ok {
            let _ = RegCloseKey(hkey);
        }
        ok
    }
}

fn toggle_scheduled_task(enabled: bool) -> bool {
    let mut sys_buf = [0u16; 260];
    // SAFETY: Resolving exact `%SystemRoot%\System32\schtasks.exe` (no PATH search).
    let len = unsafe { GetSystemDirectoryW(Some(&mut sys_buf)) } as usize;
    if len == 0 || len >= sys_buf.len() {
        return false;
    }
    let sys_dir = String::from_utf16_lossy(&sys_buf[..len]);
    let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
    let exe_w: Vec<u16> = format!("{sys_dir}\\schtasks.exe\0")
        .encode_utf16()
        .collect();
    let mut cmd_w: Vec<u16> =
        format!("\"{sys_dir}\\schtasks.exe\" /Change /TN SudutWorkAutoStart {flag}\0")
            .encode_utf16()
            .collect();
    let si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    // SAFETY: Running exact System32 `schtasks.exe` hidden with short timeout.
    unsafe {
        if CreateProcessW(
            PCWSTR(exe_w.as_ptr()),
            PWSTR(cmd_w.as_mut_ptr()),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = WaitForSingleObject(pi.hProcess, 2500);
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
            return true;
        }
    }
    false
}

pub fn is_autostart_enabled() -> bool {
    if has_scheduled_autostart_task() {
        return true;
    }
    // SAFETY: Standard HKCU Run registry lookup with valid UTF-16 literals.
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let mut size: u32 = 0;
        let exists = RegGetValueW(
            hkey,
            None,
            w!("SudutWork"),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

pub fn set_autostart(enabled: bool) -> Result<()> {
    if has_scheduled_autostart_task() && toggle_scheduled_task(enabled) {
        return Ok(());
    }
    // SAFETY: Standard HKCU Run registry update for current user (no admin needed).
    unsafe {
        let mut hkey = Default::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_WRITE,
            &mut hkey,
        );
        status.ok()?;

        let op_res = if enabled {
            let exe = std::env::current_exe()?;
            let cmd = format!("\"{}\" --background", exe.display());
            let mut wide: Vec<u16> = cmd.encode_utf16().collect();
            wide.push(0);
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, w!("SudutWork"), 0, REG_SZ, Some(bytes)).ok()
        } else {
            let r = RegDeleteValueW(hkey, PCWSTR(w!("SudutWork").as_ptr()));
            if r.is_ok() || r == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                r.ok()
            }
        };

        let _ = RegCloseKey(hkey);
        op_res?;
        Ok(())
    }
}
