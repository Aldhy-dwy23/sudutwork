use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetBestInterface, GetIfEntry2, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::{IfOperStatusUp, NET_LUID_LH};

use crate::config::AdapterSelection;

const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;
const IF_TYPE_TUNNEL: u32 = 131;

/// RAII wrapper around `MIB_IF_TABLE2` allocated by `GetIfTable2`.
struct IfTableGuard {
    ptr: *mut MIB_IF_TABLE2,
}

impl IfTableGuard {
    fn fetch() -> Option<Self> {
        let mut ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        // SAFETY: `GetIfTable2` writes an allocated table pointer on NO_ERROR; freed in `Drop`.
        let status = unsafe { GetIfTable2(&mut ptr) };
        if status.is_ok() && !ptr.is_null() {
            Some(Self { ptr })
        } else {
            None
        }
    }

    fn rows(&self) -> &[MIB_IF_ROW2] {
        // SAFETY: `ptr` is valid for `self`'s lifetime and `Table` holds `NumEntries` elements.
        unsafe {
            let count = (*self.ptr).NumEntries as usize;
            let first = (*self.ptr).Table.as_ptr();
            std::slice::from_raw_parts(first, count)
        }
    }
}

impl Drop for IfTableGuard {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: Pointer came from `GetIfTable2` and has not been freed yet.
            unsafe {
                FreeMibTable(self.ptr as *const _);
            }
            self.ptr = std::ptr::null_mut();
        }
    }
}

#[derive(Clone)]
pub(super) struct RawInterface {
    pub index: u32,
    pub luid: NET_LUID_LH,
    pub alias: String,
    pub description: String,
    pub is_up: bool,
    pub is_hardware: bool,
    pub link_speed_mbps: u64,
    pub in_octets: u64,
    pub out_octets: u64,
}

#[derive(Clone)]
pub(super) struct CachedTarget {
    pub selection: AdapterSelection,
    pub luids: Vec<NET_LUID_LH>,
    pub active_name: String,
    pub track_key: String,
}

fn wide_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

pub(super) fn query_interfaces() -> Vec<RawInterface> {
    let Some(table) = IfTableGuard::fetch() else {
        return Vec::new();
    };

    let mut list = Vec::new();
    for row in table.rows() {
        let bitfield = row.InterfaceAndOperStatusFlags._bitfield;
        let is_hardware = (bitfield & 0x01) != 0;
        let is_filter = (bitfield & 0x02) != 0;
        let connector_present = (bitfield & 0x04) != 0;

        if is_filter || row.Type == IF_TYPE_SOFTWARE_LOOPBACK || row.Type == IF_TYPE_TUNNEL {
            continue;
        }
        if !is_hardware && !connector_present && row.OperStatus != IfOperStatusUp {
            continue;
        }

        let alias = wide_buf_to_string(&row.Alias);
        let description = wide_buf_to_string(&row.Description);
        if alias.is_empty() && description.is_empty() {
            continue;
        }
        if !is_hardware && row.ReceiveLinkSpeed == 0 && row.TransmitLinkSpeed == 0 {
            continue;
        }

        let link_speed_mbps = row.ReceiveLinkSpeed.max(row.TransmitLinkSpeed) / 1_000_000;
        list.push(RawInterface {
            index: row.InterfaceIndex,
            luid: row.InterfaceLuid,
            alias: if alias.is_empty() {
                description.clone()
            } else {
                alias
            },
            description,
            is_up: row.OperStatus == IfOperStatusUp,
            is_hardware,
            link_speed_mbps,
            in_octets: row.InOctets,
            out_octets: row.OutOctets,
        });
    }
    list
}

/// Zero-allocation stack query for one or more cached interface LUIDs via `GetIfEntry2`.
pub(super) fn query_fast_octets(luids: &[NET_LUID_LH]) -> Option<(bool, u64, u64)> {
    if luids.is_empty() {
        return None;
    }
    let mut rx = 0u64;
    let mut tx = 0u64;
    let mut any_up = false;

    for &luid in luids {
        let mut row = MIB_IF_ROW2 {
            InterfaceLuid: luid,
            ..Default::default()
        };
        // SAFETY: Stack-allocated `MIB_IF_ROW2` queried by valid `InterfaceLuid` — zero heap alloc.
        let status = unsafe { GetIfEntry2(&mut row) };
        if status.is_err() {
            return None;
        }
        if row.OperStatus == IfOperStatusUp {
            any_up = true;
            rx = rx.saturating_add(row.InOctets);
            tx = tx.saturating_add(row.OutOctets);
        }
    }
    Some((any_up, rx, tx))
}

fn best_route_interface_index() -> Option<u32> {
    let mut best_idx: u32 = 0;
    // SAFETY: Pure Win32 query writing into stack `u32`.
    let res = unsafe { GetBestInterface(0x0808_0808, &mut best_idx) };
    if res == 0 && best_idx != 0 {
        Some(best_idx)
    } else {
        None
    }
}

pub(super) fn resolve_target(
    interfaces: &[RawInterface],
    sel: &AdapterSelection,
) -> (CachedTarget, bool, u64, u64) {
    match sel {
        AdapterSelection::All => {
            let mut luids = Vec::new();
            let mut rx = 0u64;
            let mut tx = 0u64;
            for iface in interfaces {
                if iface.is_hardware && iface.is_up {
                    luids.push(iface.luid);
                    rx = rx.saturating_add(iface.in_octets);
                    tx = tx.saturating_add(iface.out_octets);
                }
            }
            let online = !luids.is_empty();
            (
                CachedTarget {
                    selection: sel.clone(),
                    luids,
                    active_name: "Semua Adapter".to_string(),
                    track_key: "__ALL__".to_string(),
                },
                online,
                rx,
                tx,
            )
        }
        AdapterSelection::Named(name) => {
            if let Some(iface) = interfaces.iter().find(|i| i.alias == *name) {
                (
                    CachedTarget {
                        selection: sel.clone(),
                        luids: vec![iface.luid],
                        active_name: iface.alias.clone(),
                        track_key: format!("idx:{}", iface.index),
                    },
                    iface.is_up,
                    iface.in_octets,
                    iface.out_octets,
                )
            } else {
                (
                    CachedTarget {
                        selection: sel.clone(),
                        luids: Vec::new(),
                        active_name: name.clone(),
                        track_key: format!("missing:{name}"),
                    },
                    false,
                    0,
                    0,
                )
            }
        }
        AdapterSelection::Auto => {
            let best_idx = best_route_interface_index();
            let chosen = best_idx
                .and_then(|idx| interfaces.iter().find(|i| i.index == idx && i.is_up))
                .or_else(|| interfaces.iter().find(|i| i.is_hardware && i.is_up))
                .or_else(|| interfaces.iter().find(|i| i.is_up));

            if let Some(iface) = chosen {
                (
                    CachedTarget {
                        selection: sel.clone(),
                        luids: vec![iface.luid],
                        active_name: iface.alias.clone(),
                        track_key: format!("idx:{}", iface.index),
                    },
                    true,
                    iface.in_octets,
                    iface.out_octets,
                )
            } else {
                (
                    CachedTarget {
                        selection: sel.clone(),
                        luids: Vec::new(),
                        active_name: "Offline".to_string(),
                        track_key: "__OFFLINE__".to_string(),
                    },
                    false,
                    0,
                    0,
                )
            }
        }
    }
}
