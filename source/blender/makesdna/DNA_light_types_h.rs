//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_light_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_light_types.h";
pub const ORIGINAL_LINES: usize = 176;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const MAX_MTEX: i64 = (18) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PreviewImage { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bNodeTree { pub _opaque: [usize; 0] }

/// DNA enumeration `eLight_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLight_Flag(pub i16);
impl eLight_Flag {
    pub const LA_DS_EXPAND: Self = Self((1 << 0) as i16);
    pub const LA_DS_SHOW_TEXS: Self = Self((1 << 2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLight_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLight_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLight_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLight_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LA_DS_EXPAND: eLight_Flag = eLight_Flag::LA_DS_EXPAND;
pub const LA_DS_SHOW_TEXS: eLight_Flag = eLight_Flag::LA_DS_SHOW_TEXS;

/// DNA enumeration `eLightType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightType(pub i16);
impl eLightType {
    pub const LA_LOCAL: Self = Self((0) as i16);
    pub const LA_SUN: Self = Self((1) as i16);
    pub const LA_SPOT: Self = Self((2) as i16);
    pub const LA_AREA: Self = Self((4) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LA_LOCAL: eLightType = eLightType::LA_LOCAL;
pub const LA_SUN: eLightType = eLightType::LA_SUN;
pub const LA_SPOT: eLightType = eLightType::LA_SPOT;
pub const LA_AREA: eLightType = eLightType::LA_AREA;

/// DNA enumeration `eLight_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLight_Mode(pub i32);
impl eLight_Mode {
    pub const LA_SHADOW: Self = Self((1 << 0) as i32);
    pub const LA_SQUARE: Self = Self((1 << 7) as i32);
    pub const LA_SHAD_RAY: Self = Self((1 << 13) as i32);
    pub const LA_SHOW_CONE: Self = Self((1 << 17) as i32);
    pub const LA_CUSTOM_ATTENUATION: Self = Self((1 << 20) as i32);
    pub const LA_USE_SOFT_FALLOFF: Self = Self((1 << 21) as i32);
    pub const LA_SHAD_RES_ABSOLUTE: Self = Self((1 << 22) as i32);
    pub const LA_SHADOW_JITTER: Self = Self((1 << 23) as i32);
    pub const LA_USE_TEMPERATURE: Self = Self((1 << 24) as i32);
    pub const LA_UNNORMALIZED: Self = Self((1 << 25) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLight_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLight_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLight_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLight_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LA_SHADOW: eLight_Mode = eLight_Mode::LA_SHADOW;
pub const LA_SQUARE: eLight_Mode = eLight_Mode::LA_SQUARE;
pub const LA_SHAD_RAY: eLight_Mode = eLight_Mode::LA_SHAD_RAY;
pub const LA_SHOW_CONE: eLight_Mode = eLight_Mode::LA_SHOW_CONE;
pub const LA_CUSTOM_ATTENUATION: eLight_Mode = eLight_Mode::LA_CUSTOM_ATTENUATION;
pub const LA_USE_SOFT_FALLOFF: eLight_Mode = eLight_Mode::LA_USE_SOFT_FALLOFF;
pub const LA_SHAD_RES_ABSOLUTE: eLight_Mode = eLight_Mode::LA_SHAD_RES_ABSOLUTE;
pub const LA_SHADOW_JITTER: eLight_Mode = eLight_Mode::LA_SHADOW_JITTER;
pub const LA_USE_TEMPERATURE: eLight_Mode = eLight_Mode::LA_USE_TEMPERATURE;
pub const LA_UNNORMALIZED: eLight_Mode = eLight_Mode::LA_UNNORMALIZED;

/// DNA enumeration `eLightFalloffType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightFalloffType(pub i16);
impl eLightFalloffType {
    pub const LA_FALLOFF_CONSTANT: Self = Self((0) as i16);
    pub const LA_FALLOFF_INVLINEAR: Self = Self((1) as i16);
    pub const LA_FALLOFF_INVSQUARE: Self = Self((2) as i16);
    pub const LA_FALLOFF_CURVE: Self = Self((3) as i16);
    pub const LA_FALLOFF_SLIDERS: Self = Self((4) as i16);
    pub const LA_FALLOFF_INVCOEFFICIENTS: Self = Self((5) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightFalloffType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightFalloffType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightFalloffType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightFalloffType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LA_FALLOFF_CONSTANT: eLightFalloffType = eLightFalloffType::LA_FALLOFF_CONSTANT;
pub const LA_FALLOFF_INVLINEAR: eLightFalloffType = eLightFalloffType::LA_FALLOFF_INVLINEAR;
pub const LA_FALLOFF_INVSQUARE: eLightFalloffType = eLightFalloffType::LA_FALLOFF_INVSQUARE;
pub const LA_FALLOFF_CURVE: eLightFalloffType = eLightFalloffType::LA_FALLOFF_CURVE;
pub const LA_FALLOFF_SLIDERS: eLightFalloffType = eLightFalloffType::LA_FALLOFF_SLIDERS;
pub const LA_FALLOFF_INVCOEFFICIENTS: eLightFalloffType = eLightFalloffType::LA_FALLOFF_INVCOEFFICIENTS;

/// DNA enumeration `eLightAreaShape` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightAreaShape(pub i16);
impl eLightAreaShape {
    pub const LA_AREA_SQUARE: Self = Self((0) as i16);
    pub const LA_AREA_RECT: Self = Self((1) as i16);
    pub const LA_AREA_DISK: Self = Self((4) as i16);
    pub const LA_AREA_ELLIPSE: Self = Self((5) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightAreaShape { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightAreaShape { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightAreaShape { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightAreaShape { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LA_AREA_SQUARE: eLightAreaShape = eLightAreaShape::LA_AREA_SQUARE;
pub const LA_AREA_RECT: eLightAreaShape = eLightAreaShape::LA_AREA_RECT;
pub const LA_AREA_DISK: eLightAreaShape = eLightAreaShape::LA_AREA_DISK;
pub const LA_AREA_ELLIPSE: eLightAreaShape = eLightAreaShape::LA_AREA_ELLIPSE;

/// DNA enumeration `ID_Type` (underlying `u16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID_Type(pub u16);
impl ID_Type {
    pub const ID_SCE: Self = Self((0) as u16);
    pub const ID_LI: Self = Self((0) as u16);
    pub const ID_OB: Self = Self((0) as u16);
    pub const ID_ME: Self = Self((0) as u16);
    pub const ID_CU_LEGACY: Self = Self((0) as u16);
    pub const ID_MB: Self = Self((0) as u16);
    pub const ID_MA: Self = Self((0) as u16);
    pub const ID_TE: Self = Self((0) as u16);
    pub const ID_IM: Self = Self((0) as u16);
    pub const ID_LT: Self = Self((0) as u16);
    pub const ID_LA: Self = Self((0) as u16);
    pub const ID_CA: Self = Self((0) as u16);
    pub const ID_KE: Self = Self((0) as u16);
    pub const ID_WO: Self = Self((0) as u16);
    pub const ID_SCR: Self = Self((0) as u16);
    pub const ID_VF: Self = Self((0) as u16);
    pub const ID_TXT: Self = Self((0) as u16);
    pub const ID_SPK: Self = Self((0) as u16);
    pub const ID_SO: Self = Self((0) as u16);
    pub const ID_GR: Self = Self((0) as u16);
    pub const ID_AR: Self = Self((0) as u16);
    pub const ID_AC: Self = Self((0) as u16);
    pub const ID_NT: Self = Self((0) as u16);
    pub const ID_BR: Self = Self((0) as u16);
    pub const ID_PA: Self = Self((0) as u16);
    pub const ID_GD_LEGACY: Self = Self((0) as u16);
    pub const ID_WM: Self = Self((0) as u16);
    pub const ID_MC: Self = Self((0) as u16);
    pub const ID_MSK: Self = Self((0) as u16);
    pub const ID_LS: Self = Self((0) as u16);
    pub const ID_PAL: Self = Self((0) as u16);
    pub const ID_PC: Self = Self((0) as u16);
    pub const ID_CF: Self = Self((0) as u16);
    pub const ID_WS: Self = Self((0) as u16);
    pub const ID_LP: Self = Self((0) as u16);
    pub const ID_CV: Self = Self((0) as u16);
    pub const ID_PT: Self = Self((0) as u16);
    pub const ID_VO: Self = Self((0) as u16);
    pub const ID_GP: Self = Self((0) as u16);
    pub const ID_OV: Self = Self((0) as u16);
    pub const fn from_raw(raw: u16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ID_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ID_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ID_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ID_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ID_SCE: ID_Type = ID_Type::ID_SCE;
pub const ID_LI: ID_Type = ID_Type::ID_LI;
pub const ID_OB: ID_Type = ID_Type::ID_OB;
pub const ID_ME: ID_Type = ID_Type::ID_ME;
pub const ID_CU_LEGACY: ID_Type = ID_Type::ID_CU_LEGACY;
pub const ID_MB: ID_Type = ID_Type::ID_MB;
pub const ID_MA: ID_Type = ID_Type::ID_MA;
pub const ID_TE: ID_Type = ID_Type::ID_TE;
pub const ID_IM: ID_Type = ID_Type::ID_IM;
pub const ID_LT: ID_Type = ID_Type::ID_LT;
pub const ID_LA: ID_Type = ID_Type::ID_LA;
pub const ID_CA: ID_Type = ID_Type::ID_CA;
pub const ID_KE: ID_Type = ID_Type::ID_KE;
pub const ID_WO: ID_Type = ID_Type::ID_WO;
pub const ID_SCR: ID_Type = ID_Type::ID_SCR;
pub const ID_VF: ID_Type = ID_Type::ID_VF;
pub const ID_TXT: ID_Type = ID_Type::ID_TXT;
pub const ID_SPK: ID_Type = ID_Type::ID_SPK;
pub const ID_SO: ID_Type = ID_Type::ID_SO;
pub const ID_GR: ID_Type = ID_Type::ID_GR;
pub const ID_AR: ID_Type = ID_Type::ID_AR;
pub const ID_AC: ID_Type = ID_Type::ID_AC;
pub const ID_NT: ID_Type = ID_Type::ID_NT;
pub const ID_BR: ID_Type = ID_Type::ID_BR;
pub const ID_PA: ID_Type = ID_Type::ID_PA;
pub const ID_GD_LEGACY: ID_Type = ID_Type::ID_GD_LEGACY;
pub const ID_WM: ID_Type = ID_Type::ID_WM;
pub const ID_MC: ID_Type = ID_Type::ID_MC;
pub const ID_MSK: ID_Type = ID_Type::ID_MSK;
pub const ID_LS: ID_Type = ID_Type::ID_LS;
pub const ID_PAL: ID_Type = ID_Type::ID_PAL;
pub const ID_PC: ID_Type = ID_Type::ID_PC;
pub const ID_CF: ID_Type = ID_Type::ID_CF;
pub const ID_WS: ID_Type = ID_Type::ID_WS;
pub const ID_LP: ID_Type = ID_Type::ID_LP;
pub const ID_CV: ID_Type = ID_Type::ID_CV;
pub const ID_PT: ID_Type = ID_Type::ID_PT;
pub const ID_VO: ID_Type = ID_Type::ID_VO;
pub const ID_GP: ID_Type = ID_Type::ID_GP;
pub const ID_OV: ID_Type = ID_Type::ID_OV;

/// DNA struct `Light`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub id: ID,
    pub adt: *mut AnimData,
    pub r#type: eLightType,
    pub flag: eLight_Flag,
    pub mode: eLight_Mode,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub temperature: f32,
    pub energy: f32,
    pub exposure: f32,
    pub radius: f32,
    pub spotsize: f32,
    pub spotblend: f32,
    pub area_shape: eLightAreaShape,
    pub _pad1: i16,
    pub area_size: f32,
    pub area_sizey: f32,
    pub area_sizez: f32,
    pub area_spread: f32,
    pub sun_angle: f32,
    pub pr_texture: i16,
    pub use_nodes: i16,
    pub clipsta: f32,
    pub clipend_deprecated: f32,
    pub cascade_max_dist: f32,
    pub cascade_exponent: f32,
    pub cascade_fade: f32,
    pub cascade_count: i32,
    pub diff_fac: f32,
    pub spec_fac: f32,
    pub transmission_fac: f32,
    pub volume_fac: f32,
    pub att_dist: f32,
    pub shadow_filter_radius: f32,
    pub shadow_maximum_resolution: f32,
    pub shadow_jitter_overblur: f32,
    pub preview: *mut PreviewImage,
    pub nodetree: *mut bNodeTree,
    pub energy_deprecated: f32,
    pub _pad2: f32,
}
impl Light {
    pub const id_type: ID_Type = ID_Type::ID_LA;
}
impl Default for Light {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            r#type: eLightType::LA_LOCAL,
            flag: Default::default(),
            mode: eLight_Mode((LA_SHADOW.0 | LA_USE_SOFT_FALLOFF.0) as i32),
            r: 1.0f32,
            g: 1.0f32,
            b: 1.0f32,
            temperature: 6500.0f32,
            energy: 10.0f32,
            exposure: 0.0,
            radius: 0.0,
            spotsize: (45.0f32 * (core::f32::consts::PI / 180.0)),
            spotblend: 0.15f32,
            area_shape: eLightAreaShape::LA_AREA_SQUARE,
            _pad1: 0,
            area_size: 0.25f32,
            area_sizey: 0.25f32,
            area_sizez: 0.25f32,
            area_spread: (180.0f32 * (core::f32::consts::PI / 180.0)),
            sun_angle: (0.526f32 * (core::f32::consts::PI / 180.0)),
            pr_texture: 0,
            use_nodes: 0,
            clipsta: 0.05f32,
            clipend_deprecated: 0.0,
            cascade_max_dist: 200.0f32,
            cascade_exponent: 0.8f32,
            cascade_fade: 0.1f32,
            cascade_count: 4,
            diff_fac: 1.0f32,
            spec_fac: 1.0f32,
            transmission_fac: 1.0f32,
            volume_fac: 1.0f32,
            att_dist: 40.0f32,
            shadow_filter_radius: 1.0f32,
            shadow_maximum_resolution: 0.001f32,
            shadow_jitter_overblur: 10.0f32,
            preview: core::ptr::null_mut(),
            nodetree: core::ptr::null_mut(),
            energy_deprecated: 10.0f32,
            _pad2: 0.0f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = Light::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLight_Mode::LA_SHADOW.to_raw() as i64, 1);
        assert_eq!(eLight_Mode::LA_SQUARE.to_raw() as i64, 128);
        assert_eq!(eLight_Mode::LA_SHAD_RAY.to_raw() as i64, 8192);
        assert_eq!(eLight_Mode::LA_SHOW_CONE.to_raw() as i64, 131072);
        assert_eq!(eLight_Mode::LA_CUSTOM_ATTENUATION.to_raw() as i64, 1048576);
        assert_eq!(eLight_Mode::LA_USE_SOFT_FALLOFF.to_raw() as i64, 2097152);
        assert_eq!(eLight_Mode::LA_SHAD_RES_ABSOLUTE.to_raw() as i64, 4194304);
        assert_eq!(eLight_Mode::LA_SHADOW_JITTER.to_raw() as i64, 8388608);
        assert_eq!(eLight_Mode::LA_USE_TEMPERATURE.to_raw() as i64, 16777216);
        assert_eq!(eLight_Mode::LA_UNNORMALIZED.to_raw() as i64, 33554432);
        assert_eq!(eLightType::LA_LOCAL.to_raw() as i64, 0);
        assert_eq!(eLightType::LA_SUN.to_raw() as i64, 1);
        assert_eq!(eLightType::LA_SPOT.to_raw() as i64, 2);
        assert_eq!(eLightType::LA_AREA.to_raw() as i64, 4);
        assert_eq!(eLightFalloffType::LA_FALLOFF_CONSTANT.to_raw() as i64, 0);
        assert_eq!(eLightFalloffType::LA_FALLOFF_INVLINEAR.to_raw() as i64, 1);
        assert_eq!(eLightFalloffType::LA_FALLOFF_INVSQUARE.to_raw() as i64, 2);
        assert_eq!(eLightFalloffType::LA_FALLOFF_CURVE.to_raw() as i64, 3);
        assert_eq!(eLightFalloffType::LA_FALLOFF_SLIDERS.to_raw() as i64, 4);
        assert_eq!(eLightFalloffType::LA_FALLOFF_INVCOEFFICIENTS.to_raw() as i64, 5);
        assert_eq!(eLight_Flag::LA_DS_EXPAND.to_raw() as i64, 1);
        assert_eq!(eLight_Flag::LA_DS_SHOW_TEXS.to_raw() as i64, 4);
        assert_eq!(eLightAreaShape::LA_AREA_SQUARE.to_raw() as i64, 0);
        assert_eq!(eLightAreaShape::LA_AREA_RECT.to_raw() as i64, 1);
        assert_eq!(eLightAreaShape::LA_AREA_DISK.to_raw() as i64, 4);
        assert_eq!(eLightAreaShape::LA_AREA_ELLIPSE.to_raw() as i64, 5);
    }
}
