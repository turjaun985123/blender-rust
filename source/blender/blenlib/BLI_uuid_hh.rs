//! UUID type (upstream `BLI_uuid.hh`, fields from DNA `bUUID`).
use std::fmt;
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_uuid.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";
pub const UUID_STRING_SIZE: usize = 37;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
pub struct BUuid {
    pub time_low: u32, pub time_mid: u16, pub time_hi_and_version: u16,
    pub clock_seq_hi_and_reserved: u8, pub clock_seq_low: u8, pub node: [u8; 6],
}
pub type Uuid = BUuid;
impl BUuid {
    pub fn nil() -> Self { Self::default() }
    pub fn is_nil(self) -> bool { self == Self::nil() }
    pub fn from_fields(f: [u32; 11]) -> Self {
        Self { time_low: f[0], time_mid: f[1] as u16, time_hi_and_version: f[2] as u16,
            clock_seq_hi_and_reserved: f[3] as u8, clock_seq_low: f[4] as u8,
            node: [f[5] as u8, f[6] as u8, f[7] as u8, f[8] as u8, f[9] as u8, f[10] as u8] }
    }
    pub fn parse(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() < 36 || b[8] != b'-' || b[13] != b'-' || b[18] != b'-' || b[23] != b'-' { return None; }
        let h = |a: usize, n: usize| u32::from_str_radix(s.get(a..a + n)?, 16).ok();
        Some(Self::from_fields([h(0,8)?, h(9,4)?, h(14,4)?, h(19,2)?, h(21,2)?,
            h(24,2)?, h(26,2)?, h(28,2)?, h(30,2)?, h(32,2)?, h(34,2)?]))
    }
    pub fn to_string36(self) -> String { format!("{self}") }
    pub fn hash64(self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for byte in self.to_bytes() { h ^= byte as u64; h = h.wrapping_mul(0x100_0000_01b3); }
        h
    }
    pub fn to_bytes(self) -> [u8; 16] {
        let mut o = [0u8; 16];
        o[0..4].copy_from_slice(&self.time_low.to_be_bytes());
        o[4..6].copy_from_slice(&self.time_mid.to_be_bytes());
        o[6..8].copy_from_slice(&self.time_hi_and_version.to_be_bytes());
        o[8] = self.clock_seq_hi_and_reserved; o[9] = self.clock_seq_low;
        o[10..16].copy_from_slice(&self.node); o
    }
    pub fn from_bytes(o: [u8; 16]) -> Self {
        Self { time_low: u32::from_be_bytes(o[0..4].try_into().unwrap()),
            time_mid: u16::from_be_bytes(o[4..6].try_into().unwrap()),
            time_hi_and_version: u16::from_be_bytes(o[6..8].try_into().unwrap()),
            clock_seq_hi_and_reserved: o[8], clock_seq_low: o[9],
            node: o[10..16].try_into().unwrap() }
    }
}
impl fmt::Display for BUuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.time_low, self.time_mid, self.time_hi_and_version,
            self.clock_seq_hi_and_reserved, self.clock_seq_low,
            self.node[0], self.node[1], self.node[2], self.node[3], self.node[4], self.node[5])
    }
}
impl std::str::FromStr for BUuid {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> { Self::parse(s).ok_or(()) }
}
pub fn bli_uuid_nil() -> BUuid { BUuid::nil() }
pub fn bli_uuid_is_nil(u: BUuid) -> bool { u.is_nil() }
pub fn bli_uuid_equal(a: BUuid, b: BUuid) -> bool { a == b }
pub fn bli_uuid_format(u: BUuid) -> String { u.to_string36() }
pub fn bli_uuid_parse_string(s: &str) -> Option<BUuid> { BUuid::parse(s) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        let u = BUuid::parse("123e4567-e89b-42d3-a456-426614174000").unwrap();
        assert_eq!(u.to_string36(), "123e4567-e89b-42d3-a456-426614174000");
        assert_eq!(BUuid::from_bytes(u.to_bytes()), u);
        assert!(BUuid::nil().is_nil()); assert!(BUuid::parse("nope").is_none());
    }
}
