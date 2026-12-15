//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_image_enums.h`.
//!
//! Field order, field names, fixed array sizes, explicit padding
//! members and enumeration values follow the original header, since
//! DNA layout is part of the .blend file format. Pointers stay raw
//! pointers (null by default) so member sizes match the C layout;
//! ownership/lifetime rules live in the code that uses these types,
//! exactly as in the original. Types defined in other headers are
//! duplicated locally where they are enumerations, and represented
//! by opaque stand-ins where they are structs (see STATUS).

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_image_enums.h";
pub const ORIGINAL_LINES: usize = 20;
pub const STATUS: &str = "written";

/// DNA enumeration `ImColorMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ImColorMode(pub i8);
impl ImColorMode {
    pub const BW: Self = Self((8) as i8);
    pub const BW_A: Self = Self((16) as i8);
    pub const RGB: Self = Self((24) as i8);
    pub const RGBA: Self = Self((32) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ImColorMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ImColorMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ImColorMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ImColorMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        // No structs in this header; constants/enums are checked below.
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(ImColorMode::BW.to_raw() as i64, 8);
        assert_eq!(ImColorMode::BW_A.to_raw() as i64, 16);
        assert_eq!(ImColorMode::RGB.to_raw() as i64, 24);
        assert_eq!(ImColorMode::RGBA.to_raw() as i64, 32);
    }
}
