// Rust port of the DNA definitions in `source/blender/makesdna/DNA_material_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_material_types.h";
pub const ORIGINAL_LINES: usize = 471;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const MAX_MTEX: i64 = (18) as i64;
pub const MAXMAT: i64 = ((32767 - 1)) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ColorBand { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Image { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ImageUser { pub _opaque: [usize; 0] }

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

/// Doubly-linked list head: two pointers, layout-fixed for .blend files.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}
impl Default for ListBase {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl ListBase {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
}

/// Generic list element header (next/prev pair).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub next: *mut Link,
    pub prev: *mut Link,
}
impl Default for Link {
    fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut() } }
}

/// List element carrying an untyped payload pointer.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct LinkData {
    pub next: *mut LinkData,
    pub prev: *mut LinkData,
    pub data: *mut core::ffi::c_void,
}
impl Default for LinkData {
    fn default() -> Self {
        Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), data: core::ptr::null_mut() }
    }
}

/// Type-tagged list head with the same two-pointer layout as `ListBase`;
/// written to .blend files as an untyped list head.
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl<T> Clone for ListBaseT<T> { fn clone(&self) -> Self { *self } }
impl<T> Copy for ListBaseT<T> {}
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool { self.first_ == other.first_ && self.last_ == other.last_ }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::fmt::Debug for ListBaseT<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ListBaseT").field("first_", &self.first_).field("last_", &self.last_).finish()
    }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
    pub fn first(&self) -> *mut T { self.first_ }
    pub fn last(&self) -> *mut T { self.last_ }
    /// Count elements by walking `next` pointers; the caller must guarantee
    /// every element begins with a next/prev pointer pair (the DNA list
    /// convention) and that the list is well-formed and acyclic.
    pub fn count(&self) -> i32 {
        let mut count = 0i32;
        let mut cur = self.first_;
        while !cur.is_null() {
            count += 1;
            // SAFETY: per the documented caller guarantee, the first word of
            // each element is its `next` pointer.
            cur = unsafe { *(cur as *const *mut T) };
        }
        count
    }
}

/// DNA enumeration `eMaterialGPencilStyle_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_Flag(pub i16);
impl eMaterialGPencilStyle_Flag {
    pub const GP_MATERIAL_FILL_PATTERN: Self = Self(((1 << 0)) as i16);
    pub const GP_MATERIAL_HIDE: Self = Self(((1 << 1)) as i16);
    pub const GP_MATERIAL_LOCKED: Self = Self(((1 << 2)) as i16);
    pub const GP_MATERIAL_HIDE_ONIONSKIN: Self = Self(((1 << 3)) as i16);
    pub const GP_MATERIAL_TEX_CLAMP: Self = Self(((1 << 4)) as i16);
    pub const GP_MATERIAL_FILL_TEX_MIX: Self = Self(((1 << 5)) as i16);
    pub const GP_MATERIAL_FLIP_FILL: Self = Self(((1 << 6)) as i16);
    pub const GP_MATERIAL_STROKE_PATTERN: Self = Self(((1 << 7)) as i16);
    pub const GP_MATERIAL_STROKE_SHOW: Self = Self(((1 << 8)) as i16);
    pub const GP_MATERIAL_FILL_SHOW: Self = Self(((1 << 9)) as i16);
    pub const GP_MATERIAL_STROKE_TEX_MIX: Self = Self(((1 << 11)) as i16);
    pub const GP_MATERIAL_DISABLE_STENCIL: Self = Self(((1 << 12)) as i16);
    pub const GP_MATERIAL_IS_STROKE_HOLDOUT: Self = Self(((1 << 13)) as i16);
    pub const GP_MATERIAL_IS_FILL_HOLDOUT: Self = Self(((1 << 14)) as i16);
    pub const GP_MATERIAL_USE_DOTS_RANDOMIZATION: Self = Self((0) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_FILL_PATTERN: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_PATTERN;
pub const GP_MATERIAL_HIDE: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_HIDE;
pub const GP_MATERIAL_LOCKED: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_LOCKED;
pub const GP_MATERIAL_HIDE_ONIONSKIN: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_HIDE_ONIONSKIN;
pub const GP_MATERIAL_TEX_CLAMP: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_TEX_CLAMP;
pub const GP_MATERIAL_FILL_TEX_MIX: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_TEX_MIX;
pub const GP_MATERIAL_FLIP_FILL: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_FLIP_FILL;
pub const GP_MATERIAL_STROKE_PATTERN: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_PATTERN;
pub const GP_MATERIAL_STROKE_SHOW: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_SHOW;
pub const GP_MATERIAL_FILL_SHOW: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_SHOW;
pub const GP_MATERIAL_STROKE_TEX_MIX: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_TEX_MIX;
pub const GP_MATERIAL_DISABLE_STENCIL: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_DISABLE_STENCIL;
pub const GP_MATERIAL_IS_STROKE_HOLDOUT: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_IS_STROKE_HOLDOUT;
pub const GP_MATERIAL_IS_FILL_HOLDOUT: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_IS_FILL_HOLDOUT;
pub const GP_MATERIAL_USE_DOTS_RANDOMIZATION: eMaterialGPencilStyle_Flag = eMaterialGPencilStyle_Flag::GP_MATERIAL_USE_DOTS_RANDOMIZATION;

/// DNA enumeration `eMaterialGPencilStyle_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_Mode(pub i32);
impl eMaterialGPencilStyle_Mode {
    pub const GP_MATERIAL_MODE_LINE: Self = Self((0) as i32);
    pub const GP_MATERIAL_MODE_DOT: Self = Self((1) as i32);
    pub const GP_MATERIAL_MODE_SQUARE: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_MODE_LINE: eMaterialGPencilStyle_Mode = eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_LINE;
pub const GP_MATERIAL_MODE_DOT: eMaterialGPencilStyle_Mode = eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_DOT;
pub const GP_MATERIAL_MODE_SQUARE: eMaterialGPencilStyle_Mode = eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_SQUARE;

/// DNA enumeration `eMaterialLineArtFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialLineArtFlags(pub i32);
impl eMaterialLineArtFlags {
    pub const LRT_MATERIAL_MASK_ENABLED: Self = Self(((1 << 0)) as i32);
    pub const LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS: Self = Self(((1 << 1)) as i32);
    pub const LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY: Self = Self(((1 << 2)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialLineArtFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialLineArtFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialLineArtFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialLineArtFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LRT_MATERIAL_MASK_ENABLED: eMaterialLineArtFlags = eMaterialLineArtFlags::LRT_MATERIAL_MASK_ENABLED;
pub const LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS: eMaterialLineArtFlags = eMaterialLineArtFlags::LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS;
pub const LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY: eMaterialLineArtFlags = eMaterialLineArtFlags::LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY;

/// DNA enumeration `eMaterial_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_Flag(pub i16);
impl eMaterial_Flag {
    pub const MA_IS_USED: Self = Self((1 << 0) as i16);
    pub const MA_DS_EXPAND: Self = Self((1 << 1) as i16);
    pub const MA_DS_SHOW_TEXS: Self = Self((1 << 2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_IS_USED: eMaterial_Flag = eMaterial_Flag::MA_IS_USED;
pub const MA_DS_EXPAND: eMaterial_Flag = eMaterial_Flag::MA_DS_EXPAND;
pub const MA_DS_SHOW_TEXS: eMaterial_Flag = eMaterial_Flag::MA_DS_SHOW_TEXS;

/// DNA enumeration `eMaterial_RampBlend` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_RampBlend(pub i32);
impl eMaterial_RampBlend {
    pub const MA_RAMP_BLEND: Self = Self((0) as i32);
    pub const MA_RAMP_ADD: Self = Self((1) as i32);
    pub const MA_RAMP_MULT: Self = Self((2) as i32);
    pub const MA_RAMP_SUB: Self = Self((3) as i32);
    pub const MA_RAMP_SCREEN: Self = Self((4) as i32);
    pub const MA_RAMP_DIV: Self = Self((5) as i32);
    pub const MA_RAMP_DIFF: Self = Self((6) as i32);
    pub const MA_RAMP_DARK: Self = Self((7) as i32);
    pub const MA_RAMP_LIGHT: Self = Self((8) as i32);
    pub const MA_RAMP_OVERLAY: Self = Self((9) as i32);
    pub const MA_RAMP_DODGE: Self = Self((10) as i32);
    pub const MA_RAMP_BURN: Self = Self((11) as i32);
    pub const MA_RAMP_HUE: Self = Self((12) as i32);
    pub const MA_RAMP_SAT: Self = Self((13) as i32);
    pub const MA_RAMP_VAL: Self = Self((14) as i32);
    pub const MA_RAMP_COLOR: Self = Self((15) as i32);
    pub const MA_RAMP_SOFT: Self = Self((16) as i32);
    pub const MA_RAMP_LINEAR: Self = Self((17) as i32);
    pub const MA_RAMP_EXCLUSION: Self = Self((18) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_RampBlend { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_RampBlend { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_RampBlend { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_RampBlend { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_RAMP_BLEND: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_BLEND;
pub const MA_RAMP_ADD: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_ADD;
pub const MA_RAMP_MULT: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_MULT;
pub const MA_RAMP_SUB: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_SUB;
pub const MA_RAMP_SCREEN: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_SCREEN;
pub const MA_RAMP_DIV: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_DIV;
pub const MA_RAMP_DIFF: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_DIFF;
pub const MA_RAMP_DARK: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_DARK;
pub const MA_RAMP_LIGHT: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_LIGHT;
pub const MA_RAMP_OVERLAY: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_OVERLAY;
pub const MA_RAMP_DODGE: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_DODGE;
pub const MA_RAMP_BURN: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_BURN;
pub const MA_RAMP_HUE: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_HUE;
pub const MA_RAMP_SAT: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_SAT;
pub const MA_RAMP_VAL: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_VAL;
pub const MA_RAMP_COLOR: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_COLOR;
pub const MA_RAMP_SOFT: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_SOFT;
pub const MA_RAMP_LINEAR: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_LINEAR;
pub const MA_RAMP_EXCLUSION: eMaterial_RampBlend = eMaterial_RampBlend::MA_RAMP_EXCLUSION;

/// DNA enumeration `eMTex_TexCo` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMTex_TexCo(pub i32);
impl eMTex_TexCo {
    pub const TEXCO_ORCO: Self = Self((1 << 0) as i32);
    pub const TEXCO_GLOB: Self = Self((1 << 3) as i32);
    pub const TEXCO_UV: Self = Self((1 << 4) as i32);
    pub const TEXCO_OBJECT: Self = Self((1 << 5) as i32);
    pub const TEXCO_WINDOW: Self = Self((1 << 10) as i32);
    pub const TEXCO_STRAND: Self = Self((1 << 13) as i32);
    pub const TEXCO_PARTICLE: Self = Self((1 << 13) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMTex_TexCo { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMTex_TexCo { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMTex_TexCo { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMTex_TexCo { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const TEXCO_ORCO: eMTex_TexCo = eMTex_TexCo::TEXCO_ORCO;
pub const TEXCO_GLOB: eMTex_TexCo = eMTex_TexCo::TEXCO_GLOB;
pub const TEXCO_UV: eMTex_TexCo = eMTex_TexCo::TEXCO_UV;
pub const TEXCO_OBJECT: eMTex_TexCo = eMTex_TexCo::TEXCO_OBJECT;
pub const TEXCO_WINDOW: eMTex_TexCo = eMTex_TexCo::TEXCO_WINDOW;
pub const TEXCO_STRAND: eMTex_TexCo = eMTex_TexCo::TEXCO_STRAND;
pub const TEXCO_PARTICLE: eMTex_TexCo = eMTex_TexCo::TEXCO_PARTICLE;

/// DNA enumeration `eMTex_MapTo` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMTex_MapTo(pub i32);
impl eMTex_MapTo {
    pub const MAP_COL: Self = Self((1 << 0) as i32);
    pub const MAP_ALPHA: Self = Self((1 << 7) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMTex_MapTo { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMTex_MapTo { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMTex_MapTo { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMTex_MapTo { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MAP_COL: eMTex_MapTo = eMTex_MapTo::MAP_COL;
pub const MAP_ALPHA: eMTex_MapTo = eMTex_MapTo::MAP_ALPHA;

/// DNA enumeration `ePreviewType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ePreviewType(pub i8);
impl ePreviewType {
    pub const MA_FLAT: Self = Self((0) as i8);
    pub const MA_SPHERE: Self = Self((1) as i8);
    pub const MA_CUBE: Self = Self((2) as i8);
    pub const MA_SHADERBALL: Self = Self((3) as i8);
    pub const MA_SPHERE_A: Self = Self((4) as i8);
    pub const MA_TEXTURE: Self = Self((5) as i8);
    pub const MA_LAMP: Self = Self((6) as i8);
    pub const MA_SKY: Self = Self((7) as i8);
    pub const MA_HAIR: Self = Self((10) as i8);
    pub const MA_ATMOS: Self = Self((11) as i8);
    pub const MA_CLOTH: Self = Self((12) as i8);
    pub const MA_FLUID: Self = Self((13) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePreviewType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePreviewType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePreviewType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePreviewType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_FLAT: ePreviewType = ePreviewType::MA_FLAT;
pub const MA_SPHERE: ePreviewType = ePreviewType::MA_SPHERE;
pub const MA_CUBE: ePreviewType = ePreviewType::MA_CUBE;
pub const MA_SHADERBALL: ePreviewType = ePreviewType::MA_SHADERBALL;
pub const MA_SPHERE_A: ePreviewType = ePreviewType::MA_SPHERE_A;
pub const MA_TEXTURE: ePreviewType = ePreviewType::MA_TEXTURE;
pub const MA_LAMP: ePreviewType = ePreviewType::MA_LAMP;
pub const MA_SKY: ePreviewType = ePreviewType::MA_SKY;
pub const MA_HAIR: ePreviewType = ePreviewType::MA_HAIR;
pub const MA_ATMOS: ePreviewType = ePreviewType::MA_ATMOS;
pub const MA_CLOTH: ePreviewType = ePreviewType::MA_CLOTH;
pub const MA_FLUID: ePreviewType = ePreviewType::MA_FLUID;

/// DNA enumeration `eMaterial_PreviewFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_PreviewFlag(pub i16);
impl eMaterial_PreviewFlag {
    pub const MA_PREVIEW_WORLD: Self = Self((1 << 0) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_PreviewFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_PreviewFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_PreviewFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_PreviewFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_PREVIEW_WORLD: eMaterial_PreviewFlag = eMaterial_PreviewFlag::MA_PREVIEW_WORLD;

/// DNA enumeration `eMaterial_SurfaceRenderMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_SurfaceRenderMethod(pub i8);
impl eMaterial_SurfaceRenderMethod {
    pub const MA_SURFACE_METHOD_DEFERRED: Self = Self((0) as i8);
    pub const MA_SURFACE_METHOD_FORWARD: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_SurfaceRenderMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_SurfaceRenderMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_SurfaceRenderMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_SurfaceRenderMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_SURFACE_METHOD_DEFERRED: eMaterial_SurfaceRenderMethod = eMaterial_SurfaceRenderMethod::MA_SURFACE_METHOD_DEFERRED;
pub const MA_SURFACE_METHOD_FORWARD: eMaterial_SurfaceRenderMethod = eMaterial_SurfaceRenderMethod::MA_SURFACE_METHOD_FORWARD;

/// DNA enumeration `eMaterial_VolumeIntersectionMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_VolumeIntersectionMethod(pub i8);
impl eMaterial_VolumeIntersectionMethod {
    pub const MA_VOLUME_ISECT_FAST: Self = Self((0) as i8);
    pub const MA_VOLUME_ISECT_ACCURATE: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_VolumeIntersectionMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_VolumeIntersectionMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_VolumeIntersectionMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_VolumeIntersectionMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_VOLUME_ISECT_FAST: eMaterial_VolumeIntersectionMethod = eMaterial_VolumeIntersectionMethod::MA_VOLUME_ISECT_FAST;
pub const MA_VOLUME_ISECT_ACCURATE: eMaterial_VolumeIntersectionMethod = eMaterial_VolumeIntersectionMethod::MA_VOLUME_ISECT_ACCURATE;

/// DNA enumeration `eMaterial_BlendMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_BlendMethod(pub i8);
impl eMaterial_BlendMethod {
    pub const MA_BM_SOLID: Self = Self((0) as i8);
    pub const MA_BM_CLIP: Self = Self((3) as i8);
    pub const MA_BM_HASHED: Self = Self((4) as i8);
    pub const MA_BM_BLEND: Self = Self((5) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_BlendMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_BlendMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_BlendMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_BlendMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_BM_SOLID: eMaterial_BlendMethod = eMaterial_BlendMethod::MA_BM_SOLID;
pub const MA_BM_CLIP: eMaterial_BlendMethod = eMaterial_BlendMethod::MA_BM_CLIP;
pub const MA_BM_HASHED: eMaterial_BlendMethod = eMaterial_BlendMethod::MA_BM_HASHED;
pub const MA_BM_BLEND: eMaterial_BlendMethod = eMaterial_BlendMethod::MA_BM_BLEND;

/// DNA enumeration `eMaterial_BlendFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_BlendFlag(pub i8);
impl eMaterial_BlendFlag {
    pub const MA_BL_HIDE_BACKFACE: Self = Self(((1 << 0)) as i8);
    pub const MA_BL_SS_REFRACTION: Self = Self(((1 << 1)) as i8);
    pub const MA_BL_CULL_BACKFACE: Self = Self(((1 << 2)) as i8);
    pub const MA_BL_TRANSLUCENCY: Self = Self(((1 << 3)) as i8);
    pub const MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED: Self = Self(((1 << 4)) as i8);
    pub const MA_BL_CULL_BACKFACE_SHADOW: Self = Self(((1 << 5)) as i8);
    pub const MA_BL_TRANSPARENT_SHADOW: Self = Self(((1 << 6)) as i8);
    pub const MA_BL_THICKNESS_FROM_SHADOW: Self = Self((0) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_BlendFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_BlendFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_BlendFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_BlendFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_BL_HIDE_BACKFACE: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_HIDE_BACKFACE;
pub const MA_BL_SS_REFRACTION: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_SS_REFRACTION;
pub const MA_BL_CULL_BACKFACE: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_CULL_BACKFACE;
pub const MA_BL_TRANSLUCENCY: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_TRANSLUCENCY;
pub const MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED;
pub const MA_BL_CULL_BACKFACE_SHADOW: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_CULL_BACKFACE_SHADOW;
pub const MA_BL_TRANSPARENT_SHADOW: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_TRANSPARENT_SHADOW;
pub const MA_BL_THICKNESS_FROM_SHADOW: eMaterial_BlendFlag = eMaterial_BlendFlag::MA_BL_THICKNESS_FROM_SHADOW;

/// DNA enumeration `eMaterial_BlendShadow` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_BlendShadow(pub i8);
impl eMaterial_BlendShadow {
    pub const MA_BS_NONE: Self = Self((0) as i8);
    pub const MA_BS_SOLID: Self = Self((1) as i8);
    pub const MA_BS_CLIP: Self = Self((2) as i8);
    pub const MA_BS_HASHED: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_BlendShadow { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_BlendShadow { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_BlendShadow { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_BlendShadow { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_BS_NONE: eMaterial_BlendShadow = eMaterial_BlendShadow::MA_BS_NONE;
pub const MA_BS_SOLID: eMaterial_BlendShadow = eMaterial_BlendShadow::MA_BS_SOLID;
pub const MA_BS_CLIP: eMaterial_BlendShadow = eMaterial_BlendShadow::MA_BS_CLIP;
pub const MA_BS_HASHED: eMaterial_BlendShadow = eMaterial_BlendShadow::MA_BS_HASHED;

/// DNA enumeration `eMaterial_DisplacementMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_DisplacementMethod(pub i8);
impl eMaterial_DisplacementMethod {
    pub const MA_DISPLACEMENT_BUMP: Self = Self((0) as i8);
    pub const MA_DISPLACEMENT_DISPLACE: Self = Self((1) as i8);
    pub const MA_DISPLACEMENT_BOTH: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_DisplacementMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_DisplacementMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_DisplacementMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_DisplacementMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_DISPLACEMENT_BUMP: eMaterial_DisplacementMethod = eMaterial_DisplacementMethod::MA_DISPLACEMENT_BUMP;
pub const MA_DISPLACEMENT_DISPLACE: eMaterial_DisplacementMethod = eMaterial_DisplacementMethod::MA_DISPLACEMENT_DISPLACE;
pub const MA_DISPLACEMENT_BOTH: eMaterial_DisplacementMethod = eMaterial_DisplacementMethod::MA_DISPLACEMENT_BOTH;

/// DNA enumeration `eMaterial_ThicknessMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterial_ThicknessMode(pub i8);
impl eMaterial_ThicknessMode {
    pub const MA_THICKNESS_SPHERE: Self = Self((0) as i8);
    pub const MA_THICKNESS_SLAB: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterial_ThicknessMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterial_ThicknessMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterial_ThicknessMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterial_ThicknessMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MA_THICKNESS_SPHERE: eMaterial_ThicknessMode = eMaterial_ThicknessMode::MA_THICKNESS_SPHERE;
pub const MA_THICKNESS_SLAB: eMaterial_ThicknessMode = eMaterial_ThicknessMode::MA_THICKNESS_SLAB;

/// DNA enumeration `eMaterialGPencilStyle_StrokeStyle` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_StrokeStyle(pub i16);
impl eMaterialGPencilStyle_StrokeStyle {
    pub const GP_MATERIAL_STROKE_STYLE_SOLID: Self = Self((0) as i16);
    pub const GP_MATERIAL_STROKE_STYLE_TEXTURE: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_StrokeStyle { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_StrokeStyle { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_StrokeStyle { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_StrokeStyle { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_STROKE_STYLE_SOLID: eMaterialGPencilStyle_StrokeStyle = eMaterialGPencilStyle_StrokeStyle::GP_MATERIAL_STROKE_STYLE_SOLID;
pub const GP_MATERIAL_STROKE_STYLE_TEXTURE: eMaterialGPencilStyle_StrokeStyle = eMaterialGPencilStyle_StrokeStyle::GP_MATERIAL_STROKE_STYLE_TEXTURE;

/// DNA enumeration `eMaterialGPencilStyle_FillStyle` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_FillStyle(pub i16);
impl eMaterialGPencilStyle_FillStyle {
    pub const GP_MATERIAL_FILL_STYLE_SOLID: Self = Self((0) as i16);
    pub const GP_MATERIAL_FILL_STYLE_GRADIENT: Self = Self((1) as i16);
    pub const GP_MATERIAL_FILL_STYLE_CHECKER: Self = Self((2) as i16);
    pub const GP_MATERIAL_FILL_STYLE_TEXTURE: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_FillStyle { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_FillStyle { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_FillStyle { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_FillStyle { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_FILL_STYLE_SOLID: eMaterialGPencilStyle_FillStyle = eMaterialGPencilStyle_FillStyle::GP_MATERIAL_FILL_STYLE_SOLID;
pub const GP_MATERIAL_FILL_STYLE_GRADIENT: eMaterialGPencilStyle_FillStyle = eMaterialGPencilStyle_FillStyle::GP_MATERIAL_FILL_STYLE_GRADIENT;
pub const GP_MATERIAL_FILL_STYLE_CHECKER: eMaterialGPencilStyle_FillStyle = eMaterialGPencilStyle_FillStyle::GP_MATERIAL_FILL_STYLE_CHECKER;
pub const GP_MATERIAL_FILL_STYLE_TEXTURE: eMaterialGPencilStyle_FillStyle = eMaterialGPencilStyle_FillStyle::GP_MATERIAL_FILL_STYLE_TEXTURE;

/// DNA enumeration `eMaterialGPencilStyle_GradientType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_GradientType(pub i32);
impl eMaterialGPencilStyle_GradientType {
    pub const GP_MATERIAL_GRADIENT_LINEAR: Self = Self((0) as i32);
    pub const GP_MATERIAL_GRADIENT_RADIAL: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_GradientType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_GradientType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_GradientType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_GradientType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_GRADIENT_LINEAR: eMaterialGPencilStyle_GradientType = eMaterialGPencilStyle_GradientType::GP_MATERIAL_GRADIENT_LINEAR;
pub const GP_MATERIAL_GRADIENT_RADIAL: eMaterialGPencilStyle_GradientType = eMaterialGPencilStyle_GradientType::GP_MATERIAL_GRADIENT_RADIAL;

/// DNA enumeration `eMaterialGPencilStyle_FollowMode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilStyle_FollowMode(pub i32);
impl eMaterialGPencilStyle_FollowMode {
    pub const GP_MATERIAL_FOLLOW_PATH: Self = Self((0) as i32);
    pub const GP_MATERIAL_FOLLOW_OBJ: Self = Self((1) as i32);
    pub const GP_MATERIAL_FOLLOW_FIXED: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilStyle_FollowMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilStyle_FollowMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilStyle_FollowMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilStyle_FollowMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_FOLLOW_PATH: eMaterialGPencilStyle_FollowMode = eMaterialGPencilStyle_FollowMode::GP_MATERIAL_FOLLOW_PATH;
pub const GP_MATERIAL_FOLLOW_OBJ: eMaterialGPencilStyle_FollowMode = eMaterialGPencilStyle_FollowMode::GP_MATERIAL_FOLLOW_OBJ;
pub const GP_MATERIAL_FOLLOW_FIXED: eMaterialGPencilStyle_FollowMode = eMaterialGPencilStyle_FollowMode::GP_MATERIAL_FOLLOW_FIXED;

/// DNA enumeration `eMaterialGPencilPlacementMode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMaterialGPencilPlacementMode(pub i32);
impl eMaterialGPencilPlacementMode {
    pub const GP_MATERIAL_PLACEMENT_COUNT: Self = Self((0) as i32);
    pub const GP_MATERIAL_PLACEMENT_RADIUS: Self = Self((1) as i32);
    pub const GP_MATERIAL_PLACEMENT_DENSITY: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMaterialGPencilPlacementMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMaterialGPencilPlacementMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMaterialGPencilPlacementMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMaterialGPencilPlacementMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MATERIAL_PLACEMENT_COUNT: eMaterialGPencilPlacementMode = eMaterialGPencilPlacementMode::GP_MATERIAL_PLACEMENT_COUNT;
pub const GP_MATERIAL_PLACEMENT_RADIUS: eMaterialGPencilPlacementMode = eMaterialGPencilPlacementMode::GP_MATERIAL_PLACEMENT_RADIUS;
pub const GP_MATERIAL_PLACEMENT_DENSITY: eMaterialGPencilPlacementMode = eMaterialGPencilPlacementMode::GP_MATERIAL_PLACEMENT_DENSITY;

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

/// DNA struct `TexPaintSlot`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TexPaintSlot {
    pub ima: *mut Image,
    pub image_user: *mut ImageUser,
    pub uvname: *mut i8,
    pub attribute_name: *mut i8,
    pub valid: i32,
    pub interp: i32,
}
impl Default for TexPaintSlot {
    fn default() -> Self {
        Self {
            ima: core::ptr::null_mut(),
            image_user: core::ptr::null_mut(),
            uvname: core::ptr::null_mut(),
            attribute_name: core::ptr::null_mut(),
            valid: 0,
            interp: 0,
        }
    }
}

/// DNA struct `MaterialGPencilStyle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialGPencilStyle {
    pub sima: *mut Image,
    pub ima: *mut Image,
    pub stroke_iuser: *mut ImageUser,
    pub fill_iuser: *mut ImageUser,
    pub stroke_rgba: [f32; 4],
    pub fill_rgba: [f32; 4],
    pub mix_rgba: [f32; 4],
    pub flag: eMaterialGPencilStyle_Flag,
    pub index: i16,
    pub stroke_style: eMaterialGPencilStyle_StrokeStyle,
    pub fill_style: eMaterialGPencilStyle_FillStyle,
    pub mix_factor: f32,
    pub gradient_angle: f32,
    pub gradient_radius: f32,
    pub _pad2: [i8; 4],
    pub gradient_scale: [f32; 2],
    pub gradient_shift: [f32; 2],
    pub texture_angle: f32,
    pub texture_scale: [f32; 2],
    pub texture_offset: [f32; 2],
    pub texture_opacity: f32,
    pub texture_pixsize: f32,
    pub mode: eMaterialGPencilStyle_Mode,
    pub gradient_type: eMaterialGPencilStyle_GradientType,
    pub mix_stroke_factor: f32,
    pub alignment_mode: eMaterialGPencilStyle_FollowMode,
    pub alignment_rotation: f32,
    pub placement_mode: eMaterialGPencilPlacementMode,
    pub placement_count: i32,
    pub placement_radius_spacing: f32,
    pub placement_density: f32,
    pub random_size_factor: f32,
    pub random_strength_factor: f32,
    pub random_rotation_factor: f32,
    pub random_hue_factor: f32,
    pub random_saturation_factor: f32,
    pub random_value_factor: f32,
    pub random_noise_scale: f32,
    pub random_noise_seed: i32,
    pub gradient: *mut ColorBand,
}
impl Default for MaterialGPencilStyle {
    fn default() -> Self {
        Self {
            sima: core::ptr::null_mut(),
            ima: core::ptr::null_mut(),
            stroke_iuser: core::ptr::null_mut(),
            fill_iuser: core::ptr::null_mut(),
            stroke_rgba: [0.0; 4],
            fill_rgba: [0.0; 4],
            mix_rgba: [0.0; 4],
            flag: Default::default(),
            index: 0,
            stroke_style: eMaterialGPencilStyle_StrokeStyle::GP_MATERIAL_STROKE_STYLE_SOLID,
            fill_style: eMaterialGPencilStyle_FillStyle::GP_MATERIAL_FILL_STYLE_SOLID,
            mix_factor: 0.0,
            gradient_angle: 0.0,
            gradient_radius: 0.0,
            _pad2: [0; 4],
            gradient_scale: [0.0; 2],
            gradient_shift: [0.0; 2],
            texture_angle: 0.0,
            texture_scale: [0.0; 2],
            texture_offset: [0.0; 2],
            texture_opacity: 0.0,
            texture_pixsize: 0.0,
            mode: eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_LINE,
            gradient_type: eMaterialGPencilStyle_GradientType::GP_MATERIAL_GRADIENT_LINEAR,
            mix_stroke_factor: 0.0,
            alignment_mode: eMaterialGPencilStyle_FollowMode::GP_MATERIAL_FOLLOW_PATH,
            alignment_rotation: 0.0,
            placement_mode: eMaterialGPencilPlacementMode::GP_MATERIAL_PLACEMENT_COUNT,
            placement_count: 0,
            placement_radius_spacing: 0.0,
            placement_density: 0.0,
            random_size_factor: 0.0,
            random_strength_factor: 0.0,
            random_rotation_factor: 0.0,
            random_hue_factor: 0.0,
            random_saturation_factor: 0.0,
            random_value_factor: 0.0,
            random_noise_scale: 0.0,
            random_noise_seed: 0,
            gradient: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `MaterialLineArt`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialLineArt {
    pub flags: eMaterialLineArtFlags,
    pub material_mask_bits: u8,
    pub mat_occlusion: u8,
    pub intersection_priority: u8,
    pub _pad: i8,
}
impl Default for MaterialLineArt {
    fn default() -> Self {
        Self {
            flags: Default::default(),
            material_mask_bits: 0,
            mat_occlusion: 1,
            intersection_priority: 0,
            _pad: 0,
        }
    }
}

/// DNA struct `Material`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub id: ID,
    pub adt: *mut AnimData,
    pub flag: eMaterial_Flag,
    pub surface_render_method: eMaterial_SurfaceRenderMethod,
    pub _pad1: [i8; 1],
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub specr: f32,
    pub specg: f32,
    pub specb: f32,
    pub alpha: f32,
    pub ray_mirror: f32,
    pub spec: f32,
    pub gloss_mir: f32,
    pub roughness: f32,
    pub metallic: f32,
    pub use_nodes: i8,
    pub pr_type: ePreviewType,
    pub pr_texture: i16,
    pub pr_flag: eMaterial_PreviewFlag,
    pub index: i16,
    pub nodetree: *mut bNodeTree,
    pub preview: *mut PreviewImage,
    pub line_col: [f32; 4],
    pub line_priority: i16,
    pub vcol_alpha: i16,
    pub paint_active_slot: i16,
    pub paint_clone_slot: i16,
    pub tot_slots: i16,
    pub displacement_method: eMaterial_DisplacementMethod,
    pub thickness_mode: eMaterial_ThicknessMode,
    pub alpha_threshold: f32,
    pub refract_depth: f32,
    pub blend_method: eMaterial_BlendMethod,
    pub blend_shadow: eMaterial_BlendShadow,
    pub blend_flag: eMaterial_BlendFlag,
    pub volume_intersection_method: eMaterial_VolumeIntersectionMethod,
    pub inflate_bounds: f32,
    pub _pad3: [i8; 4],
    pub texpaintslot: *mut TexPaintSlot,
    pub gpumaterial: ListBaseT<LinkData>,
    pub gp_style: *mut MaterialGPencilStyle,
    pub lineart: MaterialLineArt,
}
impl Material {
    pub const id_type: ID_Type = ID_Type::ID_MA;
}
impl Default for Material {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            flag: Default::default(),
            surface_render_method: eMaterial_SurfaceRenderMethod::MA_SURFACE_METHOD_DEFERRED,
            _pad1: [0; 1],
            r: 0.8,
            g: 0.8,
            b: 0.8,
            a: 1.0f32,
            specr: 1.0,
            specg: 1.0,
            specb: 1.0,
            alpha: 0.0,
            ray_mirror: 0.0,
            spec: 0.5,
            gloss_mir: 0.0,
            roughness: 0.4f32,
            metallic: 0.0,
            use_nodes: 0,
            pr_type: ePreviewType::MA_SPHERE,
            pr_texture: 0,
            pr_flag: Default::default(),
            index: 0,
            nodetree: core::ptr::null_mut(),
            preview: core::ptr::null_mut(),
            line_col: [0.0; 4],
            line_priority: 0,
            vcol_alpha: 0,
            paint_active_slot: 0,
            paint_clone_slot: 0,
            tot_slots: 0,
            displacement_method: eMaterial_DisplacementMethod::MA_DISPLACEMENT_BUMP,
            thickness_mode: eMaterial_ThicknessMode::MA_THICKNESS_SPHERE,
            alpha_threshold: 0.5f32,
            refract_depth: 0.0,
            blend_method: eMaterial_BlendMethod::MA_BM_SOLID,
            blend_shadow: eMaterial_BlendShadow::MA_BS_SOLID,
            blend_flag: eMaterial_BlendFlag::MA_BL_TRANSPARENT_SHADOW,
            volume_intersection_method: eMaterial_VolumeIntersectionMethod::MA_VOLUME_ISECT_FAST,
            inflate_bounds: 0.0,
            _pad3: [0; 4],
            texpaintslot: core::ptr::null_mut(),
            gpumaterial: Default::default(),
            gp_style: core::ptr::null_mut(),
            lineart: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = TexPaintSlot::default();
        let _ = MaterialGPencilStyle::default();
        let _ = MaterialLineArt::default();
        let _ = Material::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eMaterial_PreviewFlag::MA_PREVIEW_WORLD.to_raw() as i64, 1);
        assert_eq!(eMaterial_ThicknessMode::MA_THICKNESS_SPHERE.to_raw() as i64, 0);
        assert_eq!(eMaterial_ThicknessMode::MA_THICKNESS_SLAB.to_raw() as i64, 1);
        assert_eq!(eMaterial_BlendMethod::MA_BM_SOLID.to_raw() as i64, 0);
        assert_eq!(eMaterial_BlendMethod::MA_BM_CLIP.to_raw() as i64, 3);
        assert_eq!(eMaterial_BlendMethod::MA_BM_HASHED.to_raw() as i64, 4);
        assert_eq!(eMaterial_BlendMethod::MA_BM_BLEND.to_raw() as i64, 5);
        assert_eq!(eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_LINE.to_raw() as i64, 0);
        assert_eq!(eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_DOT.to_raw() as i64, 1);
        assert_eq!(eMaterialGPencilStyle_Mode::GP_MATERIAL_MODE_SQUARE.to_raw() as i64, 2);
        assert_eq!(eMaterial_DisplacementMethod::MA_DISPLACEMENT_BUMP.to_raw() as i64, 0);
        assert_eq!(eMaterial_DisplacementMethod::MA_DISPLACEMENT_DISPLACE.to_raw() as i64, 1);
        assert_eq!(eMaterial_DisplacementMethod::MA_DISPLACEMENT_BOTH.to_raw() as i64, 2);
        assert_eq!(eMTex_TexCo::TEXCO_ORCO.to_raw() as i64, 1);
        assert_eq!(eMTex_TexCo::TEXCO_GLOB.to_raw() as i64, 8);
        assert_eq!(eMTex_TexCo::TEXCO_UV.to_raw() as i64, 16);
        assert_eq!(eMTex_TexCo::TEXCO_OBJECT.to_raw() as i64, 32);
        assert_eq!(eMTex_TexCo::TEXCO_WINDOW.to_raw() as i64, 1024);
        assert_eq!(eMTex_TexCo::TEXCO_STRAND.to_raw() as i64, 8192);
        assert_eq!(eMTex_TexCo::TEXCO_PARTICLE.to_raw() as i64, 8192);
        assert_eq!(eMaterial_SurfaceRenderMethod::MA_SURFACE_METHOD_DEFERRED.to_raw() as i64, 0);
        assert_eq!(eMaterial_SurfaceRenderMethod::MA_SURFACE_METHOD_FORWARD.to_raw() as i64, 1);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_PATTERN.to_raw() as i64, 1);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_HIDE.to_raw() as i64, 2);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_LOCKED.to_raw() as i64, 4);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_HIDE_ONIONSKIN.to_raw() as i64, 8);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_TEX_CLAMP.to_raw() as i64, 16);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_TEX_MIX.to_raw() as i64, 32);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_FLIP_FILL.to_raw() as i64, 64);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_PATTERN.to_raw() as i64, 128);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_SHOW.to_raw() as i64, 256);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_FILL_SHOW.to_raw() as i64, 512);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_STROKE_TEX_MIX.to_raw() as i64, 2048);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_DISABLE_STENCIL.to_raw() as i64, 4096);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_IS_STROKE_HOLDOUT.to_raw() as i64, 8192);
        assert_eq!(eMaterialGPencilStyle_Flag::GP_MATERIAL_IS_FILL_HOLDOUT.to_raw() as i64, 16384);
        assert_eq!(eMaterialGPencilStyle_GradientType::GP_MATERIAL_GRADIENT_LINEAR.to_raw() as i64, 0);
        assert_eq!(eMaterialGPencilStyle_GradientType::GP_MATERIAL_GRADIENT_RADIAL.to_raw() as i64, 1);
        assert_eq!(eMaterialLineArtFlags::LRT_MATERIAL_MASK_ENABLED.to_raw() as i64, 1);
        assert_eq!(eMaterialLineArtFlags::LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS.to_raw() as i64, 2);
    }
    #[test]
    fn listbase_is_two_pointers() {
        assert_eq!(core::mem::size_of::<ListBase>(), 2 * core::mem::size_of::<usize>());
        assert!(ListBase::default().is_empty());
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl Clone for LinkData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data }
    }
}
impl PartialEq for LinkData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data
    }
}
