//! UUID generation/formatting/parsing (upstream `intern/uuid.cc`).
//! Randomness: time-seeded xorshift64* standing in for `std::mt19937_64`
//! (same version-4/variant bit fixups; exact stream differs).
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/uuid.cc";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written";
pub const UUID_STRING_SIZE: usize = 37;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
pub struct BUuid {
    pub time_low: u32, pub time_mid: u16, pub time_hi_and_version: u16,
    pub clock_seq_hi_and_reserved: u8, pub clock_seq_low: u8, pub node: [u8; 6],
}
pub type Uuid = BUuid;
static STATE: AtomicU64 = AtomicU64::new(0);
fn next_u64() -> u64 {
    let mut s = STATE.load(Ordering::Relaxed);
    if s == 0 {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        s = (now.subsec_nanos() as u64) ^ now.as_secs() ^ 0x9e37_79b9_7f4a_7c15;
        if s == 0 { s = 0x2545_f491_4f6c_dd1d; }
        let _ = STATE.compare_exchange(0, s, Ordering::Relaxed, Ordering::Relaxed);
        s = STATE.load(Ordering::Relaxed);
    }
    loop {
        let mut x = s;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        if STATE.compare_exchange_weak(s, x, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
            return x.wrapping_mul(0x2545_f491_4f6c_dd1d);
        }
        s = STATE.load(Ordering::Relaxed);
    }
}
pub fn bli_uuid_generate_random() -> BUuid {
    let (a, b) = (next_u64(), next_u64());
    let mut bytes = [0u8; 16];
    bytes[0..8].copy_from_slice(&a.to_le_bytes());
    bytes[8..16].copy_from_slice(&b.to_le_bytes());
    let mut u = BUuid {
        time_low: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
        time_mid: u16::from_le_bytes(bytes[4..6].try_into().unwrap()),
        time_hi_and_version: u16::from_le_bytes(bytes[6..8].try_into().unwrap()),
        clock_seq_hi_and_reserved: bytes[8], clock_seq_low: bytes[9],
        node: bytes[10..16].try_into().unwrap(),
    };
    u.time_hi_and_version = (u.time_hi_and_version & !0xf000) | 0x4000;
    u.clock_seq_hi_and_reserved = (u.clock_seq_hi_and_reserved & !0x40) | 0x80;
    u
}
pub fn bli_uuid_nil() -> BUuid { BUuid::default() }
pub fn bli_uuid_is_nil(u: BUuid) -> bool { u == BUuid::default() }
pub fn bli_uuid_equal(a: BUuid, b: BUuid) -> bool { a == b }
pub fn bli_uuid_format(u: BUuid) -> String {
    format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        u.time_low, u.time_mid, u.time_hi_and_version, u.clock_seq_hi_and_reserved,
        u.clock_seq_low, u.node[0], u.node[1], u.node[2], u.node[3], u.node[4], u.node[5])
}
pub fn bli_uuid_parse_string(s: &str) -> Option<BUuid> {
    let b = s.as_bytes();
    if b.len() < 36 || [8, 13, 18, 23].iter().any(|&i| b[i] != b'-') { return None; }
    let h = |a: usize, n: usize| u32::from_str_radix(s.get(a..a + n)?, 16).ok();
    Some(BUuid { time_low: h(0, 8)?, time_mid: h(9, 4)? as u16,
        time_hi_and_version: h(14, 4)? as u16, clock_seq_hi_and_reserved: h(19, 2)? as u8,
        clock_seq_low: h(21, 2)? as u8,
        node: [h(24,2)? as u8, h(26,2)? as u8, h(28,2)? as u8, h(30,2)? as u8, h(32,2)? as u8, h(34,2)? as u8] })
}
impl BUuid {
    pub fn from_fields(f: [u32; 11]) -> Self {
        Self { time_low: f[0], time_mid: f[1] as u16, time_hi_and_version: f[2] as u16,
            clock_seq_hi_and_reserved: f[3] as u8, clock_seq_low: f[4] as u8,
            node: [f[5] as u8, f[6] as u8, f[7] as u8, f[8] as u8, f[9] as u8, f[10] as u8] }
    }
    pub fn str(self) -> String { bli_uuid_format(self) }
    pub fn hash(self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for v in [self.time_low as u64, self.time_mid as u64, self.time_hi_and_version as u64,
                  self.clock_seq_hi_and_reserved as u64, self.clock_seq_low as u64] {
            h ^= v; h = h.wrapping_mul(0x100_0000_01b3);
        }
        for n in self.node { h ^= n as u64; h = h.wrapping_mul(0x100_0000_01b3); }
        h
    }
}
impl std::fmt::Display for BUuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&bli_uuid_format(*self)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn gen_and_parse() {
        let u = bli_uuid_generate_random();
        assert_eq!(u.time_hi_and_version & 0xf000, 0x4000);
        assert_eq!(u.clock_seq_hi_and_reserved & 0xc0, 0x80);
        assert_eq!(bli_uuid_parse_string(&bli_uuid_format(u)), Some(u));
        assert!(bli_uuid_is_nil(bli_uuid_nil()));
        assert_ne!(bli_uuid_generate_random(), bli_uuid_generate_random());
    }
}
