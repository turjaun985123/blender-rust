//! Rust port of upstream Blender DNA header `DNA_nla_types.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_nla_types.h";
pub const ORIGINAL_LINES: usize = 101;
pub const STATUS: &str = "written";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Object { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bAction { pub _placeholder: [u8; 0] }

/// DNA enum `eActStrip_Mode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eActStrip_Mode(pub i16);
impl eActStrip_Mode {
    pub const ACTSTRIPMODE_BLEND: Self = Self((0) as i16);
    pub const ACTSTRIPMODE_ADD: Self = Self((1) as i16);
}
impl core::ops::BitOr for eActStrip_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eActStrip_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eActStrip_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eActStrip_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eActStrip_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eActStrip_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eActStrip_Flag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eActStrip_Flag(pub i16);
impl eActStrip_Flag {
    pub const ACTSTRIP_SELECT: Self = Self(((1 << 0)) as i16);
    pub const ACTSTRIP_USESTRIDE: Self = Self(((1 << 1)) as i16);
    pub const ACTSTRIP_HOLDLASTFRAME: Self = Self(((1 << 3)) as i16);
    pub const ACTSTRIP_ACTIVE: Self = Self(((1 << 4)) as i16);
    pub const ACTSTRIP_LOCK_ACTION: Self = Self(((1 << 5)) as i16);
    pub const ACTSTRIP_MUTE: Self = Self(((1 << 6)) as i16);
    pub const ACTSTRIP_REVERSE: Self = Self(((1 << 7)) as i16);
    pub const ACTSTRIP_AUTO_BLENDS: Self = Self(((1 << 11)) as i16);
}
impl core::ops::BitOr for eActStrip_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eActStrip_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eActStrip_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eActStrip_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eActStrip_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eActStrip_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `bActionModifier`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bActionModifier {
    pub next: Option<Box<bActionModifier>>,
    pub prev: Option<Box<bActionModifier>>,
    pub r#type: i16,
    pub flag: i16,
    pub channel: [u8; 32],
    pub noisesize: f32,
    pub turbul: f32,
    pub channels: i16,
    pub no_rot_axis: i16,
    pub ob: Option<Box<Object>>,
}
impl Default for bActionModifier {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            r#type: (0) as i16,
            flag: (0) as i16,
            channel: dna_char_array::<32>(b""),
            noisesize: 0.0,
            turbul: 0.0,
            channels: (0) as i16,
            no_rot_axis: (0) as i16,
            ob: None,
        }
    }
}

/// DNA struct `bActionStrip`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bActionStrip {
    pub next: Option<Box<bActionStrip>>,
    pub prev: Option<Box<bActionStrip>>,
    pub flag: eActStrip_Flag,
    pub mode: eActStrip_Mode,
    pub stride_axis: i16,
    pub curmod: i16,
    pub act: Option<Box<bAction>>,
    pub object: Option<Box<Object>>,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub actoffs: f32,
    pub stridelen: f32,
    pub repeat: f32,
    pub scale: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub stridechannel: [u8; 32],
    pub offs_bone: [u8; 32],
    pub modifiers: ListBaseT<bActionModifier>,
}
impl Default for bActionStrip {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            flag: eActStrip_Flag(0),
            mode: eActStrip_Mode((eActStrip_Mode::ACTSTRIPMODE_BLEND.0) as i16),
            stride_axis: (0) as i16,
            curmod: (0) as i16,
            act: None,
            object: None,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            actoffs: 0.0,
            stridelen: 0.0,
            repeat: 0.0,
            scale: 0.0,
            blendin: 0.0,
            blendout: 0.0,
            stridechannel: dna_char_array::<32>(b""),
            offs_bone: dna_char_array::<32>(b""),
            modifiers: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = bActionModifier::default();
        let _ = bActionStrip::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eActStrip_Mode::ACTSTRIPMODE_BLEND.0, 0 as i16);
        assert_eq!(eActStrip_Mode::ACTSTRIPMODE_ADD.0, 1 as i16);
        assert_eq!(eActStrip_Flag::ACTSTRIP_SELECT.0, 1 as i16);
        assert_eq!(eActStrip_Flag::ACTSTRIP_USESTRIDE.0, 2 as i16);
        assert_eq!(eActStrip_Flag::ACTSTRIP_HOLDLASTFRAME.0, 8 as i16);
    }
}
