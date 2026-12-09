use std::net::Ipv4Addr;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::net::WM_APP_NET_UPDATE;

pub const PING_IDLE: i32 = -2;
pub const PING_TIMEOUT: i32 = -1;

/// Parse dotted IPv4 address into Windows `IPAddr` (network byte order `u32`).
pub fn parse_ipv4_nbo(host: &str) -> Option<u32> {
    let addr = Ipv4Addr::from_str(host.trim()).ok()?;
    Some(u32::from_ne_bytes(addr.octets()))
}

/// Sends a single lightweight native Win32 ICMP echo (`IcmpSendEcho`) with 1200ms timeout.
pub fn ping_once(host: &str) -> Option<u32> {
    let dest = parse_ipv4_nbo(host)?;
    // SAFETY: Standard Win32 ICMP API calls with properly sized reply buffer.
    unsafe {
        let handle: HANDLE = IcmpCreateFile().ok()?;
        if handle.0.is_null() {
            return None;
        }
        let payload = b"sudutwork";
        #[repr(C, align(8))]
        struct AlignedReply([u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + 64]);
        let mut reply_buf = AlignedReply([0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + 64]);
        let count = IcmpSendEcho(
            handle,
            dest,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            None,
            reply_buf.0.as_mut_ptr() as *mut _,
            reply_buf.0.len() as u32,
            1200,
        );
        let _ = IcmpCloseHandle(handle);

        if count > 0 {
            let reply = &*(reply_buf.0.as_ptr() as *const ICMP_ECHO_REPLY);
            if reply.Status == 0 {
                return Some(reply.RoundTripTime);
            }
        }
        None
    }
}

/// On-demand background ping worker that ONLY runs while the Acrylic Flyout is open.
pub struct PingProbe {
    rtt_ms: Arc<AtomicI32>,
    stop: Arc<AtomicBool>,
}

impl PingProbe {
    pub fn start(host: String, flyout_hwnd: HWND) -> Self {
        let rtt_ms = Arc::new(AtomicI32::new(PING_IDLE));
        let stop = Arc::new(AtomicBool::new(false));
        let rtt_bg = Arc::clone(&rtt_ms);
        let stop_bg = Arc::clone(&stop);
        let hwnd_raw = flyout_hwnd.0 as isize;

        let _ = thread::Builder::new()
            .name("sudutwork-ping".to_string())
            .spawn(move || {
                while !stop_bg.load(Ordering::Relaxed) {
                    let result = ping_once(&host).map(|ms| ms as i32).unwrap_or(PING_TIMEOUT);
                    rtt_bg.store(result, Ordering::Relaxed);
                    if hwnd_raw != 0 {
                        // SAFETY: Posting refresh notification to our flyout HWND.
                        unsafe {
                            let _ = PostMessageW(
                                HWND(hwnd_raw as *mut _),
                                WM_APP_NET_UPDATE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                    let end = Instant::now() + Duration::from_millis(2000);
                    while !stop_bg.load(Ordering::Relaxed) && Instant::now() < end {
                        let rem = end.saturating_duration_since(Instant::now());
                        thread::sleep(rem.min(Duration::from_millis(80)));
                    }
                }
            });

        Self { rtt_ms, stop }
    }

    pub fn current_ms(&self) -> i32 {
        self.rtt_ms.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for PingProbe {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ipv4_valid_and_invalid() {
        assert_eq!(
            parse_ipv4_nbo("1.1.1.1"),
            Some(u32::from_ne_bytes([1, 1, 1, 1]))
        );
        assert_eq!(
            parse_ipv4_nbo("8.8.4.4"),
            Some(u32::from_ne_bytes([8, 8, 4, 4]))
        );
        assert!(parse_ipv4_nbo("not-an-ip").is_none());
    }
}
