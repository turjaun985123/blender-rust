// Rust port of the DNA definitions in `source/blender/makesdna/DNA_linestyle_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_linestyle_types.h";
pub const ORIGINAL_LINES: usize = 699;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const MAX_MTEX: i64 = (18) as i64;
pub const TEXCO_STROKE: i64 = (16) as i64;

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
pub struct CurveMapping { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MTex { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eLineStyleModifier_Type` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleModifier_Type(pub i32);
impl eLineStyleModifier_Type {
    pub const LS_MODIFIER_ALONG_STROKE: Self = Self((1) as i32);
    pub const LS_MODIFIER_DISTANCE_FROM_CAMERA: Self = Self((2) as i32);
    pub const LS_MODIFIER_DISTANCE_FROM_OBJECT: Self = Self((3) as i32);
    pub const LS_MODIFIER_MATERIAL: Self = Self((4) as i32);
    pub const LS_MODIFIER_SAMPLING: Self = Self((5) as i32);
    pub const LS_MODIFIER_BEZIER_CURVE: Self = Self((6) as i32);
    pub const LS_MODIFIER_SINUS_DISPLACEMENT: Self = Self((7) as i32);
    pub const LS_MODIFIER_SPATIAL_NOISE: Self = Self((8) as i32);
    pub const LS_MODIFIER_PERLIN_NOISE_1D: Self = Self((9) as i32);
    pub const LS_MODIFIER_PERLIN_NOISE_2D: Self = Self((10) as i32);
    pub const LS_MODIFIER_BACKBONE_STRETCHER: Self = Self((11) as i32);
    pub const LS_MODIFIER_TIP_REMOVER: Self = Self((12) as i32);
    pub const LS_MODIFIER_CALLIGRAPHY: Self = Self((13) as i32);
    pub const LS_MODIFIER_POLYGONIZATION: Self = Self((14) as i32);
    pub const LS_MODIFIER_GUIDING_LINES: Self = Self((15) as i32);
    pub const LS_MODIFIER_BLUEPRINT: Self = Self((16) as i32);
    pub const LS_MODIFIER_2D_OFFSET: Self = Self((17) as i32);
    pub const LS_MODIFIER_2D_TRANSFORM: Self = Self((18) as i32);
    pub const LS_MODIFIER_TANGENT: Self = Self((19) as i32);
    pub const LS_MODIFIER_NOISE: Self = Self((20) as i32);
    pub const LS_MODIFIER_CREASE_ANGLE: Self = Self((21) as i32);
    pub const LS_MODIFIER_SIMPLIFICATION: Self = Self((22) as i32);
    pub const LS_MODIFIER_CURVATURE_3D: Self = Self((23) as i32);
    pub const LS_MODIFIER_NUM: Self = Self((24) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleModifier_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleModifier_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleModifier_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleModifier_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_ALONG_STROKE: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_ALONG_STROKE;
pub const LS_MODIFIER_DISTANCE_FROM_CAMERA: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_DISTANCE_FROM_CAMERA;
pub const LS_MODIFIER_DISTANCE_FROM_OBJECT: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_DISTANCE_FROM_OBJECT;
pub const LS_MODIFIER_MATERIAL: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_MATERIAL;
pub const LS_MODIFIER_SAMPLING: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_SAMPLING;
pub const LS_MODIFIER_BEZIER_CURVE: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_BEZIER_CURVE;
pub const LS_MODIFIER_SINUS_DISPLACEMENT: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_SINUS_DISPLACEMENT;
pub const LS_MODIFIER_SPATIAL_NOISE: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_SPATIAL_NOISE;
pub const LS_MODIFIER_PERLIN_NOISE_1D: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_PERLIN_NOISE_1D;
pub const LS_MODIFIER_PERLIN_NOISE_2D: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_PERLIN_NOISE_2D;
pub const LS_MODIFIER_BACKBONE_STRETCHER: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_BACKBONE_STRETCHER;
pub const LS_MODIFIER_TIP_REMOVER: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_TIP_REMOVER;
pub const LS_MODIFIER_CALLIGRAPHY: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_CALLIGRAPHY;
pub const LS_MODIFIER_POLYGONIZATION: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_POLYGONIZATION;
pub const LS_MODIFIER_GUIDING_LINES: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_GUIDING_LINES;
pub const LS_MODIFIER_BLUEPRINT: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_BLUEPRINT;
pub const LS_MODIFIER_2D_OFFSET: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_2D_OFFSET;
pub const LS_MODIFIER_2D_TRANSFORM: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_2D_TRANSFORM;
pub const LS_MODIFIER_TANGENT: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_TANGENT;
pub const LS_MODIFIER_NOISE: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_NOISE;
pub const LS_MODIFIER_CREASE_ANGLE: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_CREASE_ANGLE;
pub const LS_MODIFIER_SIMPLIFICATION: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_SIMPLIFICATION;
pub const LS_MODIFIER_CURVATURE_3D: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_CURVATURE_3D;
pub const LS_MODIFIER_NUM: eLineStyleModifier_Type = eLineStyleModifier_Type::LS_MODIFIER_NUM;

/// DNA enumeration `eLineStyleModifier_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleModifier_Flag(pub i32);
impl eLineStyleModifier_Flag {
    pub const LS_MODIFIER_ENABLED: Self = Self((1) as i32);
    pub const LS_MODIFIER_EXPANDED: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleModifier_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleModifier_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleModifier_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleModifier_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_ENABLED: eLineStyleModifier_Flag = eLineStyleModifier_Flag::LS_MODIFIER_ENABLED;
pub const LS_MODIFIER_EXPANDED: eLineStyleModifier_Flag = eLineStyleModifier_Flag::LS_MODIFIER_EXPANDED;

/// DNA enumeration `eLineStyleColorModifier_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleColorModifier_Flag(pub i32);
impl eLineStyleColorModifier_Flag {
    pub const LS_MODIFIER_USE_RAMP: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleColorModifier_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleColorModifier_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleColorModifier_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleColorModifier_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_USE_RAMP: eLineStyleColorModifier_Flag = eLineStyleColorModifier_Flag::LS_MODIFIER_USE_RAMP;

/// DNA enumeration `eLineStyleAlphaThicknessModifier_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleAlphaThicknessModifier_Flag(pub i32);
impl eLineStyleAlphaThicknessModifier_Flag {
    pub const LS_MODIFIER_USE_CURVE: Self = Self((1) as i32);
    pub const LS_MODIFIER_INVERT: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleAlphaThicknessModifier_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleAlphaThicknessModifier_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleAlphaThicknessModifier_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleAlphaThicknessModifier_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_USE_CURVE: eLineStyleAlphaThicknessModifier_Flag = eLineStyleAlphaThicknessModifier_Flag::LS_MODIFIER_USE_CURVE;
pub const LS_MODIFIER_INVERT: eLineStyleAlphaThicknessModifier_Flag = eLineStyleAlphaThicknessModifier_Flag::LS_MODIFIER_INVERT;

/// DNA enumeration `eLineStyleThicknessNoise_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleThicknessNoise_Flag(pub i32);
impl eLineStyleThicknessNoise_Flag {
    pub const LS_THICKNESS_ASYMMETRIC: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleThicknessNoise_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleThicknessNoise_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleThicknessNoise_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleThicknessNoise_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_THICKNESS_ASYMMETRIC: eLineStyleThicknessNoise_Flag = eLineStyleThicknessNoise_Flag::LS_THICKNESS_ASYMMETRIC;

/// DNA enumeration `eLineStyleBlend` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleBlend(pub i32);
impl eLineStyleBlend {
    pub const LS_VALUE_BLEND: Self = Self((0) as i32);
    pub const LS_VALUE_ADD: Self = Self((1) as i32);
    pub const LS_VALUE_MULT: Self = Self((2) as i32);
    pub const LS_VALUE_SUB: Self = Self((3) as i32);
    pub const LS_VALUE_DIV: Self = Self((4) as i32);
    pub const LS_VALUE_DIFF: Self = Self((5) as i32);
    pub const LS_VALUE_MIN: Self = Self((6) as i32);
    pub const LS_VALUE_MAX: Self = Self((7) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleBlend { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleBlend { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleBlend { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleBlend { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_VALUE_BLEND: eLineStyleBlend = eLineStyleBlend::LS_VALUE_BLEND;
pub const LS_VALUE_ADD: eLineStyleBlend = eLineStyleBlend::LS_VALUE_ADD;
pub const LS_VALUE_MULT: eLineStyleBlend = eLineStyleBlend::LS_VALUE_MULT;
pub const LS_VALUE_SUB: eLineStyleBlend = eLineStyleBlend::LS_VALUE_SUB;
pub const LS_VALUE_DIV: eLineStyleBlend = eLineStyleBlend::LS_VALUE_DIV;
pub const LS_VALUE_DIFF: eLineStyleBlend = eLineStyleBlend::LS_VALUE_DIFF;
pub const LS_VALUE_MIN: eLineStyleBlend = eLineStyleBlend::LS_VALUE_MIN;
pub const LS_VALUE_MAX: eLineStyleBlend = eLineStyleBlend::LS_VALUE_MAX;

/// DNA enumeration `eLineStyleMaterialAttr` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleMaterialAttr(pub i32);
impl eLineStyleMaterialAttr {
    pub const LS_MODIFIER_MATERIAL_DIFF: Self = Self((1) as i32);
    pub const LS_MODIFIER_MATERIAL_DIFF_R: Self = Self((2) as i32);
    pub const LS_MODIFIER_MATERIAL_DIFF_G: Self = Self((3) as i32);
    pub const LS_MODIFIER_MATERIAL_DIFF_B: Self = Self((4) as i32);
    pub const LS_MODIFIER_MATERIAL_SPEC: Self = Self((5) as i32);
    pub const LS_MODIFIER_MATERIAL_SPEC_R: Self = Self((6) as i32);
    pub const LS_MODIFIER_MATERIAL_SPEC_G: Self = Self((7) as i32);
    pub const LS_MODIFIER_MATERIAL_SPEC_B: Self = Self((8) as i32);
    pub const LS_MODIFIER_MATERIAL_SPEC_HARD: Self = Self((9) as i32);
    pub const LS_MODIFIER_MATERIAL_ALPHA: Self = Self((10) as i32);
    pub const LS_MODIFIER_MATERIAL_LINE: Self = Self((11) as i32);
    pub const LS_MODIFIER_MATERIAL_LINE_R: Self = Self((12) as i32);
    pub const LS_MODIFIER_MATERIAL_LINE_G: Self = Self((13) as i32);
    pub const LS_MODIFIER_MATERIAL_LINE_B: Self = Self((14) as i32);
    pub const LS_MODIFIER_MATERIAL_LINE_A: Self = Self((15) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleMaterialAttr { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleMaterialAttr { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleMaterialAttr { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleMaterialAttr { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_MATERIAL_DIFF: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF;
pub const LS_MODIFIER_MATERIAL_DIFF_R: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_R;
pub const LS_MODIFIER_MATERIAL_DIFF_G: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_G;
pub const LS_MODIFIER_MATERIAL_DIFF_B: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_B;
pub const LS_MODIFIER_MATERIAL_SPEC: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC;
pub const LS_MODIFIER_MATERIAL_SPEC_R: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_R;
pub const LS_MODIFIER_MATERIAL_SPEC_G: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_G;
pub const LS_MODIFIER_MATERIAL_SPEC_B: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_B;
pub const LS_MODIFIER_MATERIAL_SPEC_HARD: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_HARD;
pub const LS_MODIFIER_MATERIAL_ALPHA: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_ALPHA;
pub const LS_MODIFIER_MATERIAL_LINE: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE;
pub const LS_MODIFIER_MATERIAL_LINE_R: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_R;
pub const LS_MODIFIER_MATERIAL_LINE_G: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_G;
pub const LS_MODIFIER_MATERIAL_LINE_B: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_B;
pub const LS_MODIFIER_MATERIAL_LINE_A: eLineStyleMaterialAttr = eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_A;

/// DNA enumeration `eLineStyleGeomSpatialNoise_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleGeomSpatialNoise_Flag(pub i32);
impl eLineStyleGeomSpatialNoise_Flag {
    pub const LS_MODIFIER_SPATIAL_NOISE_SMOOTH: Self = Self((1) as i32);
    pub const LS_MODIFIER_SPATIAL_NOISE_PURERANDOM: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleGeomSpatialNoise_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleGeomSpatialNoise_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleGeomSpatialNoise_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleGeomSpatialNoise_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_SPATIAL_NOISE_SMOOTH: eLineStyleGeomSpatialNoise_Flag = eLineStyleGeomSpatialNoise_Flag::LS_MODIFIER_SPATIAL_NOISE_SMOOTH;
pub const LS_MODIFIER_SPATIAL_NOISE_PURERANDOM: eLineStyleGeomSpatialNoise_Flag = eLineStyleGeomSpatialNoise_Flag::LS_MODIFIER_SPATIAL_NOISE_PURERANDOM;

/// DNA enumeration `eLineStyleGeomBlueprint_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleGeomBlueprint_Flag(pub i32);
impl eLineStyleGeomBlueprint_Flag {
    pub const LS_MODIFIER_BLUEPRINT_CIRCLES: Self = Self((1) as i32);
    pub const LS_MODIFIER_BLUEPRINT_ELLIPSES: Self = Self((2) as i32);
    pub const LS_MODIFIER_BLUEPRINT_SQUARES: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleGeomBlueprint_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleGeomBlueprint_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleGeomBlueprint_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleGeomBlueprint_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_BLUEPRINT_CIRCLES: eLineStyleGeomBlueprint_Flag = eLineStyleGeomBlueprint_Flag::LS_MODIFIER_BLUEPRINT_CIRCLES;
pub const LS_MODIFIER_BLUEPRINT_ELLIPSES: eLineStyleGeomBlueprint_Flag = eLineStyleGeomBlueprint_Flag::LS_MODIFIER_BLUEPRINT_ELLIPSES;
pub const LS_MODIFIER_BLUEPRINT_SQUARES: eLineStyleGeomBlueprint_Flag = eLineStyleGeomBlueprint_Flag::LS_MODIFIER_BLUEPRINT_SQUARES;

/// DNA enumeration `eLineStyleGeom2DTransform_Pivot` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyleGeom2DTransform_Pivot(pub i32);
impl eLineStyleGeom2DTransform_Pivot {
    pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_CENTER: Self = Self((1) as i32);
    pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_START: Self = Self((2) as i32);
    pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_END: Self = Self((3) as i32);
    pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_PARAM: Self = Self((4) as i32);
    pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_ABSOLUTE: Self = Self((5) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyleGeom2DTransform_Pivot { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyleGeom2DTransform_Pivot { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyleGeom2DTransform_Pivot { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyleGeom2DTransform_Pivot { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_CENTER: eLineStyleGeom2DTransform_Pivot = eLineStyleGeom2DTransform_Pivot::LS_MODIFIER_2D_TRANSFORM_PIVOT_CENTER;
pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_START: eLineStyleGeom2DTransform_Pivot = eLineStyleGeom2DTransform_Pivot::LS_MODIFIER_2D_TRANSFORM_PIVOT_START;
pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_END: eLineStyleGeom2DTransform_Pivot = eLineStyleGeom2DTransform_Pivot::LS_MODIFIER_2D_TRANSFORM_PIVOT_END;
pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_PARAM: eLineStyleGeom2DTransform_Pivot = eLineStyleGeom2DTransform_Pivot::LS_MODIFIER_2D_TRANSFORM_PIVOT_PARAM;
pub const LS_MODIFIER_2D_TRANSFORM_PIVOT_ABSOLUTE: eLineStyleGeom2DTransform_Pivot = eLineStyleGeom2DTransform_Pivot::LS_MODIFIER_2D_TRANSFORM_PIVOT_ABSOLUTE;

/// DNA enumeration `eLineStyle_Panel` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_Panel(pub i32);
impl eLineStyle_Panel {
    pub const LS_PANEL_STROKES: Self = Self((1) as i32);
    pub const LS_PANEL_COLOR: Self = Self((2) as i32);
    pub const LS_PANEL_ALPHA: Self = Self((3) as i32);
    pub const LS_PANEL_THICKNESS: Self = Self((4) as i32);
    pub const LS_PANEL_GEOMETRY: Self = Self((5) as i32);
    pub const LS_PANEL_TEXTURE: Self = Self((6) as i32);
    pub const LS_PANEL_MISC: Self = Self((7) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_Panel { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_Panel { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_Panel { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_Panel { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_PANEL_STROKES: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_STROKES;
pub const LS_PANEL_COLOR: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_COLOR;
pub const LS_PANEL_ALPHA: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_ALPHA;
pub const LS_PANEL_THICKNESS: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_THICKNESS;
pub const LS_PANEL_GEOMETRY: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_GEOMETRY;
pub const LS_PANEL_TEXTURE: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_TEXTURE;
pub const LS_PANEL_MISC: eLineStyle_Panel = eLineStyle_Panel::LS_PANEL_MISC;

/// DNA enumeration `eLineStyle_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_Flag(pub i32);
impl eLineStyle_Flag {
    pub const LS_DS_EXPAND: Self = Self((1 << 0) as i32);
    pub const LS_SAME_OBJECT: Self = Self((1 << 1) as i32);
    pub const LS_DASHED_LINE: Self = Self((1 << 2) as i32);
    pub const LS_MATERIAL_BOUNDARY: Self = Self((1 << 3) as i32);
    pub const LS_MIN_2D_LENGTH: Self = Self((1 << 4) as i32);
    pub const LS_MAX_2D_LENGTH: Self = Self((1 << 5) as i32);
    pub const LS_NO_CHAINING: Self = Self((1 << 6) as i32);
    pub const LS_MIN_2D_ANGLE: Self = Self((1 << 7) as i32);
    pub const LS_MAX_2D_ANGLE: Self = Self((1 << 8) as i32);
    pub const LS_SPLIT_LENGTH: Self = Self((1 << 9) as i32);
    pub const LS_SPLIT_PATTERN: Self = Self((1 << 10) as i32);
    pub const LS_NO_SORTING: Self = Self((1 << 11) as i32);
    pub const LS_REVERSE_ORDER: Self = Self((1 << 12) as i32);
    pub const LS_TEXTURE: Self = Self((1 << 13) as i32);
    pub const LS_CHAIN_COUNT: Self = Self((1 << 14) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_DS_EXPAND: eLineStyle_Flag = eLineStyle_Flag::LS_DS_EXPAND;
pub const LS_SAME_OBJECT: eLineStyle_Flag = eLineStyle_Flag::LS_SAME_OBJECT;
pub const LS_DASHED_LINE: eLineStyle_Flag = eLineStyle_Flag::LS_DASHED_LINE;
pub const LS_MATERIAL_BOUNDARY: eLineStyle_Flag = eLineStyle_Flag::LS_MATERIAL_BOUNDARY;
pub const LS_MIN_2D_LENGTH: eLineStyle_Flag = eLineStyle_Flag::LS_MIN_2D_LENGTH;
pub const LS_MAX_2D_LENGTH: eLineStyle_Flag = eLineStyle_Flag::LS_MAX_2D_LENGTH;
pub const LS_NO_CHAINING: eLineStyle_Flag = eLineStyle_Flag::LS_NO_CHAINING;
pub const LS_MIN_2D_ANGLE: eLineStyle_Flag = eLineStyle_Flag::LS_MIN_2D_ANGLE;
pub const LS_MAX_2D_ANGLE: eLineStyle_Flag = eLineStyle_Flag::LS_MAX_2D_ANGLE;
pub const LS_SPLIT_LENGTH: eLineStyle_Flag = eLineStyle_Flag::LS_SPLIT_LENGTH;
pub const LS_SPLIT_PATTERN: eLineStyle_Flag = eLineStyle_Flag::LS_SPLIT_PATTERN;
pub const LS_NO_SORTING: eLineStyle_Flag = eLineStyle_Flag::LS_NO_SORTING;
pub const LS_REVERSE_ORDER: eLineStyle_Flag = eLineStyle_Flag::LS_REVERSE_ORDER;
pub const LS_TEXTURE: eLineStyle_Flag = eLineStyle_Flag::LS_TEXTURE;
pub const LS_CHAIN_COUNT: eLineStyle_Flag = eLineStyle_Flag::LS_CHAIN_COUNT;

/// DNA enumeration `eLineStyle_Chaining` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_Chaining(pub i32);
impl eLineStyle_Chaining {
    pub const LS_CHAINING_PLAIN: Self = Self((1) as i32);
    pub const LS_CHAINING_SKETCHY: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_Chaining { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_Chaining { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_Chaining { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_Chaining { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_CHAINING_PLAIN: eLineStyle_Chaining = eLineStyle_Chaining::LS_CHAINING_PLAIN;
pub const LS_CHAINING_SKETCHY: eLineStyle_Chaining = eLineStyle_Chaining::LS_CHAINING_SKETCHY;

/// DNA enumeration `eLineStyle_Caps` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_Caps(pub i32);
impl eLineStyle_Caps {
    pub const LS_CAPS_BUTT: Self = Self((1) as i32);
    pub const LS_CAPS_ROUND: Self = Self((2) as i32);
    pub const LS_CAPS_SQUARE: Self = Self((3) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_Caps { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_Caps { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_Caps { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_Caps { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_CAPS_BUTT: eLineStyle_Caps = eLineStyle_Caps::LS_CAPS_BUTT;
pub const LS_CAPS_ROUND: eLineStyle_Caps = eLineStyle_Caps::LS_CAPS_ROUND;
pub const LS_CAPS_SQUARE: eLineStyle_Caps = eLineStyle_Caps::LS_CAPS_SQUARE;

/// DNA enumeration `eLineStyle_ThicknessPosition` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_ThicknessPosition(pub i32);
impl eLineStyle_ThicknessPosition {
    pub const LS_THICKNESS_CENTER: Self = Self((1) as i32);
    pub const LS_THICKNESS_INSIDE: Self = Self((2) as i32);
    pub const LS_THICKNESS_OUTSIDE: Self = Self((3) as i32);
    pub const LS_THICKNESS_RELATIVE: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_ThicknessPosition { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_ThicknessPosition { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_ThicknessPosition { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_ThicknessPosition { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_THICKNESS_CENTER: eLineStyle_ThicknessPosition = eLineStyle_ThicknessPosition::LS_THICKNESS_CENTER;
pub const LS_THICKNESS_INSIDE: eLineStyle_ThicknessPosition = eLineStyle_ThicknessPosition::LS_THICKNESS_INSIDE;
pub const LS_THICKNESS_OUTSIDE: eLineStyle_ThicknessPosition = eLineStyle_ThicknessPosition::LS_THICKNESS_OUTSIDE;
pub const LS_THICKNESS_RELATIVE: eLineStyle_ThicknessPosition = eLineStyle_ThicknessPosition::LS_THICKNESS_RELATIVE;

/// DNA enumeration `eLineStyle_SortKey` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_SortKey(pub i32);
impl eLineStyle_SortKey {
    pub const LS_SORT_KEY_DISTANCE_FROM_CAMERA: Self = Self((1) as i32);
    pub const LS_SORT_KEY_2D_LENGTH: Self = Self((2) as i32);
    pub const LS_SORT_KEY_PROJECTED_X: Self = Self((3) as i32);
    pub const LS_SORT_KEY_PROJECTED_Y: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_SortKey { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_SortKey { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_SortKey { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_SortKey { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_SORT_KEY_DISTANCE_FROM_CAMERA: eLineStyle_SortKey = eLineStyle_SortKey::LS_SORT_KEY_DISTANCE_FROM_CAMERA;
pub const LS_SORT_KEY_2D_LENGTH: eLineStyle_SortKey = eLineStyle_SortKey::LS_SORT_KEY_2D_LENGTH;
pub const LS_SORT_KEY_PROJECTED_X: eLineStyle_SortKey = eLineStyle_SortKey::LS_SORT_KEY_PROJECTED_X;
pub const LS_SORT_KEY_PROJECTED_Y: eLineStyle_SortKey = eLineStyle_SortKey::LS_SORT_KEY_PROJECTED_Y;

/// DNA enumeration `eLineStyle_IntegrationType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineStyle_IntegrationType(pub i32);
impl eLineStyle_IntegrationType {
    pub const LS_INTEGRATION_MEAN: Self = Self((1) as i32);
    pub const LS_INTEGRATION_MIN: Self = Self((2) as i32);
    pub const LS_INTEGRATION_MAX: Self = Self((3) as i32);
    pub const LS_INTEGRATION_FIRST: Self = Self((4) as i32);
    pub const LS_INTEGRATION_LAST: Self = Self((5) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineStyle_IntegrationType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineStyle_IntegrationType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineStyle_IntegrationType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineStyle_IntegrationType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LS_INTEGRATION_MEAN: eLineStyle_IntegrationType = eLineStyle_IntegrationType::LS_INTEGRATION_MEAN;
pub const LS_INTEGRATION_MIN: eLineStyle_IntegrationType = eLineStyle_IntegrationType::LS_INTEGRATION_MIN;
pub const LS_INTEGRATION_MAX: eLineStyle_IntegrationType = eLineStyle_IntegrationType::LS_INTEGRATION_MAX;
pub const LS_INTEGRATION_FIRST: eLineStyle_IntegrationType = eLineStyle_IntegrationType::LS_INTEGRATION_FIRST;
pub const LS_INTEGRATION_LAST: eLineStyle_IntegrationType = eLineStyle_IntegrationType::LS_INTEGRATION_LAST;

/// DNA enumeration `eTex_PreviewType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTex_PreviewType(pub i16);
impl eTex_PreviewType {
    pub const TEX_PR_TEXTURE: Self = Self((0) as i16);
    pub const TEX_PR_OTHER: Self = Self((1) as i16);
    pub const TEX_PR_BOTH: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTex_PreviewType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTex_PreviewType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTex_PreviewType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTex_PreviewType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const TEX_PR_TEXTURE: eTex_PreviewType = eTex_PreviewType::TEX_PR_TEXTURE;
pub const TEX_PR_OTHER: eTex_PreviewType = eTex_PreviewType::TEX_PR_OTHER;
pub const TEX_PR_BOTH: eTex_PreviewType = eTex_PreviewType::TEX_PR_BOTH;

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

/// DNA struct `LineStyleModifier`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleModifier {
    pub next: *mut LineStyleModifier,
    pub prev: *mut LineStyleModifier,
    pub name: [i8; 64],
    pub r#type: eLineStyleModifier_Type,
    pub influence: f32,
    pub flags: eLineStyleModifier_Flag,
    pub blend: eLineStyleBlend,
}
impl Default for LineStyleModifier {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            r#type: Default::default(),
            influence: 0.0,
            flags: Default::default(),
            blend: eLineStyleBlend::LS_VALUE_BLEND,
        }
    }
}

/// DNA struct `LineStyleColorModifier_AlongStroke`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_AlongStroke {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
}
impl Default for LineStyleColorModifier_AlongStroke {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_AlongStroke`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_AlongStroke {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_AlongStroke {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_AlongStroke`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_AlongStroke {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub value_min: f32,
    pub value_max: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleThicknessModifier_AlongStroke {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            value_min: 0.0,
            value_max: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleColorModifier_DistanceFromCamera`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_DistanceFromCamera {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
    pub range_min: f32,
    pub range_max: f32,
}
impl Default for LineStyleColorModifier_DistanceFromCamera {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
            range_min: 0.0,
            range_max: 0.0,
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_DistanceFromCamera`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_DistanceFromCamera {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub range_min: f32,
    pub range_max: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_DistanceFromCamera {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            range_min: 0.0,
            range_max: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_DistanceFromCamera`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_DistanceFromCamera {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub range_min: f32,
    pub range_max: f32,
    pub value_min: f32,
    pub value_max: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleThicknessModifier_DistanceFromCamera {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            range_min: 0.0,
            range_max: 0.0,
            value_min: 0.0,
            value_max: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleColorModifier_DistanceFromObject`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_DistanceFromObject {
    pub modifier: LineStyleModifier,
    pub target: *mut Object,
    pub color_ramp: *mut ColorBand,
    pub range_min: f32,
    pub range_max: f32,
}
impl Default for LineStyleColorModifier_DistanceFromObject {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target: core::ptr::null_mut(),
            color_ramp: core::ptr::null_mut(),
            range_min: 0.0,
            range_max: 0.0,
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_DistanceFromObject`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_DistanceFromObject {
    pub modifier: LineStyleModifier,
    pub target: *mut Object,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub range_min: f32,
    pub range_max: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_DistanceFromObject {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target: core::ptr::null_mut(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            range_min: 0.0,
            range_max: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_DistanceFromObject`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_DistanceFromObject {
    pub modifier: LineStyleModifier,
    pub target: *mut Object,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub range_min: f32,
    pub range_max: f32,
    pub value_min: f32,
    pub value_max: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleThicknessModifier_DistanceFromObject {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target: core::ptr::null_mut(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            range_min: 0.0,
            range_max: 0.0,
            value_min: 0.0,
            value_max: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleColorModifier_Curvature_3D`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_Curvature_3D {
    pub modifier: LineStyleModifier,
    pub min_curvature: f32,
    pub max_curvature: f32,
    pub color_ramp: *mut ColorBand,
    pub range_min: f32,
    pub range_max: f32,
}
impl Default for LineStyleColorModifier_Curvature_3D {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            min_curvature: 0.0,
            max_curvature: 0.0,
            color_ramp: core::ptr::null_mut(),
            range_min: 0.0,
            range_max: 0.0,
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_Curvature_3D`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_Curvature_3D {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub min_curvature: f32,
    pub max_curvature: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_Curvature_3D {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            min_curvature: 0.0,
            max_curvature: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_Curvature_3D`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_Curvature_3D {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub _pad: [i8; 4],
    pub min_curvature: f32,
    pub max_curvature: f32,
    pub min_thickness: f32,
    pub max_thickness: f32,
}
impl Default for LineStyleThicknessModifier_Curvature_3D {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            _pad: [0; 4],
            min_curvature: 0.0,
            max_curvature: 0.0,
            min_thickness: 0.0,
            max_thickness: 0.0,
        }
    }
}

/// DNA struct `LineStyleColorModifier_Noise`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_Noise {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
    pub period: f32,
    pub amplitude: f32,
    pub seed: i32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleColorModifier_Noise {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
            period: 0.0,
            amplitude: 0.0,
            seed: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_Noise`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_Noise {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub period: f32,
    pub amplitude: f32,
    pub seed: i32,
}
impl Default for LineStyleAlphaModifier_Noise {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            period: 0.0,
            amplitude: 0.0,
            seed: 0,
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_Noise`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_Noise {
    pub modifier: LineStyleModifier,
    pub period: f32,
    pub amplitude: f32,
    pub flags: eLineStyleThicknessNoise_Flag,
    pub seed: i32,
}
impl Default for LineStyleThicknessModifier_Noise {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            period: 0.0,
            amplitude: 0.0,
            flags: Default::default(),
            seed: 0,
        }
    }
}

/// DNA struct `LineStyleColorModifier_CreaseAngle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_CreaseAngle {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
    pub min_angle: f32,
    pub max_angle: f32,
}
impl Default for LineStyleColorModifier_CreaseAngle {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
            min_angle: 0.0,
            max_angle: 0.0,
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_CreaseAngle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_CreaseAngle {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub min_angle: f32,
    pub max_angle: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_CreaseAngle {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            min_angle: 0.0,
            max_angle: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_CreaseAngle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_CreaseAngle {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub _pad: [i8; 4],
    pub min_angle: f32,
    pub max_angle: f32,
    pub min_thickness: f32,
    pub max_thickness: f32,
}
impl Default for LineStyleThicknessModifier_CreaseAngle {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            _pad: [0; 4],
            min_angle: 0.0,
            max_angle: 0.0,
            min_thickness: 0.0,
            max_thickness: 0.0,
        }
    }
}

/// DNA struct `LineStyleColorModifier_Tangent`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_Tangent {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
}
impl Default for LineStyleColorModifier_Tangent {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_Tangent`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_Tangent {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub _pad: [i8; 4],
}
impl Default for LineStyleAlphaModifier_Tangent {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_Tangent`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_Tangent {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub min_thickness: f32,
    pub max_thickness: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleThicknessModifier_Tangent {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            min_thickness: 0.0,
            max_thickness: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleColorModifier_Material`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleColorModifier_Material {
    pub modifier: LineStyleModifier,
    pub color_ramp: *mut ColorBand,
    pub flags: eLineStyleColorModifier_Flag,
    pub mat_attr: eLineStyleMaterialAttr,
}
impl Default for LineStyleColorModifier_Material {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_ramp: core::ptr::null_mut(),
            flags: Default::default(),
            mat_attr: Default::default(),
        }
    }
}

/// DNA struct `LineStyleAlphaModifier_Material`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleAlphaModifier_Material {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub mat_attr: eLineStyleMaterialAttr,
}
impl Default for LineStyleAlphaModifier_Material {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            mat_attr: Default::default(),
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_Material`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_Material {
    pub modifier: LineStyleModifier,
    pub curve: *mut CurveMapping,
    pub flags: eLineStyleAlphaThicknessModifier_Flag,
    pub value_min: f32,
    pub value_max: f32,
    pub mat_attr: eLineStyleMaterialAttr,
}
impl Default for LineStyleThicknessModifier_Material {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve: core::ptr::null_mut(),
            flags: Default::default(),
            value_min: 0.0,
            value_max: 0.0,
            mat_attr: Default::default(),
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_Sampling`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_Sampling {
    pub modifier: LineStyleModifier,
    pub sampling: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_Sampling {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            sampling: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_BezierCurve`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_BezierCurve {
    pub modifier: LineStyleModifier,
    pub error: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_BezierCurve {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            error: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_SinusDisplacement`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_SinusDisplacement {
    pub modifier: LineStyleModifier,
    pub wavelength: f32,
    pub amplitude: f32,
    pub phase: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_SinusDisplacement {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            wavelength: 0.0,
            amplitude: 0.0,
            phase: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_SpatialNoise`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_SpatialNoise {
    pub modifier: LineStyleModifier,
    pub amplitude: f32,
    pub scale: f32,
    pub octaves: u32,
    pub flags: eLineStyleGeomSpatialNoise_Flag,
}
impl Default for LineStyleGeometryModifier_SpatialNoise {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            amplitude: 0.0,
            scale: 0.0,
            octaves: 0,
            flags: Default::default(),
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_PerlinNoise1D`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_PerlinNoise1D {
    pub modifier: LineStyleModifier,
    pub frequency: f32,
    pub amplitude: f32,
    pub angle: f32,
    pub octaves: u32,
    pub seed: i32,
    pub _pad1: [i8; 4],
}
impl Default for LineStyleGeometryModifier_PerlinNoise1D {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            frequency: 0.0,
            amplitude: 0.0,
            angle: 0.0,
            octaves: 0,
            seed: 0,
            _pad1: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_PerlinNoise2D`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_PerlinNoise2D {
    pub modifier: LineStyleModifier,
    pub frequency: f32,
    pub amplitude: f32,
    pub angle: f32,
    pub octaves: u32,
    pub seed: i32,
    pub _pad1: [i8; 4],
}
impl Default for LineStyleGeometryModifier_PerlinNoise2D {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            frequency: 0.0,
            amplitude: 0.0,
            angle: 0.0,
            octaves: 0,
            seed: 0,
            _pad1: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_BackboneStretcher`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_BackboneStretcher {
    pub modifier: LineStyleModifier,
    pub backbone_length: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_BackboneStretcher {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            backbone_length: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_TipRemover`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_TipRemover {
    pub modifier: LineStyleModifier,
    pub tip_length: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_TipRemover {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            tip_length: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_Polygonalization`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_Polygonalization {
    pub modifier: LineStyleModifier,
    pub error: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_Polygonalization {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            error: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_GuidingLines`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_GuidingLines {
    pub modifier: LineStyleModifier,
    pub offset: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_GuidingLines {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            offset: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_Blueprint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_Blueprint {
    pub modifier: LineStyleModifier,
    pub flags: eLineStyleGeomBlueprint_Flag,
    pub rounds: u32,
    pub backbone_length: f32,
    pub random_radius: u32,
    pub random_center: u32,
    pub random_backbone: u32,
}
impl Default for LineStyleGeometryModifier_Blueprint {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            flags: Default::default(),
            rounds: 0,
            backbone_length: 0.0,
            random_radius: 0,
            random_center: 0,
            random_backbone: 0,
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_2DOffset`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_2DOffset {
    pub modifier: LineStyleModifier,
    pub start: f32,
    pub end: f32,
    pub x: f32,
    pub y: f32,
}
impl Default for LineStyleGeometryModifier_2DOffset {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            start: 0.0,
            end: 0.0,
            x: 0.0,
            y: 0.0,
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_2DTransform`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_2DTransform {
    pub modifier: LineStyleModifier,
    pub pivot: eLineStyleGeom2DTransform_Pivot,
    pub scale_x: f32,
    pub scale_y: f32,
    pub angle: f32,
    pub pivot_u: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_2DTransform {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            pivot: Default::default(),
            scale_x: 0.0,
            scale_y: 0.0,
            angle: 0.0,
            pivot_u: 0.0,
            pivot_x: 0.0,
            pivot_y: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleGeometryModifier_Simplification`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleGeometryModifier_Simplification {
    pub modifier: LineStyleModifier,
    pub tolerance: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleGeometryModifier_Simplification {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            tolerance: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `LineStyleThicknessModifier_Calligraphy`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineStyleThicknessModifier_Calligraphy {
    pub modifier: LineStyleModifier,
    pub min_thickness: f32,
    pub max_thickness: f32,
    pub orientation: f32,
    pub _pad: [i8; 4],
}
impl Default for LineStyleThicknessModifier_Calligraphy {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            min_thickness: 0.0,
            max_thickness: 0.0,
            orientation: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `FreestyleLineStyle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreestyleLineStyle {
    pub id: ID,
    pub adt: *mut AnimData,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub alpha: f32,
    pub thickness: f32,
    pub thickness_position: eLineStyle_ThicknessPosition,
    pub thickness_ratio: f32,
    pub flag: eLineStyle_Flag,
    pub caps: eLineStyle_Caps,
    pub chaining: eLineStyle_Chaining,
    pub rounds: u32,
    pub split_length: f32,
    pub min_angle: f32,
    pub max_angle: f32,
    pub min_length: f32,
    pub max_length: f32,
    pub chain_count: u32,
    pub split_dash1: u16,
    pub split_gap1: u16,
    pub split_dash2: u16,
    pub split_gap2: u16,
    pub split_dash3: u16,
    pub split_gap3: u16,
    pub sort_key: eLineStyle_SortKey,
    pub integration_type: eLineStyle_IntegrationType,
    pub texstep: f32,
    pub texact: i16,
    pub pr_texture: i16,
    pub use_nodes: i16,
    pub _pad: [i8; 6],
    pub dash1: u16,
    pub gap1: u16,
    pub dash2: u16,
    pub gap2: u16,
    pub dash3: u16,
    pub gap3: u16,
    pub panel: eLineStyle_Panel,
    pub mtex: [*mut MTex; 18],
    pub nodetree: *mut bNodeTree,
    pub color_modifiers: ListBaseT<LineStyleModifier>,
    pub alpha_modifiers: ListBaseT<LineStyleModifier>,
    pub thickness_modifiers: ListBaseT<LineStyleModifier>,
    pub geometry_modifiers: ListBaseT<LineStyleModifier>,
}
impl FreestyleLineStyle {
    pub const id_type: ID_Type = ID_Type::ID_LS;
}
impl Default for FreestyleLineStyle {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            r: 0.0,
            g: 0.0,
            b: 0.0,
            alpha: 1.0f32,
            thickness: 3.0f32,
            thickness_position: eLineStyle_ThicknessPosition::LS_THICKNESS_CENTER,
            thickness_ratio: 0.5f32,
            flag: eLineStyle_Flag((LS_SAME_OBJECT.0 | LS_NO_SORTING.0 | LS_TEXTURE.0) as i32),
            caps: eLineStyle_Caps::LS_CAPS_BUTT,
            chaining: eLineStyle_Chaining::LS_CHAINING_PLAIN,
            rounds: 3,
            split_length: 100.0,
            min_angle: (0.0f32 * (core::f32::consts::PI / 180.0)),
            max_angle: (0.0f32 * (core::f32::consts::PI / 180.0)),
            min_length: 0.0f32,
            max_length: 10000.0f32,
            chain_count: 10,
            split_dash1: 0,
            split_gap1: 0,
            split_dash2: 0,
            split_gap2: 0,
            split_dash3: 0,
            split_gap3: 0,
            sort_key: eLineStyle_SortKey::LS_SORT_KEY_DISTANCE_FROM_CAMERA,
            integration_type: eLineStyle_IntegrationType::LS_INTEGRATION_MEAN,
            texstep: 1.0f32,
            texact: 0,
            pr_texture: TEX_PR_TEXTURE.0,
            use_nodes: 0,
            _pad: [0; 6],
            dash1: 0,
            gap1: 0,
            dash2: 0,
            gap2: 0,
            dash3: 0,
            gap3: 0,
            panel: eLineStyle_Panel::LS_PANEL_STROKES,
            mtex: [core::ptr::null_mut(); 18],
            nodetree: core::ptr::null_mut(),
            color_modifiers: Default::default(),
            alpha_modifiers: Default::default(),
            thickness_modifiers: Default::default(),
            geometry_modifiers: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = LineStyleModifier::default();
        let _ = LineStyleColorModifier_AlongStroke::default();
        let _ = LineStyleAlphaModifier_AlongStroke::default();
        let _ = LineStyleThicknessModifier_AlongStroke::default();
        let _ = LineStyleColorModifier_DistanceFromCamera::default();
        let _ = LineStyleAlphaModifier_DistanceFromCamera::default();
        let _ = LineStyleThicknessModifier_DistanceFromCamera::default();
        let _ = LineStyleColorModifier_DistanceFromObject::default();
        let _ = LineStyleAlphaModifier_DistanceFromObject::default();
        let _ = LineStyleThicknessModifier_DistanceFromObject::default();
        let _ = LineStyleColorModifier_Curvature_3D::default();
        let _ = LineStyleAlphaModifier_Curvature_3D::default();
        let _ = LineStyleThicknessModifier_Curvature_3D::default();
        let _ = LineStyleColorModifier_Noise::default();
        let _ = LineStyleAlphaModifier_Noise::default();
        let _ = LineStyleThicknessModifier_Noise::default();
        let _ = LineStyleColorModifier_CreaseAngle::default();
        let _ = LineStyleAlphaModifier_CreaseAngle::default();
        let _ = LineStyleThicknessModifier_CreaseAngle::default();
        let _ = LineStyleColorModifier_Tangent::default();
        let _ = LineStyleAlphaModifier_Tangent::default();
        let _ = LineStyleThicknessModifier_Tangent::default();
        let _ = LineStyleColorModifier_Material::default();
        let _ = LineStyleAlphaModifier_Material::default();
        let _ = LineStyleThicknessModifier_Material::default();
        let _ = LineStyleGeometryModifier_Sampling::default();
        let _ = LineStyleGeometryModifier_BezierCurve::default();
        let _ = LineStyleGeometryModifier_SinusDisplacement::default();
        let _ = LineStyleGeometryModifier_SpatialNoise::default();
        let _ = LineStyleGeometryModifier_PerlinNoise1D::default();
        let _ = LineStyleGeometryModifier_PerlinNoise2D::default();
        let _ = LineStyleGeometryModifier_BackboneStretcher::default();
        let _ = LineStyleGeometryModifier_TipRemover::default();
        let _ = LineStyleGeometryModifier_Polygonalization::default();
        let _ = LineStyleGeometryModifier_GuidingLines::default();
        let _ = LineStyleGeometryModifier_Blueprint::default();
        let _ = LineStyleGeometryModifier_2DOffset::default();
        let _ = LineStyleGeometryModifier_2DTransform::default();
        let _ = LineStyleGeometryModifier_Simplification::default();
        let _ = LineStyleThicknessModifier_Calligraphy::default();
        let _ = FreestyleLineStyle::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLineStyleGeomSpatialNoise_Flag::LS_MODIFIER_SPATIAL_NOISE_SMOOTH.to_raw() as i64, 1);
        assert_eq!(eLineStyleGeomSpatialNoise_Flag::LS_MODIFIER_SPATIAL_NOISE_PURERANDOM.to_raw() as i64, 2);
        assert_eq!(eLineStyle_IntegrationType::LS_INTEGRATION_MEAN.to_raw() as i64, 1);
        assert_eq!(eLineStyle_IntegrationType::LS_INTEGRATION_MIN.to_raw() as i64, 2);
        assert_eq!(eLineStyle_IntegrationType::LS_INTEGRATION_MAX.to_raw() as i64, 3);
        assert_eq!(eLineStyle_IntegrationType::LS_INTEGRATION_FIRST.to_raw() as i64, 4);
        assert_eq!(eLineStyle_IntegrationType::LS_INTEGRATION_LAST.to_raw() as i64, 5);
        assert_eq!(eLineStyleModifier_Flag::LS_MODIFIER_ENABLED.to_raw() as i64, 1);
        assert_eq!(eLineStyleModifier_Flag::LS_MODIFIER_EXPANDED.to_raw() as i64, 2);
        assert_eq!(eLineStyleBlend::LS_VALUE_BLEND.to_raw() as i64, 0);
        assert_eq!(eLineStyleBlend::LS_VALUE_ADD.to_raw() as i64, 1);
        assert_eq!(eLineStyleBlend::LS_VALUE_MULT.to_raw() as i64, 2);
        assert_eq!(eLineStyleBlend::LS_VALUE_SUB.to_raw() as i64, 3);
        assert_eq!(eLineStyleBlend::LS_VALUE_DIV.to_raw() as i64, 4);
        assert_eq!(eLineStyleBlend::LS_VALUE_DIFF.to_raw() as i64, 5);
        assert_eq!(eLineStyleBlend::LS_VALUE_MIN.to_raw() as i64, 6);
        assert_eq!(eLineStyleBlend::LS_VALUE_MAX.to_raw() as i64, 7);
        assert_eq!(eLineStyleThicknessNoise_Flag::LS_THICKNESS_ASYMMETRIC.to_raw() as i64, 1);
        assert_eq!(eLineStyle_Caps::LS_CAPS_BUTT.to_raw() as i64, 1);
        assert_eq!(eLineStyle_Caps::LS_CAPS_ROUND.to_raw() as i64, 2);
        assert_eq!(eLineStyle_Caps::LS_CAPS_SQUARE.to_raw() as i64, 3);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF.to_raw() as i64, 1);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_R.to_raw() as i64, 2);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_G.to_raw() as i64, 3);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_DIFF_B.to_raw() as i64, 4);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC.to_raw() as i64, 5);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_R.to_raw() as i64, 6);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_G.to_raw() as i64, 7);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_B.to_raw() as i64, 8);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_SPEC_HARD.to_raw() as i64, 9);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_ALPHA.to_raw() as i64, 10);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE.to_raw() as i64, 11);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_R.to_raw() as i64, 12);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_G.to_raw() as i64, 13);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_B.to_raw() as i64, 14);
        assert_eq!(eLineStyleMaterialAttr::LS_MODIFIER_MATERIAL_LINE_A.to_raw() as i64, 15);
        assert_eq!(eLineStyle_Flag::LS_DS_EXPAND.to_raw() as i64, 1);
        assert_eq!(eLineStyle_Flag::LS_SAME_OBJECT.to_raw() as i64, 2);
        assert_eq!(eLineStyle_Flag::LS_DASHED_LINE.to_raw() as i64, 4);
        assert_eq!(eLineStyle_Flag::LS_MATERIAL_BOUNDARY.to_raw() as i64, 8);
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
