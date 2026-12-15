//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_curveprofile_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_curveprofile_types.h";
pub const ORIGINAL_LINES: usize = 89;
pub const STATUS: &str = "written";

/// Float rectangle (duplicated from the DNA vector types header).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }

/// DNA enumeration `eCurveProfilePoint_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveProfilePoint_Flag(pub i16);
impl eCurveProfilePoint_Flag {
    pub const PROF_SELECT: Self = Self(((1 << 0)) as i16);
    pub const PROF_H1_SELECT: Self = Self(((1 << 1)) as i16);
    pub const PROF_H2_SELECT: Self = Self(((1 << 2)) as i16);
    pub const PROF_ACTIVE: Self = Self(((1 << 3)) as i16);
    pub const PROF_H1_ACTIVE: Self = Self(((1 << 4)) as i16);
    pub const PROF_H2_ACTIVE: Self = Self(((1 << 5)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveProfilePoint_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveProfilePoint_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveProfilePoint_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveProfilePoint_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PROF_SELECT: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_SELECT;
pub const PROF_H1_SELECT: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_H1_SELECT;
pub const PROF_H2_SELECT: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_H2_SELECT;
pub const PROF_ACTIVE: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_ACTIVE;
pub const PROF_H1_ACTIVE: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_H1_ACTIVE;
pub const PROF_H2_ACTIVE: eCurveProfilePoint_Flag = eCurveProfilePoint_Flag::PROF_H2_ACTIVE;

/// DNA enumeration `eCurveProfile_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveProfile_Flag(pub i32);
impl eCurveProfile_Flag {
    pub const PROF_USE_CLIP: Self = Self(((1 << 0)) as i32);
    pub const PROF_SAMPLE_STRAIGHT_EDGES: Self = Self(((1 << 2)) as i32);
    pub const PROF_SAMPLE_EVEN_LENGTHS: Self = Self(((1 << 3)) as i32);
    pub const PROF_DIRTY_PRESET: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveProfile_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveProfile_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveProfile_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveProfile_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PROF_USE_CLIP: eCurveProfile_Flag = eCurveProfile_Flag::PROF_USE_CLIP;
pub const PROF_SAMPLE_STRAIGHT_EDGES: eCurveProfile_Flag = eCurveProfile_Flag::PROF_SAMPLE_STRAIGHT_EDGES;
pub const PROF_SAMPLE_EVEN_LENGTHS: eCurveProfile_Flag = eCurveProfile_Flag::PROF_SAMPLE_EVEN_LENGTHS;
pub const PROF_DIRTY_PRESET: eCurveProfile_Flag = eCurveProfile_Flag::PROF_DIRTY_PRESET;

/// DNA enumeration `eCurveProfilePresets` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveProfilePresets(pub i32);
impl eCurveProfilePresets {
    pub const PROF_PRESET_LINE: Self = Self((0) as i32);
    pub const PROF_PRESET_SUPPORTS: Self = Self((1) as i32);
    pub const PROF_PRESET_CORNICE: Self = Self((2) as i32);
    pub const PROF_PRESET_CROWN: Self = Self((3) as i32);
    pub const PROF_PRESET_STEPS: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveProfilePresets { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveProfilePresets { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveProfilePresets { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveProfilePresets { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PROF_PRESET_LINE: eCurveProfilePresets = eCurveProfilePresets::PROF_PRESET_LINE;
pub const PROF_PRESET_SUPPORTS: eCurveProfilePresets = eCurveProfilePresets::PROF_PRESET_SUPPORTS;
pub const PROF_PRESET_CORNICE: eCurveProfilePresets = eCurveProfilePresets::PROF_PRESET_CORNICE;
pub const PROF_PRESET_CROWN: eCurveProfilePresets = eCurveProfilePresets::PROF_PRESET_CROWN;
pub const PROF_PRESET_STEPS: eCurveProfilePresets = eCurveProfilePresets::PROF_PRESET_STEPS;

/// DNA struct `CurveProfilePoint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveProfilePoint {
    pub x: f32,
    pub y: f32,
    pub flag: eCurveProfilePoint_Flag,
    pub h1: i8,
    pub h2: i8,
    pub h1_loc: [f32; 2],
    pub h2_loc: [f32; 2],
    pub _pad: [i8; 4],
    pub profile: *mut CurveProfile,
}
impl Default for CurveProfilePoint {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            flag: Default::default(),
            h1: 0,
            h2: 0,
            h1_loc: [0.0; 2],
            h2_loc: [0.0; 2],
            _pad: [0; 4],
            profile: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `CurveProfile`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveProfile {
    pub path_len: i16,
    pub segments_len: i16,
    pub preset: eCurveProfilePresets,
    pub path: *mut CurveProfilePoint,
    pub table: *mut CurveProfilePoint,
    pub segments: *mut CurveProfilePoint,
    pub flag: eCurveProfile_Flag,
    pub changed_timestamp: i32,
    pub view_rect: rctf,
    pub clip_rect: rctf,
}
impl Default for CurveProfile {
    fn default() -> Self {
        Self {
            path_len: 0,
            segments_len: 0,
            preset: eCurveProfilePresets::PROF_PRESET_LINE,
            path: core::ptr::null_mut(),
            table: core::ptr::null_mut(),
            segments: core::ptr::null_mut(),
            flag: Default::default(),
            changed_timestamp: 0,
            view_rect: Default::default(),
            clip_rect: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = CurveProfilePoint::default();
        let _ = CurveProfile::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eCurveProfilePresets::PROF_PRESET_LINE.to_raw() as i64, 0);
        assert_eq!(eCurveProfilePresets::PROF_PRESET_SUPPORTS.to_raw() as i64, 1);
        assert_eq!(eCurveProfilePresets::PROF_PRESET_CORNICE.to_raw() as i64, 2);
        assert_eq!(eCurveProfilePresets::PROF_PRESET_CROWN.to_raw() as i64, 3);
        assert_eq!(eCurveProfilePresets::PROF_PRESET_STEPS.to_raw() as i64, 4);
        assert_eq!(eCurveProfile_Flag::PROF_USE_CLIP.to_raw() as i64, 1);
        assert_eq!(eCurveProfile_Flag::PROF_SAMPLE_STRAIGHT_EDGES.to_raw() as i64, 4);
        assert_eq!(eCurveProfile_Flag::PROF_SAMPLE_EVEN_LENGTHS.to_raw() as i64, 8);
        assert_eq!(eCurveProfile_Flag::PROF_DIRTY_PRESET.to_raw() as i64, 16);
        assert_eq!(eCurveProfilePoint_Flag::PROF_SELECT.to_raw() as i64, 1);
        assert_eq!(eCurveProfilePoint_Flag::PROF_H1_SELECT.to_raw() as i64, 2);
        assert_eq!(eCurveProfilePoint_Flag::PROF_H2_SELECT.to_raw() as i64, 4);
        assert_eq!(eCurveProfilePoint_Flag::PROF_ACTIVE.to_raw() as i64, 8);
        assert_eq!(eCurveProfilePoint_Flag::PROF_H1_ACTIVE.to_raw() as i64, 16);
        assert_eq!(eCurveProfilePoint_Flag::PROF_H2_ACTIVE.to_raw() as i64, 32);
    }
}
