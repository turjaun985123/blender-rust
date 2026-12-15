//! Rust port of Blender's `source/blender/makesdna/DNA_shader_fx_types.h` (DNA data definitions).
//!
//! Field order and the explicit `_pad*` members mirror the C++ structs
//! exactly: DNA layout is part of the .blend file format, so these types
//! are `#[repr(C)]` and padding is preserved rather than recomputed.
//! Pointer fields stay raw pointers (non-owning, as in DNA; null by
//! default), char buffers stay fixed-size `[i8; N]` arrays, and C++
//! flag/plain enums become transparent newtypes over their DNA integer
//! type so flag combinations and values read from older files remain
//! representable. Neighbour types used by value are duplicated locally
//! (marked as such) until module wiring dedupes them; pointer-only
//! neighbours are opaque. Deprecated DNA members kept under
//! `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_shader_fx_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 251;

/// Conversion status of this file.
pub const STATUS: &str = "written";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct DRWShadingGroup {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Object {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_shader_fx_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ShaderFxMode(pub i32);
#[allow(non_upper_case_globals)]
impl ShaderFxMode {
    pub const eShaderFxMode_Realtime: Self = Self(1);
    pub const eShaderFxMode_Render: Self = Self(2);
    pub const eShaderFxMode_Editmode: Self = Self(4);
    pub const eShaderFxMode_Expanded_DEPRECATED: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ShaderFxMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ShaderFxMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ShaderFxMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ShaderFxMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ShaderFxMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ShaderFxMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ShaderFxMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ShaderFxMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ShaderFxFlag(pub i16);
#[allow(non_upper_case_globals)]
impl ShaderFxFlag {
    pub const eShaderFxFlag_OverrideLibrary_Local: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ShaderFxFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ShaderFxFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ShaderFxFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ShaderFxFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ShaderFxFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ShaderFxFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ShaderFxFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ShaderFxFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBlurShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eBlurShaderFx_Flag {
    pub const FX_BLUR_DOF_MODE: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBlurShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBlurShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBlurShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBlurShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBlurShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBlurShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBlurShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eBlurShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ColorizeShaderFxModes(pub i32);
#[allow(non_upper_case_globals)]
impl ColorizeShaderFxModes {
    pub const eShaderFxColorizeMode_GrayScale: Self = Self(0);
    pub const eShaderFxColorizeMode_Sepia: Self = Self(1);
    pub const eShaderFxColorizeMode_Duotone: Self = Self(2);
    pub const eShaderFxColorizeMode_Custom: Self = Self(3);
    pub const eShaderFxColorizeMode_Transparent: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ColorizeShaderFxModes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ColorizeShaderFxModes {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ColorizeShaderFxModes {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ColorizeShaderFxModes {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ColorizeShaderFxModes {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ColorizeShaderFxModes {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ColorizeShaderFxModes {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ColorizeShaderFxModes {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFlipShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eFlipShaderFx_Flag {
    pub const FX_FLIP_HORIZONTAL: Self = Self(1);
    pub const FX_FLIP_VERTICAL: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFlipShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFlipShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFlipShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFlipShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFlipShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFlipShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFlipShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFlipShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct GlowShaderFxModes(pub i32);
#[allow(non_upper_case_globals)]
impl GlowShaderFxModes {
    pub const eShaderFxGlowMode_Luminance: Self = Self(0);
    pub const eShaderFxGlowMode_Color: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for GlowShaderFxModes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for GlowShaderFxModes {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for GlowShaderFxModes {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for GlowShaderFxModes {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for GlowShaderFxModes {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for GlowShaderFxModes {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for GlowShaderFxModes {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for GlowShaderFxModes {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGlowShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eGlowShaderFx_Flag {
    pub const FX_GLOW_USE_ALPHA: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGlowShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGlowShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGlowShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGlowShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGlowShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGlowShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGlowShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGlowShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePixelShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl ePixelShaderFx_Flag {
    pub const FX_PIXEL_FILTER_NEAREST: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePixelShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePixelShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePixelShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePixelShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePixelShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePixelShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePixelShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePixelShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct RimShaderFxModes(pub i32);
#[allow(non_upper_case_globals)]
impl RimShaderFxModes {
    pub const eShaderFxRimMode_Normal: Self = Self(0);
    pub const eShaderFxRimMode_Overlay: Self = Self(1);
    pub const eShaderFxRimMode_Add: Self = Self(2);
    pub const eShaderFxRimMode_Subtract: Self = Self(3);
    pub const eShaderFxRimMode_Multiply: Self = Self(4);
    pub const eShaderFxRimMode_Divide: Self = Self(5);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for RimShaderFxModes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for RimShaderFxModes {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for RimShaderFxModes {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for RimShaderFxModes {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for RimShaderFxModes {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for RimShaderFxModes {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for RimShaderFxModes {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for RimShaderFxModes {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eShadowShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eShadowShaderFx_Flag {
    pub const FX_SHADOW_USE_OBJECT: Self = Self(1);
    pub const FX_SHADOW_USE_WAVE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eShadowShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eShadowShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eShadowShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eShadowShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eShadowShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eShadowShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eShadowShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eShadowShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSwirlShaderFx_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSwirlShaderFx_Flag {
    pub const FX_SWIRL_MAKE_TRANSPARENT: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSwirlShaderFx_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSwirlShaderFx_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSwirlShaderFx_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSwirlShaderFx_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSwirlShaderFx_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSwirlShaderFx_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSwirlShaderFx_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSwirlShaderFx_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ShaderFxType(pub i32);
#[allow(non_upper_case_globals)]
impl ShaderFxType {
    pub const eShaderFxType_None: Self = Self(0);
    pub const eShaderFxType_Blur: Self = Self(1);
    pub const eShaderFxType_Flip: Self = Self(2);
    pub const eShaderFxType_Light_deprecated: Self = Self(3);
    pub const eShaderFxType_Pixel: Self = Self(4);
    pub const eShaderFxType_Swirl: Self = Self(5);
    pub const eShaderFxType_Wave: Self = Self(6);
    pub const eShaderFxType_Rim: Self = Self(7);
    pub const eShaderFxType_Colorize: Self = Self(8);
    pub const eShaderFxType_Shadow: Self = Self(9);
    pub const eShaderFxType_Glow: Self = Self(10);
    pub const NUM_SHADER_FX_TYPES: Self = Self(11);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ShaderFxType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ShaderFxType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ShaderFxType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ShaderFxType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ShaderFxType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ShaderFxType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ShaderFxType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ShaderFxType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ShaderFxData {
    pub next: *mut ShaderFxData,
    pub prev: *mut ShaderFxData,
    pub r#type: ShaderFxType,
    pub mode: ShaderFxMode,
    pub _pad0: [i8; 4],
    pub flag: ShaderFxFlag,
    pub ui_expand_flag: i16,
    pub name: [i8; 64],
    pub error: *mut i8,
}
impl Default for ShaderFxData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: ShaderFxType::eShaderFxType_None,
            mode: Default::default(),
            _pad0: Default::default(),
            flag: Default::default(),
            ui_expand_flag: 0,
            name: [0; 64],
            error: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ShaderFxData_Runtime {
    pub loc: [f32; 3],
    pub _pad: [i8; 4],
    pub fx_sh: *mut DRWShadingGroup,
    pub fx_sh_b: *mut DRWShadingGroup,
    pub fx_sh_c: *mut DRWShadingGroup,
}
impl Default for ShaderFxData_Runtime {
    fn default() -> Self {
        Self {
            loc: Default::default(),
            _pad: Default::default(),
            fx_sh: core::ptr::null_mut(),
            fx_sh_b: core::ptr::null_mut(),
            fx_sh_c: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BlurShaderFxData {
    pub shaderfx: ShaderFxData,
    pub radius: [f32; 2],
    pub flag: eBlurShaderFx_Flag,
    pub samples: i32,
    pub rotation: f32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for BlurShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            radius: Default::default(),
            flag: Default::default(),
            samples: 0,
            rotation: 0.0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorizeShaderFxData {
    pub shaderfx: ShaderFxData,
    pub mode: ColorizeShaderFxModes,
    pub low_color: [f32; 4],
    pub high_color: [f32; 4],
    pub factor: f32,
    pub flag: i32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for ColorizeShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            mode: ColorizeShaderFxModes::eShaderFxColorizeMode_GrayScale,
            low_color: Default::default(),
            high_color: Default::default(),
            factor: 0.0,
            flag: 0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct FlipShaderFxData {
    pub shaderfx: ShaderFxData,
    pub flag: eFlipShaderFx_Flag,
    pub flipmode: i32,
    pub runtime: ShaderFxData_Runtime,
}
impl Default for FlipShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            flag: Default::default(),
            flipmode: 0,
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GlowShaderFxData {
    pub shaderfx: ShaderFxData,
    pub glow_color: [f32; 4],
    pub select_color: [f32; 3],
    pub threshold: f32,
    pub flag: eGlowShaderFx_Flag,
    pub mode: GlowShaderFxModes,
    pub blur: [f32; 2],
    pub samples: i32,
    pub rotation: f32,
    pub blend_mode: i32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for GlowShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            glow_color: Default::default(),
            select_color: Default::default(),
            threshold: 0.0,
            flag: Default::default(),
            mode: GlowShaderFxModes::eShaderFxGlowMode_Luminance,
            blur: Default::default(),
            samples: 0,
            rotation: 0.0,
            blend_mode: 0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PixelShaderFxData {
    pub shaderfx: ShaderFxData,
    pub size: [i32; 3],
    pub flag: ePixelShaderFx_Flag,
    pub rgba: [f32; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for PixelShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            size: Default::default(),
            flag: Default::default(),
            rgba: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RimShaderFxData {
    pub shaderfx: ShaderFxData,
    pub offset: [i32; 2],
    pub flag: i32,
    pub rim_rgb: [f32; 3],
    pub mask_rgb: [f32; 3],
    pub mode: RimShaderFxModes,
    pub blur: [i32; 2],
    pub samples: i32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for RimShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            offset: Default::default(),
            flag: 0,
            rim_rgb: Default::default(),
            mask_rgb: Default::default(),
            mode: RimShaderFxModes::eShaderFxRimMode_Normal,
            blur: Default::default(),
            samples: 0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ShadowShaderFxData {
    pub shaderfx: ShaderFxData,
    pub object: *mut Object,
    pub offset: [i32; 2],
    pub flag: eShadowShaderFx_Flag,
    pub shadow_rgba: [f32; 4],
    pub amplitude: f32,
    pub period: f32,
    pub phase: f32,
    pub orientation: i32,
    pub scale: [f32; 2],
    pub rotation: f32,
    pub blur: [i32; 2],
    pub samples: i32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for ShadowShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            object: core::ptr::null_mut(),
            offset: Default::default(),
            flag: Default::default(),
            shadow_rgba: Default::default(),
            amplitude: 0.0,
            period: 0.0,
            phase: 0.0,
            orientation: 0,
            scale: Default::default(),
            rotation: 0.0,
            blur: Default::default(),
            samples: 0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SwirlShaderFxData {
    pub shaderfx: ShaderFxData,
    pub object: *mut Object,
    pub flag: eSwirlShaderFx_Flag,
    pub radius: i32,
    pub angle: f32,
    pub transparent: i32,
    pub runtime: ShaderFxData_Runtime,
}
impl Default for SwirlShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            object: core::ptr::null_mut(),
            flag: Default::default(),
            radius: 0,
            angle: 0.0,
            transparent: 0,
            runtime: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct WaveShaderFxData {
    pub shaderfx: ShaderFxData,
    pub amplitude: f32,
    pub period: f32,
    pub phase: f32,
    pub orientation: i32,
    pub flag: i32,
    pub _pad: [i8; 4],
    pub runtime: ShaderFxData_Runtime,
}
impl Default for WaveShaderFxData {
    fn default() -> Self {
        Self {
            shaderfx: Default::default(),
            amplitude: 0.0,
            period: 0.0,
            phase: 0.0,
            orientation: 0,
            flag: 0,
            _pad: Default::default(),
            runtime: Default::default(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(ShaderFxMode::eShaderFxMode_Realtime.0, 1);
        assert_eq!(ShaderFxMode::eShaderFxMode_Expanded_DEPRECATED.0, 8);
        assert_eq!(core::mem::size_of::<ShaderFxMode>(), core::mem::size_of::<i32>());
        assert_eq!(ShaderFxFlag::eShaderFxFlag_OverrideLibrary_Local.0, 1);
        assert_eq!(core::mem::size_of::<ShaderFxFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eBlurShaderFx_Flag::FX_BLUR_DOF_MODE.0, 1);
        assert_eq!(core::mem::size_of::<eBlurShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(ColorizeShaderFxModes::eShaderFxColorizeMode_GrayScale.0, 0);
        assert_eq!(ColorizeShaderFxModes::eShaderFxColorizeMode_Transparent.0, 4);
        assert_eq!(core::mem::size_of::<ColorizeShaderFxModes>(), core::mem::size_of::<i32>());
        assert_eq!(eFlipShaderFx_Flag::FX_FLIP_HORIZONTAL.0, 1);
        assert_eq!(eFlipShaderFx_Flag::FX_FLIP_VERTICAL.0, 2);
        assert_eq!(core::mem::size_of::<eFlipShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(GlowShaderFxModes::eShaderFxGlowMode_Luminance.0, 0);
        assert_eq!(GlowShaderFxModes::eShaderFxGlowMode_Color.0, 1);
        assert_eq!(core::mem::size_of::<GlowShaderFxModes>(), core::mem::size_of::<i32>());
        assert_eq!(eGlowShaderFx_Flag::FX_GLOW_USE_ALPHA.0, 1);
        assert_eq!(core::mem::size_of::<eGlowShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(ePixelShaderFx_Flag::FX_PIXEL_FILTER_NEAREST.0, 1);
        assert_eq!(core::mem::size_of::<ePixelShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(RimShaderFxModes::eShaderFxRimMode_Normal.0, 0);
        assert_eq!(RimShaderFxModes::eShaderFxRimMode_Divide.0, 5);
        assert_eq!(core::mem::size_of::<RimShaderFxModes>(), core::mem::size_of::<i32>());
        assert_eq!(eShadowShaderFx_Flag::FX_SHADOW_USE_OBJECT.0, 1);
        assert_eq!(eShadowShaderFx_Flag::FX_SHADOW_USE_WAVE.0, 2);
        assert_eq!(core::mem::size_of::<eShadowShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSwirlShaderFx_Flag::FX_SWIRL_MAKE_TRANSPARENT.0, 1);
        assert_eq!(core::mem::size_of::<eSwirlShaderFx_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(ShaderFxType::eShaderFxType_None.0, 0);
        assert_eq!(ShaderFxType::NUM_SHADER_FX_TYPES.0, 11);
        assert_eq!(core::mem::size_of::<ShaderFxType>(), core::mem::size_of::<i32>());
        let _ = ShaderFxData::default();
        assert_eq!(ShaderFxData::default().r#type, ShaderFxType::eShaderFxType_None);
        let _ = ShaderFxData_Runtime::default();
        let _ = BlurShaderFxData::default();
        let _ = ColorizeShaderFxData::default();
        assert_eq!(ColorizeShaderFxData::default().mode, ColorizeShaderFxModes::eShaderFxColorizeMode_GrayScale);
        let _ = FlipShaderFxData::default();
        let _ = GlowShaderFxData::default();
        assert_eq!(GlowShaderFxData::default().mode, GlowShaderFxModes::eShaderFxGlowMode_Luminance);
        let _ = PixelShaderFxData::default();
        let _ = RimShaderFxData::default();
        assert_eq!(RimShaderFxData::default().mode, RimShaderFxModes::eShaderFxRimMode_Normal);
        let _ = ShadowShaderFxData::default();
        let _ = SwirlShaderFxData::default();
        let _ = WaveShaderFxData::default();
    }
}
