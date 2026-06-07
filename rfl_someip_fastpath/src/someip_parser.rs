// SPDX-License-Identifier: GPL-2.0
//! Zero-allocation SOME/IP header parser.
//! SOME/IP header is 16 bytes: ServiceID(2) MethodID(2) Length(4)
//! ClientID(2) SessionID(2) Proto(1) Iface(1) MsgType(1) ReturnCode(1)

#[repr(C, packed)]
#[derive(Debug, Copy, Clone)]
pub struct SomeIpHeader {
    pub service_id:  u16,
    pub method_id:   u16,
    pub length:      u32,   // includes header from ClientID onward
    pub client_id:   u16,
    pub session_id:  u16,
    pub proto_ver:   u8,    // must be 0x01
    pub iface_ver:   u8,
    pub msg_type:    u8,    // 0x00=REQUEST, 0x02=NOTIFICATION, 0x80=RESPONSE
    pub return_code: u8,    // 0x00=OK
}

impl SomeIpHeader {
    pub const SIZE: usize = 16;
    pub const MAGIC_COOKIE_CLIENT: u16 = 0xFFFF;
    pub const MAGIC_COOKIE_SERVER: u16 = 0xFFFE;

    /// Parse from a byte slice. Returns None if slice is too short or proto_ver wrong.
    pub fn parse(buf: &[u8]) -> Option<&Self> {
        if buf.len() < Self::SIZE { return None; }
        // Safety: repr(C,packed), size checked above
        let hdr = unsafe { &*(buf.as_ptr() as *const SomeIpHeader) };
        if hdr.proto_ver != 0x01 { return None; }
        Some(hdr)
    }

    pub fn is_valid_length(&self, payload_len: usize) -> bool {
        // length field counts from ClientID field = 8 bytes into header
        (u32::from_be(self.length) as usize) + 8 <= payload_len + Self::SIZE
    }
}
