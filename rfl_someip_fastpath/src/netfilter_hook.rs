// SPDX-License-Identifier: GPL-2.0
//! Netfilter hook — drops malformed SOME/IP UDP packets before user space.
use kernel::prelude::*;
use crate::someip_parser::SomeIpHeader;

// SOME/IP default port
pub const SOMEIP_PORT: u16 = 30490;

pub fn register() -> Result {
    // In a real RFL driver: kernel::net::netfilter::NfHook::register(...)
    pr_info!("someip_fastpath: hook on UDP port {}\n", SOMEIP_PORT);
    Ok(())
}

pub fn unregister() {
    pr_info!("someip_fastpath: hook unregistered\n");
}

/// Decision function — called per-packet
/// Returns true to ACCEPT, false to DROP
pub fn verdict(udp_payload: &[u8]) -> bool {
    match SomeIpHeader::parse(udp_payload) {
        None => {
            pr_debug!("someip_fastpath: DROP — invalid header\n");
            false
        }
        Some(hdr) if !hdr.is_valid_length(udp_payload.len()) => {
            pr_debug!("someip_fastpath: DROP — length mismatch\n");
            false
        }
        _ => true,
    }
}
