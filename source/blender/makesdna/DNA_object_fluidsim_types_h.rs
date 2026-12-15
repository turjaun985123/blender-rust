//! Rust port of upstream Blender DNA header `DNA_object_fluidsim_types.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_object_fluidsim_types.h";
pub const ORIGINAL_LINES: usize = 142;
pub const STATUS: &str = "written";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FluidsimModifierData { pub _placeholder: [u8; 0] }

/// DNA enum `eFluidsim_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eFluidsim_Type(pub i16);
impl eFluidsim_Type {
    pub const OB_FLUIDSIM_ENABLE: Self = Self((1) as i16);
    pub const OB_FLUIDSIM_DOMAIN: Self = Self((1 << 1) as i16);
    pub const OB_FLUIDSIM_FLUID: Self = Self((1 << 2) as i16);
    pub const OB_FLUIDSIM_OBSTACLE: Self = Self((1 << 3) as i16);
    pub const OB_FLUIDSIM_INFLOW: Self = Self((1 << 4) as i16);
    pub const OB_FLUIDSIM_OUTFLOW: Self = Self((1 << 5) as i16);
    pub const OB_FLUIDSIM_PARTICLE: Self = Self((1 << 6) as i16);
    pub const OB_FLUIDSIM_CONTROL: Self = Self((1 << 7) as i16);
}
impl core::ops::BitOr for eFluidsim_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidsim_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidsim_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidsim_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eFluidsim_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFluidsim_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eFluidsim_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eFluidsim_Flag(pub i32);
impl eFluidsim_Flag {
    pub const OB_FLUIDSIM_REVERSE: Self = Self((1 << 0) as i32);
    pub const OB_FLUIDSIM_ACTIVE: Self = Self((1 << 1) as i32);
    pub const OB_FLUIDSIM_OVERRIDE_TIME: Self = Self((1 << 2) as i32);
}
impl core::ops::BitOr for eFluidsim_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidsim_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidsim_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidsim_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eFluidsim_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFluidsim_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `FluidVertexVelocity`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct FluidVertexVelocity {
    pub vel: [f32; 3],
}
impl Default for FluidVertexVelocity {
    fn default() -> Self {
        Self {
            vel: [0.0; 3],
        }
    }
}

/// DNA struct `FluidsimSettings`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct FluidsimSettings {
    pub fmd: Option<Box<FluidsimModifierData>>,
    pub threads: i32,
    pub _pad1: [u8; 4],
    pub r#type: eFluidsim_Type,
    pub show_advancedoptions: i16,
    pub resolutionxyz: i16,
    pub previewresxyz: i16,
    pub realsize: f32,
    pub guiDisplayMode: i16,
    pub renderDisplayMode: i16,
    pub viscosityValue: f32,
    pub viscosityMode: i16, // deprecated in the original, kept for file compatibility
    pub viscosityExponent: i16,
    pub grav: [f32; 3],
    pub animStart: f32,
    pub animEnd: f32,
    pub bakeStart: i32,
    pub bakeEnd: i32,
    pub frameOffset: i32,
    pub _pad2: [u8; 4],
    pub gstar: f32,
    pub maxRefine: i32,
    pub iniVelx: f32,
    pub iniVely: f32,
    pub iniVelz: f32,
    pub surfdataPath: [u8; 1024],
    pub bbStart: [f32; 3],
    pub bbSize: [f32; 3],
    pub typeFlags: i16,
    pub domainNovecgen: i8,
    pub volumeInitType: i8,
    pub partSlipValue: f32,
    pub generateTracers: i32,
    pub generateParticles: f32,
    pub surfaceSmoothing: f32,
    pub surfaceSubdivs: i32,
    pub flag: eFluidsim_Flag,
    pub particleInfSize: f32,
    pub particleInfAlpha: f32,
    pub farFieldSize: f32,
    pub meshVelocities: Option<Box<FluidVertexVelocity>>,
    pub totvert: i32,
    pub cpsTimeStart: f32,
    pub cpsTimeEnd: f32,
    pub cpsQuality: f32,
    pub attractforceStrength: f32,
    pub attractforceRadius: f32,
    pub velocityforceStrength: f32,
    pub velocityforceRadius: f32,
    pub lastgoodframe: i32,
    pub animRate: f32,
}
impl Default for FluidsimSettings {
    fn default() -> Self {
        Self {
            fmd: None,
            threads: (0) as i32,
            _pad1: [0; 4],
            r#type: eFluidsim_Type(0),
            show_advancedoptions: (0) as i16,
            resolutionxyz: (0) as i16,
            previewresxyz: (0) as i16,
            realsize: 0.0,
            guiDisplayMode: (0) as i16,
            renderDisplayMode: (0) as i16,
            viscosityValue: 0.0,
            viscosityMode: (0) as i16,
            viscosityExponent: (0) as i16,
            grav: [0.0; 3],
            animStart: 0.0,
            animEnd: 0.0,
            bakeStart: (0) as i32,
            bakeEnd: (0) as i32,
            frameOffset: (0) as i32,
            _pad2: [0; 4],
            gstar: 0.0,
            maxRefine: (0) as i32,
            iniVelx: 0.0,
            iniVely: 0.0,
            iniVelz: 0.0,
            surfdataPath: dna_char_array::<1024>(b""),
            bbStart: [0.0; 3],
            bbSize: [0.0; 3],
            typeFlags: (0) as i16,
            domainNovecgen: (0) as i8,
            volumeInitType: (0) as i8,
            partSlipValue: 0.0,
            generateTracers: (0) as i32,
            generateParticles: 0.0,
            surfaceSmoothing: 0.0,
            surfaceSubdivs: (0) as i32,
            flag: eFluidsim_Flag(0),
            particleInfSize: 0.0,
            particleInfAlpha: 0.0,
            farFieldSize: 0.0,
            meshVelocities: None,
            totvert: (0) as i32,
            cpsTimeStart: 0.0,
            cpsTimeEnd: 0.0,
            cpsQuality: 0.0,
            attractforceStrength: 0.0,
            attractforceRadius: 0.0,
            velocityforceStrength: 0.0,
            velocityforceRadius: 0.0,
            lastgoodframe: (0) as i32,
            animRate: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = FluidVertexVelocity::default();
        let _ = FluidsimSettings::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eFluidsim_Type::OB_FLUIDSIM_ENABLE.0, 1 as i16);
        assert_eq!(eFluidsim_Type::OB_FLUIDSIM_DOMAIN.0, 2 as i16);
        assert_eq!(eFluidsim_Type::OB_FLUIDSIM_FLUID.0, 4 as i16);
        assert_eq!(eFluidsim_Flag::OB_FLUIDSIM_REVERSE.0, 1 as i32);
        assert_eq!(eFluidsim_Flag::OB_FLUIDSIM_ACTIVE.0, 2 as i32);
        assert_eq!(eFluidsim_Flag::OB_FLUIDSIM_OVERRIDE_TIME.0, 4 as i32);
    }
}
