//! Rust port of upstream Blender DNA header `DNA_modifier_enums.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_modifier_enums.h";
pub const ORIGINAL_LINES: usize = 348;
pub const STATUS: &str = "written";

// Constants from `#define`s in the original header.
pub const MOD_SHRINKWRAP_CULL_TARGET_MASK: i32 = ((eShrinkwrap_Opts::MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE.0 | eShrinkwrap_Opts::MOD_SHRINKWRAP_CULL_TARGET_BACKFACE.0)) as i32;
pub const DT_TYPE_MAX: i32 = 30;
pub fn DT_DATATYPE_IS_VERT(_dt: eDTType) -> bool { matches!(_dt, eDTType((eDTType::DT_TYPE_MDEFORMVERT.0) as i32) | eDTType((eDTType::DT_TYPE_SKIN.0) as i32) | eDTType((eDTType::DT_TYPE_BWEIGHT_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MLOOPCOL_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_VERT.0 | eDTType::DT_TYPE_MLOOPCOL_VERT.0) as i32)) }
pub fn DT_DATATYPE_IS_EDGE(_dt: eDTType) -> bool { matches!(_dt, eDTType((eDTType::DT_TYPE_CREASE.0) as i32) | eDTType((eDTType::DT_TYPE_SHARP_EDGE.0) as i32) | eDTType((eDTType::DT_TYPE_SEAM.0) as i32) | eDTType((eDTType::DT_TYPE_BWEIGHT_EDGE.0) as i32) | eDTType((eDTType::DT_TYPE_FREESTYLE_EDGE.0) as i32)) }
pub fn DT_DATATYPE_IS_LOOP(_dt: eDTType) -> bool { matches!(_dt, eDTType((eDTType::DT_TYPE_UV.0) as i32) | eDTType((eDTType::DT_TYPE_LNOR.0) as i32) | eDTType((eDTType::DT_TYPE_MLOOPCOL_LOOP.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_LOOP.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_LOOP.0 | eDTType::DT_TYPE_MLOOPCOL_LOOP.0) as i32)) }
pub fn DT_DATATYPE_IS_FACE(_dt: eDTType) -> bool { matches!(_dt, eDTType((eDTType::DT_TYPE_UV.0) as i32) | eDTType((eDTType::DT_TYPE_SHARP_FACE.0) as i32) | eDTType((eDTType::DT_TYPE_FREESTYLE_FACE.0) as i32)) }
pub fn DT_DATATYPE_IS_MULTILAYERS(_dt: eDTType) -> bool { matches!(_dt, eDTType((eDTType::DT_TYPE_MDEFORMVERT.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MLOOPCOL_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_VERT.0 | eDTType::DT_TYPE_MLOOPCOL_VERT.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_LOOP.0) as i32) | eDTType((eDTType::DT_TYPE_MLOOPCOL_LOOP.0) as i32) | eDTType((eDTType::DT_TYPE_MPROPCOL_LOOP.0 | eDTType::DT_TYPE_MLOOPCOL_LOOP.0) as i32) | eDTType((eDTType::DT_TYPE_UV.0) as i32)) }

/// DNA enum `eArrayGpencil_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eArrayGpencil_Flag(pub i32);
impl eArrayGpencil_Flag {
    pub const GP_ARRAY_INVERT_LAYER: Self = Self(((1 << 2)) as i32);
    pub const GP_ARRAY_INVERT_PASS: Self = Self(((1 << 3)) as i32);
    pub const GP_ARRAY_INVERT_LAYERPASS: Self = Self(((1 << 5)) as i32);
    pub const GP_ARRAY_INVERT_MATERIAL: Self = Self(((1 << 6)) as i32);
    pub const GP_ARRAY_USE_OFFSET: Self = Self(((1 << 7)) as i32);
    pub const GP_ARRAY_USE_RELATIVE: Self = Self(((1 << 8)) as i32);
    pub const GP_ARRAY_USE_OB_OFFSET: Self = Self(((1 << 9)) as i32);
    pub const GP_ARRAY_UNIFORM_RANDOM_SCALE: Self = Self(((1 << 10)) as i32);
}
impl core::ops::BitOr for eArrayGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArrayGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArrayGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eArrayGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eArrayGpencil_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eArrayGpencil_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eTextureGpencil_Fit` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eTextureGpencil_Fit(pub i16);
impl eTextureGpencil_Fit {
    pub const GP_TEX_FIT_STROKE: Self = Self((0) as i16);
    pub const GP_TEX_CONSTANT_LENGTH: Self = Self((1) as i16);
}
impl core::ops::BitOr for eTextureGpencil_Fit { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTextureGpencil_Fit { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTextureGpencil_Fit { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTextureGpencil_Fit { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eTextureGpencil_Fit { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eTextureGpencil_Fit { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNoiseGpencil_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNoiseGpencil_Flag(pub i32);
impl eNoiseGpencil_Flag {
    pub const GP_NOISE_USE_RANDOM: Self = Self(((1 << 0)) as i32);
    pub const GP_NOISE_MOD_LOCATION: Self = Self(((1 << 1)) as i32);
    pub const GP_NOISE_MOD_STRENGTH: Self = Self(((1 << 2)) as i32);
    pub const GP_NOISE_MOD_THICKNESS: Self = Self(((1 << 3)) as i32);
    pub const GP_NOISE_FULL_STROKE: Self = Self(((1 << 4)) as i32);
    pub const GP_NOISE_CUSTOM_CURVE: Self = Self(((1 << 5)) as i32);
    pub const GP_NOISE_INVERT_LAYER: Self = Self(((1 << 6)) as i32);
    pub const GP_NOISE_INVERT_PASS: Self = Self(((1 << 7)) as i32);
    pub const GP_NOISE_INVERT_VGROUP: Self = Self(((1 << 8)) as i32);
    pub const GP_NOISE_MOD_UV: Self = Self(((1 << 9)) as i32);
    pub const GP_NOISE_INVERT_LAYERPASS: Self = Self(((1 << 10)) as i32);
    pub const GP_NOISE_INVERT_MATERIAL: Self = Self(((1 << 11)) as i32);
}
impl core::ops::BitOr for eNoiseGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNoiseGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNoiseGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNoiseGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNoiseGpencil_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNoiseGpencil_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNoiseRandomGpencil_Mode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNoiseRandomGpencil_Mode(pub i16);
impl eNoiseRandomGpencil_Mode {
    pub const GP_NOISE_RANDOM_STEP: Self = Self((0) as i16);
    pub const GP_NOISE_RANDOM_KEYFRAME: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNoiseRandomGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNoiseRandomGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNoiseRandomGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNoiseRandomGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNoiseRandomGpencil_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNoiseRandomGpencil_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eLengthGpencil_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eLengthGpencil_Flag(pub i32);
impl eLengthGpencil_Flag {
    pub const GP_LENGTH_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_LENGTH_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_LENGTH_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_LENGTH_INVERT_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const GP_LENGTH_USE_CURVATURE: Self = Self(((1 << 4)) as i32);
    pub const GP_LENGTH_INVERT_CURVATURE: Self = Self(((1 << 5)) as i32);
    pub const GP_LENGTH_USE_RANDOM: Self = Self(((1 << 6)) as i32);
}
impl core::ops::BitOr for eLengthGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLengthGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLengthGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLengthGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eLengthGpencil_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eLengthGpencil_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eLengthGpencil_Type` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eLengthGpencil_Type(pub i32);
impl eLengthGpencil_Type {
    pub const GP_LENGTH_RELATIVE: Self = Self((0) as i32);
    pub const GP_LENGTH_ABSOLUTE: Self = Self((1) as i32);
}
impl core::ops::BitOr for eLengthGpencil_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLengthGpencil_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLengthGpencil_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLengthGpencil_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eLengthGpencil_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eLengthGpencil_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eShrinkwrap_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eShrinkwrap_Type(pub i16);
impl eShrinkwrap_Type {
    pub const MOD_SHRINKWRAP_NEAREST_SURFACE: Self = Self((0) as i16);
    pub const MOD_SHRINKWRAP_PROJECT: Self = Self((1) as i16);
    pub const MOD_SHRINKWRAP_NEAREST_VERTEX: Self = Self((2) as i16);
    pub const MOD_SHRINKWRAP_TARGET_PROJECT: Self = Self((3) as i16);
}
impl core::ops::BitOr for eShrinkwrap_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eShrinkwrap_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eShrinkwrap_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eShrinkwrap_Mode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eShrinkwrap_Mode(pub i8);
impl eShrinkwrap_Mode {
    pub const MOD_SHRINKWRAP_ON_SURFACE: Self = Self((0) as i8);
    pub const MOD_SHRINKWRAP_INSIDE: Self = Self((1) as i8);
    pub const MOD_SHRINKWRAP_OUTSIDE: Self = Self((2) as i8);
    pub const MOD_SHRINKWRAP_OUTSIDE_SURFACE: Self = Self((3) as i8);
    pub const MOD_SHRINKWRAP_ABOVE_SURFACE: Self = Self((4) as i8);
}
impl core::ops::BitOr for eShrinkwrap_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eShrinkwrap_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eShrinkwrap_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eShrinkwrap_Opts` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eShrinkwrap_Opts(pub u8);
impl eShrinkwrap_Opts {
    pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: Self = Self(((1 << 0)) as u8);
    pub const MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR: Self = Self(((1 << 1)) as u8);
    pub const MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE: Self = Self(((1 << 3)) as u8);
    pub const MOD_SHRINKWRAP_CULL_TARGET_BACKFACE: Self = Self(((1 << 4)) as u8);
    pub const MOD_SHRINKWRAP_KEEP_ABOVE_SURFACE: Self = Self(((1 << 5)) as u8);
    pub const MOD_SHRINKWRAP_INVERT_VGROUP: Self = Self(((1 << 6)) as u8);
    pub const MOD_SHRINKWRAP_INVERT_CULL_TARGET: Self = Self(((1 << 7)) as u8);
}
impl core::ops::BitOr for eShrinkwrap_Opts { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Opts { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Opts { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_Opts { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eShrinkwrap_Opts { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eShrinkwrap_Opts { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eShrinkwrap_ProjAxis` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eShrinkwrap_ProjAxis(pub i8);
impl eShrinkwrap_ProjAxis {
    pub const MOD_SHRINKWRAP_PROJECT_OVER_NORMAL: Self = Self((0) as i8);
    pub const MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS: Self = Self(((1 << 0)) as i8);
    pub const MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS: Self = Self(((1 << 1)) as i8);
    pub const MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for eShrinkwrap_ProjAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_ProjAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_ProjAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_ProjAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eShrinkwrap_ProjAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eShrinkwrap_ProjAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eDTType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eDTType(pub i32);
impl eDTType {
    pub const DT_TYPE_MDEFORMVERT: Self = Self((1 << 0) as i32);
    pub const DT_TYPE_SKIN: Self = Self((1 << 2) as i32);
    pub const DT_TYPE_BWEIGHT_VERT: Self = Self((1 << 3) as i32);
    pub const DT_TYPE_SHARP_EDGE: Self = Self((1 << 8) as i32);
    pub const DT_TYPE_SEAM: Self = Self((1 << 9) as i32);
    pub const DT_TYPE_CREASE: Self = Self((1 << 10) as i32);
    pub const DT_TYPE_BWEIGHT_EDGE: Self = Self((1 << 11) as i32);
    pub const DT_TYPE_FREESTYLE_EDGE: Self = Self((1 << 12) as i32);
    pub const DT_TYPE_MPROPCOL_VERT: Self = Self((1 << 16) as i32);
    pub const DT_TYPE_LNOR: Self = Self((1 << 17) as i32);
    pub const DT_TYPE_UV: Self = Self((1 << 24) as i32);
    pub const DT_TYPE_SHARP_FACE: Self = Self((1 << 25) as i32);
    pub const DT_TYPE_FREESTYLE_FACE: Self = Self((1 << 26) as i32);
    pub const DT_TYPE_MLOOPCOL_VERT: Self = Self((1 << 27) as i32);
    pub const DT_TYPE_MPROPCOL_LOOP: Self = Self((1 << 28) as i32);
    pub const DT_TYPE_MLOOPCOL_LOOP: Self = Self((1 << 29) as i32);
    pub const DT_TYPE_VCOL_ALL: Self = Self(((1 << 16) | (1 << 27) | (1 << 28) | (1 << 29)) as i32);
    pub const DT_TYPE_VERT_ALL: Self = Self((eDTType::DT_TYPE_MDEFORMVERT.0 | eDTType::DT_TYPE_SKIN.0 | eDTType::DT_TYPE_BWEIGHT_VERT.0 | eDTType::DT_TYPE_MPROPCOL_VERT.0 | eDTType::DT_TYPE_MLOOPCOL_VERT.0) as i32);
    pub const DT_TYPE_EDGE_ALL: Self = Self((eDTType::DT_TYPE_SHARP_EDGE.0 | eDTType::DT_TYPE_SEAM.0 | eDTType::DT_TYPE_CREASE.0 | eDTType::DT_TYPE_BWEIGHT_EDGE.0 | eDTType::DT_TYPE_FREESTYLE_EDGE.0) as i32);
    pub const DT_TYPE_LOOP_ALL: Self = Self((eDTType::DT_TYPE_LNOR.0 | eDTType::DT_TYPE_UV.0 | eDTType::DT_TYPE_MPROPCOL_LOOP.0 | eDTType::DT_TYPE_MLOOPCOL_LOOP.0) as i32);
    pub const DT_TYPE_POLY_ALL: Self = Self((eDTType::DT_TYPE_UV.0 | eDTType::DT_TYPE_SHARP_FACE.0 | eDTType::DT_TYPE_FREESTYLE_FACE.0) as i32);
}
impl core::ops::BitOr for eDTType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDTType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDTType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDTType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eDTType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDTType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eDTMultilayerIndex` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eDTMultilayerIndex(pub i32);
impl eDTMultilayerIndex {
    pub const DT_MULTILAYER_INDEX_INVALID: Self = Self((- 1) as i32);
    pub const DT_MULTILAYER_INDEX_MDEFORMVERT: Self = Self((0) as i32);
    pub const DT_MULTILAYER_INDEX_VCOL_LOOP: Self = Self((2) as i32);
    pub const DT_MULTILAYER_INDEX_UV: Self = Self((3) as i32);
    pub const DT_MULTILAYER_INDEX_VCOL_VERT: Self = Self((4) as i32);
    pub const DT_MULTILAYER_INDEX_MAX: Self = Self((5) as i32);
}
impl core::ops::BitOr for eDTMultilayerIndex { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDTMultilayerIndex { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDTMultilayerIndex { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDTMultilayerIndex { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eDTMultilayerIndex { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDTMultilayerIndex { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eDTLayersSrc` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eDTLayersSrc(pub i32);
impl eDTLayersSrc {
    pub const DT_LAYERS_ACTIVE_SRC: Self = Self((- 1) as i32);
    pub const DT_LAYERS_ALL_SRC: Self = Self((- 2) as i32);
    pub const DT_LAYERS_VGROUP_SRC: Self = Self((1 << 8) as i32);
    pub const DT_LAYERS_VGROUP_SRC_BONE_SELECT: Self = Self((- (eDTLayersSrc::DT_LAYERS_VGROUP_SRC.0 | 1)) as i32);
    pub const DT_LAYERS_VGROUP_SRC_BONE_DEFORM: Self = Self((- (eDTLayersSrc::DT_LAYERS_VGROUP_SRC.0 | 2)) as i32);
}
impl core::ops::BitOr for eDTLayersSrc { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDTLayersSrc { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDTLayersSrc { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDTLayersSrc { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eDTLayersSrc { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDTLayersSrc { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eDTLayersDst` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eDTLayersDst(pub i32);
impl eDTLayersDst {
    pub const DT_LAYERS_ACTIVE_DST: Self = Self((- 1) as i32);
    pub const DT_LAYERS_NAME_DST: Self = Self((- 2) as i32);
    pub const DT_LAYERS_INDEX_DST: Self = Self((- 3) as i32);
}
impl core::ops::BitOr for eDTLayersDst { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDTLayersDst { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDTLayersDst { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDTLayersDst { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eDTLayersDst { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDTLayersDst { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMRemapMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMRemapMode(pub i32);
impl eMRemapMode {
    pub const MREMAP_USE_VERT: Self = Self((1 << 4) as i32);
    pub const MREMAP_USE_EDGE: Self = Self((1 << 5) as i32);
    pub const MREMAP_USE_LOOP: Self = Self((1 << 6) as i32);
    pub const MREMAP_USE_POLY: Self = Self((1 << 7) as i32);
    pub const MREMAP_USE_NEAREST: Self = Self((1 << 8) as i32);
    pub const MREMAP_USE_NORPROJ: Self = Self((1 << 9) as i32);
    pub const MREMAP_USE_INTERP: Self = Self((1 << 10) as i32);
    pub const MREMAP_USE_NORMAL: Self = Self((1 << 11) as i32);
    pub const MREMAP_MODE_VERT: Self = Self((1 << 24) as i32);
    pub const MREMAP_MODE_VERT_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_VERT.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_VERT_EDGE_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_EDGE.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_VERT_EDGEINTERP_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_EDGE.0 | eMRemapMode::MREMAP_USE_NEAREST.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_VERT_FACE_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_VERT_POLYINTERP_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_VERT_POLYINTERP_VNORPROJ: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NORPROJ.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_EDGE: Self = Self((1 << 25) as i32);
    pub const MREMAP_MODE_EDGE_VERT_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_EDGE.0 | eMRemapMode::MREMAP_USE_VERT.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_EDGE_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_EDGE.0 | eMRemapMode::MREMAP_USE_EDGE.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_EDGE_POLY_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_EDGE.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_EDGE_EDGEINTERP_VNORPROJ: Self = Self((eMRemapMode::MREMAP_MODE_EDGE.0 | eMRemapMode::MREMAP_USE_VERT.0 | eMRemapMode::MREMAP_USE_NORPROJ.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_LOOP: Self = Self((1 << 26) as i32);
    pub const MREMAP_MODE_LOOP_NEAREST_LOOPNOR: Self = Self((eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_USE_LOOP.0 | eMRemapMode::MREMAP_USE_VERT.0 | eMRemapMode::MREMAP_USE_NEAREST.0 | eMRemapMode::MREMAP_USE_NORMAL.0) as i32);
    pub const MREMAP_MODE_LOOP_NEAREST_POLYNOR: Self = Self((eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_VERT.0 | eMRemapMode::MREMAP_USE_NEAREST.0 | eMRemapMode::MREMAP_USE_NORMAL.0) as i32);
    pub const MREMAP_MODE_LOOP_POLY_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_LOOP_POLYINTERP_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_LOOP_POLYINTERP_LNORPROJ: Self = Self((eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NORPROJ.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_POLY: Self = Self((1 << 27) as i32);
    pub const MREMAP_MODE_POLY_NEAREST: Self = Self((eMRemapMode::MREMAP_MODE_POLY.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NEAREST.0) as i32);
    pub const MREMAP_MODE_POLY_NOR: Self = Self((eMRemapMode::MREMAP_MODE_POLY.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NORMAL.0) as i32);
    pub const MREMAP_MODE_POLY_POLYINTERP_PNORPROJ: Self = Self((eMRemapMode::MREMAP_MODE_POLY.0 | eMRemapMode::MREMAP_USE_POLY.0 | eMRemapMode::MREMAP_USE_NORPROJ.0 | eMRemapMode::MREMAP_USE_INTERP.0) as i32);
    pub const MREMAP_MODE_TOPOLOGY: Self = Self((eMRemapMode::MREMAP_MODE_VERT.0 | eMRemapMode::MREMAP_MODE_EDGE.0 | eMRemapMode::MREMAP_MODE_LOOP.0 | eMRemapMode::MREMAP_MODE_POLY.0) as i32);
}
impl core::ops::BitOr for eMRemapMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMRemapMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMRemapMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMRemapMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMRemapMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMRemapMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eCDTMixMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eCDTMixMode(pub i32);
impl eCDTMixMode {
    pub const CDT_MIX_NOMIX: Self = Self((- 1) as i32);
    pub const CDT_MIX_TRANSFER: Self = Self((0) as i32);
    pub const CDT_MIX_REPLACE_ABOVE_THRESHOLD: Self = Self((1) as i32);
    pub const CDT_MIX_REPLACE_BELOW_THRESHOLD: Self = Self((2) as i32);
    pub const CDT_MIX_MIX: Self = Self((16) as i32);
    pub const CDT_MIX_ADD: Self = Self((17) as i32);
    pub const CDT_MIX_SUB: Self = Self((18) as i32);
    pub const CDT_MIX_MUL: Self = Self((19) as i32);
}
impl core::ops::BitOr for eCDTMixMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCDTMixMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCDTMixMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCDTMixMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eCDTMixMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCDTMixMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eArrayGpencil_Flag::GP_ARRAY_INVERT_LAYER.0, 4 as i32);
        assert_eq!(eArrayGpencil_Flag::GP_ARRAY_INVERT_PASS.0, 8 as i32);
        assert_eq!(eArrayGpencil_Flag::GP_ARRAY_INVERT_LAYERPASS.0, 32 as i32);
        assert_eq!(eTextureGpencil_Fit::GP_TEX_FIT_STROKE.0, 0 as i16);
        assert_eq!(eTextureGpencil_Fit::GP_TEX_CONSTANT_LENGTH.0, 1 as i16);
        assert_eq!(eNoiseGpencil_Flag::GP_NOISE_USE_RANDOM.0, 1 as i32);
        assert_eq!(eNoiseGpencil_Flag::GP_NOISE_MOD_LOCATION.0, 2 as i32);
        assert_eq!(eNoiseGpencil_Flag::GP_NOISE_MOD_STRENGTH.0, 4 as i32);
        assert_eq!(eNoiseRandomGpencil_Mode::GP_NOISE_RANDOM_STEP.0, 0 as i16);
        assert_eq!(eNoiseRandomGpencil_Mode::GP_NOISE_RANDOM_KEYFRAME.0, 1 as i16);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYER.0, 1 as i32);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_PASS.0, 2 as i32);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYERPASS.0, 4 as i32);
        assert_eq!(eLengthGpencil_Type::GP_LENGTH_RELATIVE.0, 0 as i32);
        assert_eq!(eLengthGpencil_Type::GP_LENGTH_ABSOLUTE.0, 1 as i32);
        assert_eq!(eShrinkwrap_Type::MOD_SHRINKWRAP_NEAREST_SURFACE.0, 0 as i16);
        assert_eq!(eShrinkwrap_Type::MOD_SHRINKWRAP_PROJECT.0, 1 as i16);
        assert_eq!(eShrinkwrap_Type::MOD_SHRINKWRAP_NEAREST_VERTEX.0, 2 as i16);
        assert_eq!(eShrinkwrap_Mode::MOD_SHRINKWRAP_ON_SURFACE.0, 0 as i8);
        assert_eq!(eShrinkwrap_Mode::MOD_SHRINKWRAP_INSIDE.0, 1 as i8);
        assert_eq!(eShrinkwrap_Mode::MOD_SHRINKWRAP_OUTSIDE.0, 2 as i8);
        assert_eq!(eShrinkwrap_Opts::MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR.0, 1 as u8);
        assert_eq!(eShrinkwrap_Opts::MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR.0, 2 as u8);
        assert_eq!(eShrinkwrap_Opts::MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE.0, 8 as u8);
        assert_eq!(eShrinkwrap_ProjAxis::MOD_SHRINKWRAP_PROJECT_OVER_NORMAL.0, 0 as i8);
        assert_eq!(eShrinkwrap_ProjAxis::MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS.0, 1 as i8);
        assert_eq!(eShrinkwrap_ProjAxis::MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS.0, 2 as i8);
        assert_eq!(eDTType::DT_TYPE_MDEFORMVERT.0, 1 as i32);
        assert_eq!(eDTType::DT_TYPE_SKIN.0, 4 as i32);
        assert_eq!(eDTType::DT_TYPE_BWEIGHT_VERT.0, 8 as i32);
        assert_eq!(eDTMultilayerIndex::DT_MULTILAYER_INDEX_INVALID.0, -1 as i32);
        assert_eq!(eDTMultilayerIndex::DT_MULTILAYER_INDEX_MDEFORMVERT.0, 0 as i32);
        assert_eq!(eDTMultilayerIndex::DT_MULTILAYER_INDEX_VCOL_LOOP.0, 2 as i32);
        assert_eq!(eDTLayersSrc::DT_LAYERS_ACTIVE_SRC.0, -1 as i32);
        assert_eq!(eDTLayersSrc::DT_LAYERS_ALL_SRC.0, -2 as i32);
        assert_eq!(eDTLayersSrc::DT_LAYERS_VGROUP_SRC.0, 256 as i32);
        assert_eq!(eDTLayersDst::DT_LAYERS_ACTIVE_DST.0, -1 as i32);
        assert_eq!(eDTLayersDst::DT_LAYERS_NAME_DST.0, -2 as i32);
        assert_eq!(eDTLayersDst::DT_LAYERS_INDEX_DST.0, -3 as i32);
        assert_eq!(eMRemapMode::MREMAP_USE_VERT.0, 16 as i32);
        assert_eq!(eMRemapMode::MREMAP_USE_EDGE.0, 32 as i32);
        assert_eq!(eMRemapMode::MREMAP_USE_LOOP.0, 64 as i32);
        assert_eq!(eCDTMixMode::CDT_MIX_NOMIX.0, -1 as i32);
        assert_eq!(eCDTMixMode::CDT_MIX_TRANSFER.0, 0 as i32);
        assert_eq!(eCDTMixMode::CDT_MIX_REPLACE_ABOVE_THRESHOLD.0, 1 as i32);
    }
    #[test]
    fn macro_predicates() {
        assert!(DT_DATATYPE_IS_VERT(eDTType::DT_TYPE_SKIN));
        assert!(DT_DATATYPE_IS_FACE(eDTType::DT_TYPE_UV));
        assert!(!DT_DATATYPE_IS_EDGE(eDTType::DT_TYPE_UV));
    }
}
