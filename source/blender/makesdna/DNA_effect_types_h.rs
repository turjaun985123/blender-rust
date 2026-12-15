//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_effect_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_effect_types.h";
pub const ORIGINAL_LINES: usize = 157;
pub const STATUS: &str = "written";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// DNA enumeration `ePartEff_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ePartEff_Flag(pub i16);
impl ePartEff_Flag {
    pub const PAF_BSPLINE: Self = Self((1 << 1) as i16);
    pub const PAF_STATIC: Self = Self((1 << 2) as i16);
    pub const PAF_FACE: Self = Self((1 << 3) as i16);
    pub const PAF_ANIMATED: Self = Self((1 << 4) as i16);
    pub const PAF_UNBORN: Self = Self((1 << 5) as i16);
    pub const PAF_OFACE: Self = Self((1 << 6) as i16);
    pub const PAF_SHOWE: Self = Self((1 << 7) as i16);
    pub const PAF_TRAND: Self = Self((1 << 8) as i16);
    pub const PAF_EDISTR: Self = Self((1 << 9) as i16);
    pub const PAF_DIED: Self = Self((1 << 11) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePartEff_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePartEff_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePartEff_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePartEff_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PAF_BSPLINE: ePartEff_Flag = ePartEff_Flag::PAF_BSPLINE;
pub const PAF_STATIC: ePartEff_Flag = ePartEff_Flag::PAF_STATIC;
pub const PAF_FACE: ePartEff_Flag = ePartEff_Flag::PAF_FACE;
pub const PAF_ANIMATED: ePartEff_Flag = ePartEff_Flag::PAF_ANIMATED;
pub const PAF_UNBORN: ePartEff_Flag = ePartEff_Flag::PAF_UNBORN;
pub const PAF_OFACE: ePartEff_Flag = ePartEff_Flag::PAF_OFACE;
pub const PAF_SHOWE: ePartEff_Flag = ePartEff_Flag::PAF_SHOWE;
pub const PAF_TRAND: ePartEff_Flag = ePartEff_Flag::PAF_TRAND;
pub const PAF_EDISTR: ePartEff_Flag = ePartEff_Flag::PAF_EDISTR;
pub const PAF_DIED: ePartEff_Flag = ePartEff_Flag::PAF_DIED;

/// DNA enumeration `ePartEff_Flag2` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ePartEff_Flag2(pub i16);
impl ePartEff_Flag2 {
    pub const PAF_TEXTIME: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePartEff_Flag2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePartEff_Flag2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePartEff_Flag2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePartEff_Flag2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PAF_TEXTIME: ePartEff_Flag2 = ePartEff_Flag2::PAF_TEXTIME;

/// DNA enumeration `eEffect_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eEffect_Type(pub i16);
impl eEffect_Type {
    pub const EFF_BUILD: Self = Self((0) as i16);
    pub const EFF_PARTICLE: Self = Self((1) as i16);
    pub const EFF_WAVE: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eEffect_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eEffect_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eEffect_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eEffect_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const EFF_BUILD: eEffect_Type = eEffect_Type::EFF_BUILD;
pub const EFF_PARTICLE: eEffect_Type = eEffect_Type::EFF_PARTICLE;
pub const EFF_WAVE: eEffect_Type = eEffect_Type::EFF_WAVE;

/// DNA enumeration `eEffect_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eEffect_Flag(pub i16);
impl eEffect_Flag {
    pub const EFF_SELECT: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eEffect_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eEffect_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eEffect_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eEffect_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const EFF_SELECT: eEffect_Flag = eEffect_Flag::EFF_SELECT;

/// DNA enumeration `ePartEff_SType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ePartEff_SType(pub i16);
impl ePartEff_SType {
    pub const PAF_NORMAL: Self = Self((0) as i16);
    pub const PAF_VECT: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePartEff_SType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePartEff_SType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePartEff_SType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePartEff_SType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PAF_NORMAL: ePartEff_SType = ePartEff_SType::PAF_NORMAL;
pub const PAF_VECT: ePartEff_SType = ePartEff_SType::PAF_VECT;

/// DNA enumeration `ePartEff_TexMap` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ePartEff_TexMap(pub i16);
impl ePartEff_TexMap {
    pub const PAF_TEXINT: Self = Self((0) as i16);
    pub const PAF_TEXRGB: Self = Self((1) as i16);
    pub const PAF_TEXGRAD: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePartEff_TexMap { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePartEff_TexMap { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePartEff_TexMap { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePartEff_TexMap { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PAF_TEXINT: ePartEff_TexMap = ePartEff_TexMap::PAF_TEXINT;
pub const PAF_TEXRGB: ePartEff_TexMap = ePartEff_TexMap::PAF_TEXRGB;
pub const PAF_TEXGRAD: ePartEff_TexMap = ePartEff_TexMap::PAF_TEXGRAD;

/// DNA struct `Effect`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    pub next: *mut Effect,
    pub prev: *mut Effect,
    pub r#type: eEffect_Type,
    pub flag: eEffect_Flag,
    pub buttype: i16,
    pub _pad0: [i8; 2],
}
impl Default for Effect {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eEffect_Type::EFF_BUILD,
            flag: Default::default(),
            buttype: 0,
            _pad0: [0; 2],
        }
    }
}

/// DNA struct `BuildEff`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildEff {
    pub next: *mut BuildEff,
    pub prev: *mut BuildEff,
    pub r#type: eEffect_Type,
    pub flag: eEffect_Flag,
    pub buttype: i16,
    pub _pad0: [i8; 2],
    pub len: f32,
    pub sfra: f32,
}
impl Default for BuildEff {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eEffect_Type::EFF_BUILD,
            flag: Default::default(),
            buttype: 0,
            _pad0: [0; 2],
            len: 0.0,
            sfra: 0.0,
        }
    }
}

/// DNA struct `Particle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub time: f32,
    pub lifetime: f32,
    pub mat_nr: i16,
    pub _pad0: [i8; 2],
}
impl Default for Particle {
    fn default() -> Self {
        Self {
            co: [0.0; 3],
            no: [0.0; 3],
            time: 0.0,
            lifetime: 0.0,
            mat_nr: 0,
            _pad0: [0; 2],
        }
    }
}

/// DNA struct `PartEff`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartEff {
    pub next: *mut PartEff,
    pub prev: *mut PartEff,
    pub r#type: eEffect_Type,
    pub flag: ePartEff_Flag,
    pub buttype: i16,
    pub stype: ePartEff_SType,
    pub vertgroup: i16,
    pub userjit: i16,
    pub sta: f32,
    pub end: f32,
    pub lifetime: f32,
    pub totpart: i32,
    pub totkey: i32,
    pub seed: i32,
    pub normfac: f32,
    pub obfac: f32,
    pub randfac: f32,
    pub texfac: f32,
    pub randlife: f32,
    pub force: [f32; 3],
    pub damp: f32,
    pub nabla: f32,
    pub vectsize: f32,
    pub maxlen: f32,
    pub defvec: [f32; 3],
    pub _pad: [i8; 4],
    pub mult: [f32; 4],
    pub life: [f32; 4],
    pub child: [i16; 4],
    pub mat: [i16; 4],
    pub texmap: ePartEff_TexMap,
    pub curmult: i16,
    pub staticstep: i16,
    pub omat: i16,
    pub timetex: i16,
    pub speedtex: i16,
    pub flag2: ePartEff_Flag2,
    pub flag2neg: ePartEff_Flag2,
    pub disp: i16,
    pub vertgroup_v: i16,
    pub vgroupname: [i8; 64],
    pub vgroupname_v: [i8; 64],
    pub imat: [[f32; 4]; 4],
    pub keys: *mut Particle,
    pub group: *mut Collection,
}
impl Default for PartEff {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eEffect_Type::EFF_BUILD,
            flag: Default::default(),
            buttype: 0,
            stype: ePartEff_SType::PAF_NORMAL,
            vertgroup: 0,
            userjit: 0,
            sta: 0.0,
            end: 0.0,
            lifetime: 0.0,
            totpart: 0,
            totkey: 0,
            seed: 0,
            normfac: 0.0,
            obfac: 0.0,
            randfac: 0.0,
            texfac: 0.0,
            randlife: 0.0,
            force: [0.0; 3],
            damp: 0.0,
            nabla: 0.0,
            vectsize: 0.0,
            maxlen: 0.0,
            defvec: [0.0; 3],
            _pad: [0; 4],
            mult: [0.0; 4],
            life: [0.0; 4],
            child: [0; 4],
            mat: [0; 4],
            texmap: ePartEff_TexMap::PAF_TEXINT,
            curmult: 0,
            staticstep: 0,
            omat: 0,
            timetex: 0,
            speedtex: 0,
            flag2: Default::default(),
            flag2neg: Default::default(),
            disp: 0,
            vertgroup_v: 0,
            vgroupname: [0; 64],
            vgroupname_v: [0; 64],
            imat: [[0.0; 4]; 4],
            keys: core::ptr::null_mut(),
            group: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `WaveEff`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveEff {
    pub next: *mut WaveEff,
    pub prev: *mut WaveEff,
    pub r#type: eEffect_Type,
    pub flag: eEffect_Flag,
    pub buttype: i16,
    pub stype: i16,
    pub startx: f32,
    pub starty: f32,
    pub height: f32,
    pub width: f32,
    pub narrow: f32,
    pub speed: f32,
    pub minfac: f32,
    pub damp: f32,
    pub timeoffs: f32,
    pub lifetime: f32,
}
impl Default for WaveEff {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eEffect_Type::EFF_BUILD,
            flag: Default::default(),
            buttype: 0,
            stype: 0,
            startx: 0.0,
            starty: 0.0,
            height: 0.0,
            width: 0.0,
            narrow: 0.0,
            speed: 0.0,
            minfac: 0.0,
            damp: 0.0,
            timeoffs: 0.0,
            lifetime: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = Effect::default();
        let _ = BuildEff::default();
        let _ = Particle::default();
        let _ = PartEff::default();
        let _ = WaveEff::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eEffect_Type::EFF_BUILD.to_raw() as i64, 0);
        assert_eq!(eEffect_Type::EFF_PARTICLE.to_raw() as i64, 1);
        assert_eq!(eEffect_Type::EFF_WAVE.to_raw() as i64, 2);
        assert_eq!(ePartEff_SType::PAF_NORMAL.to_raw() as i64, 0);
        assert_eq!(ePartEff_SType::PAF_VECT.to_raw() as i64, 1);
        assert_eq!(eEffect_Flag::EFF_SELECT.to_raw() as i64, 1);
        assert_eq!(ePartEff_TexMap::PAF_TEXINT.to_raw() as i64, 0);
        assert_eq!(ePartEff_TexMap::PAF_TEXRGB.to_raw() as i64, 1);
        assert_eq!(ePartEff_TexMap::PAF_TEXGRAD.to_raw() as i64, 2);
        assert_eq!(ePartEff_Flag2::PAF_TEXTIME.to_raw() as i64, 1);
        assert_eq!(ePartEff_Flag::PAF_BSPLINE.to_raw() as i64, 2);
        assert_eq!(ePartEff_Flag::PAF_STATIC.to_raw() as i64, 4);
        assert_eq!(ePartEff_Flag::PAF_FACE.to_raw() as i64, 8);
        assert_eq!(ePartEff_Flag::PAF_ANIMATED.to_raw() as i64, 16);
        assert_eq!(ePartEff_Flag::PAF_UNBORN.to_raw() as i64, 32);
        assert_eq!(ePartEff_Flag::PAF_OFACE.to_raw() as i64, 64);
        assert_eq!(ePartEff_Flag::PAF_SHOWE.to_raw() as i64, 128);
        assert_eq!(ePartEff_Flag::PAF_TRAND.to_raw() as i64, 256);
        assert_eq!(ePartEff_Flag::PAF_EDISTR.to_raw() as i64, 512);
        assert_eq!(ePartEff_Flag::PAF_DIED.to_raw() as i64, 2048);
    }
}
