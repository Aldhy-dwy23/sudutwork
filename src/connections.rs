use std::collections::HashMap;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP_STATE_ESTAB, MIB_TCPROW_OWNER_PID,
    MIB_TCPTABLE_OWNER_PID, MIB_UDPROW_OWNER_PID, MIB_UDPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
    UDP_TABLE_OWNER_PID,
};
use windows::Win32::Networking::WinSock::AF_INET;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CreateProcessW, OpenProcess, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, STARTUPINFOW,
};
use windows::core::{PCWSTR, PWSTR};

#[derive(Debug, Clone, PartialEq)]
pub struct AppConnSummary {
    pub process_name: String,
    pub tcp_count: u32,
    pub udp_count: u32,
    pub dl_bps: Option<f64>,
    pub ul_bps: Option<f64>,
}

impl AppConnSummary {
    pub const fn total(&self) -> u32 {
        self.tcp_count.saturating_add(self.udp_count)
    }

    pub fn badge_text(&self) -> String {
        match (self.tcp_count, self.udp_count) {
            (t, 0) => format!("{t} TCP"),
            (0, u) => format!("{u} UDP"),
            (t, u) => format!("{t} TCP · {u} UDP"),
        }
    }
}

/// Fast non-admin snapshot mapping every running PID -> executable basename (including system services).
pub fn snapshot_pid_names() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    map.insert(4, "System".to_string());
    // SAFETY: Standard Win32 Toolhelp32 process enumeration; works without Administrator privileges.
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return map;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                if len > 0 {
                    let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                    map.insert(entry.th32ProcessID, name);
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    map
}

/// On-demand snapshot of top applications with active IPv4 TCP (`ESTABLISHED`) and UDP sockets.
/// Uses standard `iphlpapi.dll` tables — zero kernel driver and zero Admin/UAC required.
pub fn query_top_active_apps(limit: usize) -> Vec<AppConnSummary> {
    let tcp_pids = query_established_tcp_pids();
    let udp_pids = query_active_udp_pids();
    if tcp_pids.is_empty() && udp_pids.is_empty() {
        return Vec::new();
    }

    let mut pid_cache = snapshot_pid_names();
    let mut by_name: HashMap<String, (u32, u32)> = HashMap::new();

    for pid in tcp_pids {
        let name = pid_cache
            .entry(pid)
            .or_insert_with(|| resolve_process_basename_fallback(pid))
            .clone();
        by_name.entry(name).or_insert((0, 0)).0 += 1;
    }
    for pid in udp_pids {
        let name = pid_cache
            .entry(pid)
            .or_insert_with(|| resolve_process_basename_fallback(pid))
            .clone();
        by_name.entry(name).or_insert((0, 0)).1 += 1;
    }

    rank_top_apps(by_name, limit)
}

/// Launches Microsoft's built-in Resource Monitor (`%SystemRoot%\System32\resmon.exe`)
/// using an explicit System32 path and `CreateProcessW` (prevents relative-path / PATH hijacking).
pub fn open_resource_monitor() {
    let mut sys_buf = [0u16; 260];
    // SAFETY: Standard Win32 query for `%SystemRoot%\System32` directory.
    let len = unsafe { GetSystemDirectoryW(Some(&mut sys_buf)) } as usize;
    if len == 0 || len >= sys_buf.len() {
        return;
    }
    let sys_dir = String::from_utf16_lossy(&sys_buf[..len]);
    let mut exe_w: Vec<u16> = format!("{sys_dir}\\resmon.exe\0").encode_utf16().collect();
    let si = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();

    // SAFETY: Launching exact System32 binary with explicit `lpApplicationName` and no shell parsing.
    unsafe {
        if CreateProcessW(
            PCWSTR(exe_w.as_mut_ptr()),
            PWSTR::null(),
            None,
            None,
            false,
            PROCESS_CREATION_FLAGS(0),
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
        .is_ok()
        {
            let _ = CloseHandle(pi.hThread);
            let _ = CloseHandle(pi.hProcess);
        }
    }
}

fn query_established_tcp_pids() -> Vec<u32> {
    let mut size: u32 = 0;
    // SAFETY: First call queries required buffer size for TCP table.
    let _ = unsafe {
        GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if size == 0 {
        return Vec::new();
    }

    let mut buf = vec![0u8; size as usize + 256];
    let mut buf_len = buf.len() as u32;
    // SAFETY: Buffer is large enough for `MIB_TCPTABLE_OWNER_PID` entries.
    let status = unsafe {
        GetExtendedTcpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut buf_len,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if status != 0 {
        return Vec::new();
    }

    // SAFETY: Validate `dwNumEntries` strictly against allocated `buf` byte length before slicing.
    unsafe {
        if buf.len() < std::mem::size_of::<u32>() {
            return Vec::new();
        }
        let table = &*(buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
        let max_rows = (buf.len() - std::mem::size_of::<u32>())
            / std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
        let count = (table.dwNumEntries as usize).min(max_rows);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), count);
        let mut pids = Vec::with_capacity(count);
        for row in rows {
            if row.dwState == MIB_TCP_STATE_ESTAB.0 as u32 && row.dwOwningPid != 0 {
                pids.push(row.dwOwningPid);
            }
        }
        pids
    }
}

fn query_active_udp_pids() -> Vec<u32> {
    let mut size: u32 = 0;
    // SAFETY: First call queries required buffer size for UDP owner-PID table.
    let _ = unsafe {
        GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };
    if size == 0 {
        return Vec::new();
    }

    let mut buf = vec![0u8; size as usize + 256];
    let mut buf_len = buf.len() as u32;
    // SAFETY: Buffer is large enough for `MIB_UDPTABLE_OWNER_PID` entries.
    let status = unsafe {
        GetExtendedUdpTable(
            Some(buf.as_mut_ptr() as *mut _),
            &mut buf_len,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };
    if status != 0 {
        return Vec::new();
    }

    // SAFETY: Validate `dwNumEntries` strictly against allocated `buf` byte length before slicing.
    unsafe {
        if buf.len() < std::mem::size_of::<u32>() {
            return Vec::new();
        }
        let table = &*(buf.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
        let max_rows = (buf.len() - std::mem::size_of::<u32>())
            / std::mem::size_of::<MIB_UDPROW_OWNER_PID>();
        let count = (table.dwNumEntries as usize).min(max_rows);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), count);
        let mut pids = Vec::with_capacity(count);
        for row in rows {
            if row.dwOwningPid != 0 && row.dwOwningPid != 4 {
                pids.push(row.dwOwningPid);
            }
        }
        pids
    }
}

fn resolve_process_basename_fallback(pid: u32) -> String {
    if pid == 4 {
        return "System".to_string();
    }
    // SAFETY: Fallback process name lookup if PID spawned after Toolhelp snapshot.
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return format!("PID {pid}");
        };
        let mut wide = [0u16; 260];
        let mut len = wide.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(wide.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);

        if !ok || len == 0 {
            return format!("PID {pid}");
        }
        let full = String::from_utf16_lossy(&wide[..len as usize]);
        full.rsplit(['\\', '/']).next().unwrap_or(&full).to_string()
    }
}

pub fn rank_top_apps(counts: HashMap<String, (u32, u32)>, limit: usize) -> Vec<AppConnSummary> {
    let mut list: Vec<AppConnSummary> = counts
        .into_iter()
        .map(|(process_name, (tcp_count, udp_count))| AppConnSummary {
            process_name,
            tcp_count,
            udp_count,
            dl_bps: None,
            ul_bps: None,
        })
        .collect();
    list.sort_by(|a, b| {
        b.total()
            .cmp(&a.total())
            .then_with(|| b.tcp_count.cmp(&a.tcp_count))
            .then_with(|| a.process_name.cmp(&b.process_name))
    });
    list.truncate(limit);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_and_truncates_top_apps() {
        let mut map = HashMap::new();
        map.insert("brave.exe".to_string(), (10, 4));
        map.insert("Code.exe".to_string(), (4, 1));
        map.insert("svchost.exe".to_string(), (2, 3));
        map.insert("spotify.exe".to_string(), (2, 0));

        let ranked = rank_top_apps(map, 3);
        assert_eq!(ranked.len(), 3);
        assert_eq!(ranked[0].process_name, "brave.exe");
        assert_eq!(ranked[0].badge_text(), "10 TCP · 4 UDP");
        assert_eq!(ranked[1].process_name, "Code.exe");
        assert_eq!(ranked[2].process_name, "svchost.exe");
    }
}
