// Rust port of the DNA definitions in `source/blender/makesdna/DNA_mask_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_mask_types.h";
pub const ORIGINAL_LINES: usize = 291;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): BezTriple, ID; C++ member functions not ported: MaskLayerShape::vertices";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BezTriple { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskSplineRuntime { pub _opaque: [usize; 0] }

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

/// DNA enumeration `MaskParentType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskParentType(pub i32);
impl MaskParentType {
    pub const MASK_PARENT_POINT_TRACK: Self = Self((0) as i32);
    pub const MASK_PARENT_PLANE_TRACK: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskParentType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskParentType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskParentType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskParentType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_PARENT_POINT_TRACK: MaskParentType = MaskParentType::MASK_PARENT_POINT_TRACK;
pub const MASK_PARENT_PLANE_TRACK: MaskParentType = MaskParentType::MASK_PARENT_PLANE_TRACK;

/// DNA enumeration `MaskSplineFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskSplineFlag(pub i16);
impl MaskSplineFlag {
    pub const MASK_SPLINE_SELECT: Self = Self(((1 << 0)) as i16);
    pub const MASK_SPLINE_CYCLIC: Self = Self(((1 << 1)) as i16);
    pub const MASK_SPLINE_NOFILL: Self = Self(((1 << 2)) as i16);
    pub const MASK_SPLINE_NOINTERSECT: Self = Self(((1 << 3)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskSplineFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskSplineFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskSplineFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskSplineFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_SPLINE_SELECT: MaskSplineFlag = MaskSplineFlag::MASK_SPLINE_SELECT;
pub const MASK_SPLINE_CYCLIC: MaskSplineFlag = MaskSplineFlag::MASK_SPLINE_CYCLIC;
pub const MASK_SPLINE_NOFILL: MaskSplineFlag = MaskSplineFlag::MASK_SPLINE_NOFILL;
pub const MASK_SPLINE_NOINTERSECT: MaskSplineFlag = MaskSplineFlag::MASK_SPLINE_NOINTERSECT;

/// DNA enumeration `MaskSplineInterp` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskSplineInterp(pub i8);
impl MaskSplineInterp {
    pub const MASK_SPLINE_INTERP_LINEAR: Self = Self((1) as i8);
    pub const MASK_SPLINE_INTERP_EASE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskSplineInterp { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskSplineInterp { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskSplineInterp { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskSplineInterp { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_SPLINE_INTERP_LINEAR: MaskSplineInterp = MaskSplineInterp::MASK_SPLINE_INTERP_LINEAR;
pub const MASK_SPLINE_INTERP_EASE: MaskSplineInterp = MaskSplineInterp::MASK_SPLINE_INTERP_EASE;

/// DNA enumeration `MaskSplineOffset` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskSplineOffset(pub i8);
impl MaskSplineOffset {
    pub const MASK_SPLINE_OFFSET_EVEN: Self = Self((0) as i8);
    pub const MASK_SPLINE_OFFSET_SMOOTH: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskSplineOffset { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskSplineOffset { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskSplineOffset { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskSplineOffset { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_SPLINE_OFFSET_EVEN: MaskSplineOffset = MaskSplineOffset::MASK_SPLINE_OFFSET_EVEN;
pub const MASK_SPLINE_OFFSET_SMOOTH: MaskSplineOffset = MaskSplineOffset::MASK_SPLINE_OFFSET_SMOOTH;

/// DNA enumeration `MaskLayerVisibility` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerVisibility(pub i8);
impl MaskLayerVisibility {
    pub const MASK_HIDE_VIEW: Self = Self((1 << 0) as i8);
    pub const MASK_HIDE_SELECT: Self = Self((1 << 1) as i8);
    pub const MASK_HIDE_RENDER: Self = Self((1 << 2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerVisibility { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerVisibility { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerVisibility { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerVisibility { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_HIDE_VIEW: MaskLayerVisibility = MaskLayerVisibility::MASK_HIDE_VIEW;
pub const MASK_HIDE_SELECT: MaskLayerVisibility = MaskLayerVisibility::MASK_HIDE_SELECT;
pub const MASK_HIDE_RENDER: MaskLayerVisibility = MaskLayerVisibility::MASK_HIDE_RENDER;

/// DNA enumeration `MaskDrawFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskDrawFlag(pub i8);
impl MaskDrawFlag {
    pub const MASK_DRAWFLAG_SMOOTH_DEPRECATED: Self = Self((1 << 0) as i8);
    pub const MASK_DRAWFLAG_OVERLAY: Self = Self((1 << 1) as i8);
    pub const MASK_DRAWFLAG_SPLINE: Self = Self((1 << 2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskDrawFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskDrawFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskDrawFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskDrawFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_DRAWFLAG_SMOOTH_DEPRECATED: MaskDrawFlag = MaskDrawFlag::MASK_DRAWFLAG_SMOOTH_DEPRECATED;
pub const MASK_DRAWFLAG_OVERLAY: MaskDrawFlag = MaskDrawFlag::MASK_DRAWFLAG_OVERLAY;
pub const MASK_DRAWFLAG_SPLINE: MaskDrawFlag = MaskDrawFlag::MASK_DRAWFLAG_SPLINE;

/// DNA enumeration `MaskDrawType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskDrawType(pub i8);
impl MaskDrawType {
    pub const MASK_DT_OUTLINE: Self = Self((0) as i8);
    pub const MASK_DT_DASH: Self = Self((1) as i8);
    pub const MASK_DT_BLACK: Self = Self((2) as i8);
    pub const MASK_DT_WHITE: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskDrawType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskDrawType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskDrawType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskDrawType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_DT_OUTLINE: MaskDrawType = MaskDrawType::MASK_DT_OUTLINE;
pub const MASK_DT_DASH: MaskDrawType = MaskDrawType::MASK_DT_DASH;
pub const MASK_DT_BLACK: MaskDrawType = MaskDrawType::MASK_DT_BLACK;
pub const MASK_DT_WHITE: MaskDrawType = MaskDrawType::MASK_DT_WHITE;

/// DNA enumeration `MaskOverlayMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskOverlayMode(pub i8);
impl MaskOverlayMode {
    pub const MASK_OVERLAY_ALPHACHANNEL: Self = Self((0) as i8);
    pub const MASK_OVERLAY_COMBINED: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskOverlayMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskOverlayMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskOverlayMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskOverlayMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_OVERLAY_ALPHACHANNEL: MaskOverlayMode = MaskOverlayMode::MASK_OVERLAY_ALPHACHANNEL;
pub const MASK_OVERLAY_COMBINED: MaskOverlayMode = MaskOverlayMode::MASK_OVERLAY_COMBINED;

/// DNA enumeration `MaskLayerBlend` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerBlend(pub i8);
impl MaskLayerBlend {
    pub const MASK_BLEND_ADD: Self = Self((0) as i8);
    pub const MASK_BLEND_SUBTRACT: Self = Self((1) as i8);
    pub const MASK_BLEND_LIGHTEN: Self = Self((2) as i8);
    pub const MASK_BLEND_DARKEN: Self = Self((3) as i8);
    pub const MASK_BLEND_MUL: Self = Self((4) as i8);
    pub const MASK_BLEND_REPLACE: Self = Self((5) as i8);
    pub const MASK_BLEND_DIFFERENCE: Self = Self((6) as i8);
    pub const MASK_BLEND_MERGE_ADD: Self = Self((7) as i8);
    pub const MASK_BLEND_MERGE_SUBTRACT: Self = Self((8) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerBlend { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerBlend { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerBlend { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerBlend { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_BLEND_ADD: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_ADD;
pub const MASK_BLEND_SUBTRACT: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_SUBTRACT;
pub const MASK_BLEND_LIGHTEN: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_LIGHTEN;
pub const MASK_BLEND_DARKEN: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_DARKEN;
pub const MASK_BLEND_MUL: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_MUL;
pub const MASK_BLEND_REPLACE: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_REPLACE;
pub const MASK_BLEND_DIFFERENCE: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_DIFFERENCE;
pub const MASK_BLEND_MERGE_ADD: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_MERGE_ADD;
pub const MASK_BLEND_MERGE_SUBTRACT: MaskLayerBlend = MaskLayerBlend::MASK_BLEND_MERGE_SUBTRACT;

/// DNA enumeration `MaskLayerBlendFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerBlendFlag(pub i8);
impl MaskLayerBlendFlag {
    pub const MASK_BLENDFLAG_INVERT: Self = Self(((1 << 0)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerBlendFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerBlendFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerBlendFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerBlendFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_BLENDFLAG_INVERT: MaskLayerBlendFlag = MaskLayerBlendFlag::MASK_BLENDFLAG_INVERT;

/// DNA enumeration `MaskLayerFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerFlag(pub i8);
impl MaskLayerFlag {
    pub const MASK_LAYERFLAG_LOCKED: Self = Self(((1 << 4)) as i8);
    pub const MASK_LAYERFLAG_SELECT: Self = Self(((1 << 5)) as i8);
    pub const MASK_LAYERFLAG_FILL_DISCRETE: Self = Self(((1 << 6)) as i8);
    pub const MASK_LAYERFLAG_FILL_OVERLAP: Self = Self((0) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_LAYERFLAG_LOCKED: MaskLayerFlag = MaskLayerFlag::MASK_LAYERFLAG_LOCKED;
pub const MASK_LAYERFLAG_SELECT: MaskLayerFlag = MaskLayerFlag::MASK_LAYERFLAG_SELECT;
pub const MASK_LAYERFLAG_FILL_DISCRETE: MaskLayerFlag = MaskLayerFlag::MASK_LAYERFLAG_FILL_DISCRETE;
pub const MASK_LAYERFLAG_FILL_OVERLAP: MaskLayerFlag = MaskLayerFlag::MASK_LAYERFLAG_FILL_OVERLAP;

/// DNA enumeration `MaskLayerShapeFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerShapeFlag(pub i8);
impl MaskLayerShapeFlag {
    pub const MASK_SHAPE_SELECT: Self = Self(((1 << 0)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerShapeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerShapeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerShapeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerShapeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_SHAPE_SELECT: MaskLayerShapeFlag = MaskLayerShapeFlag::MASK_SHAPE_SELECT;

/// DNA enumeration `MaskAnimFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskAnimFlag(pub i32);
impl MaskAnimFlag {
    pub const MASK_ANIMF_EXPAND: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskAnimFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskAnimFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskAnimFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskAnimFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_ANIMF_EXPAND: MaskAnimFlag = MaskAnimFlag::MASK_ANIMF_EXPAND;

/// DNA enumeration `MaskLayerFillSolverType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskLayerFillSolverType(pub i8);
impl MaskLayerFillSolverType {
    pub const MASK_FILL_SOLVER_SWEEP_LINE: Self = Self((0) as i8);
    pub const MASK_FILL_SOLVER_CDT: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for MaskLayerFillSolverType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskLayerFillSolverType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskLayerFillSolverType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskLayerFillSolverType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MASK_FILL_SOLVER_SWEEP_LINE: MaskLayerFillSolverType = MaskLayerFillSolverType::MASK_FILL_SOLVER_SWEEP_LINE;
pub const MASK_FILL_SOLVER_CDT: MaskLayerFillSolverType = MaskLayerFillSolverType::MASK_FILL_SOLVER_CDT;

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

/// DNA struct `Mask_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mask_Runtime {
    pub last_update: u64,
}
impl Default for Mask_Runtime {
    fn default() -> Self {
        Self {
            last_update: 0,
        }
    }
}

/// DNA struct `Mask`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mask {
    pub id: ID,
    pub adt: *mut AnimData,
    pub masklayers: ListBaseT<MaskLayer>,
    pub masklay_act: i32,
    pub masklay_tot: i32,
    pub sfra: i32,
    pub efra: i32,
    pub flag: MaskAnimFlag,
    pub _pad: [i8; 4],
    pub runtime: Mask_Runtime,
}
impl Mask {
    pub const id_type: ID_Type = ID_Type::ID_MSK;
}
impl Default for Mask {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            masklayers: Default::default(),
            masklay_act: 0,
            masklay_tot: 0,
            sfra: 0,
            efra: 0,
            flag: Default::default(),
            _pad: [0; 4],
            runtime: Default::default(),
        }
    }
}

/// DNA struct `MaskParent`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskParent {
    pub id_type: i32,
    pub r#type: MaskParentType,
    pub id: *mut ID,
    pub parent: [i8; 64],
    pub sub_parent: [i8; 64],
    pub parent_orig: [f32; 2],
    pub parent_corners_orig: [[f32; 2]; 4],
}
impl Default for MaskParent {
    fn default() -> Self {
        Self {
            id_type: ID_MC.0,
            r#type: MaskParentType::MASK_PARENT_POINT_TRACK,
            id: core::ptr::null_mut(),
            parent: [0; 64],
            sub_parent: [0; 64],
            parent_orig: [0.0; 2],
            parent_corners_orig: [[0.0; 2]; 4],
        }
    }
}

/// DNA struct `MaskSplinePointUW`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskSplinePointUW {
    pub u: f32,
    pub w: f32,
    pub flag: i32,
}
impl Default for MaskSplinePointUW {
    fn default() -> Self {
        Self {
            u: 0.0,
            w: 0.0,
            flag: 0,
        }
    }
}

/// DNA struct `MaskSplinePoint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskSplinePoint {
    pub bezt: BezTriple,
    pub _pad: [i8; 4],
    pub tot_uw: i32,
    pub uw: *mut MaskSplinePointUW,
    pub parent: MaskParent,
}
impl Default for MaskSplinePoint {
    fn default() -> Self {
        Self {
            bezt: Default::default(),
            _pad: [0; 4],
            tot_uw: 0,
            uw: core::ptr::null_mut(),
            parent: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// DNA struct `MaskSpline`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskSpline {
    pub next: *mut MaskSpline,
    pub prev: *mut MaskSpline,
    pub flag: MaskSplineFlag,
    pub offset_mode: MaskSplineOffset,
    pub weight_interp: MaskSplineInterp,
    pub tot_point: i32,
    pub points: *mut MaskSplinePoint,
    pub parent: MaskParent,
    pub runtime: *mut MaskSplineRuntime,
}
impl Default for MaskSpline {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            flag: Default::default(),
            offset_mode: MaskSplineOffset::MASK_SPLINE_OFFSET_EVEN,
            weight_interp: Default::default(),
            tot_point: 0,
            points: core::ptr::null_mut(),
            parent: core::array::from_fn(|_| Default::default()),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `MaskLayerShape`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskLayerShape {
    pub next: *mut MaskLayerShape,
    pub prev: *mut MaskLayerShape,
    pub data: *mut f32,
    pub tot_vert: i32,
    pub frame: i32,
    pub flag: MaskLayerShapeFlag,
    pub _pad: [i8; 7],
}
impl Default for MaskLayerShape {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            data: core::ptr::null_mut(),
            tot_vert: 0,
            frame: 0,
            flag: Default::default(),
            _pad: [0; 7],
        }
    }
}

/// DNA struct `MaskLayer`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskLayer {
    pub next: *mut MaskLayer,
    pub prev: *mut MaskLayer,
    pub name: [i8; 64],
    pub splines: ListBaseT<MaskSpline>,
    pub splines_shapes: ListBaseT<MaskLayerShape>,
    pub act_spline: *mut MaskSpline,
    pub act_point: *mut MaskSplinePoint,
    pub alpha: f32,
    pub blend: MaskLayerBlend,
    pub blend_flag: MaskLayerBlendFlag,
    pub falloff: i8,
    pub fill_solver: MaskLayerFillSolverType,
    pub _pad: [i8; 6],
    pub flag: MaskLayerFlag,
    pub visibility_flag: MaskLayerVisibility,
}
impl Default for MaskLayer {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            splines: Default::default(),
            splines_shapes: Default::default(),
            act_spline: core::ptr::null_mut(),
            act_point: core::ptr::null_mut(),
            alpha: 0.0,
            blend: MaskLayerBlend::MASK_BLEND_ADD,
            blend_flag: Default::default(),
            falloff: 0,
            fill_solver: MaskLayerFillSolverType::MASK_FILL_SOLVER_CDT,
            _pad: [0; 6],
            flag: Default::default(),
            visibility_flag: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = Mask_Runtime::default();
        let _ = Mask::default();
        let _ = MaskParent::default();
        let _ = MaskSplinePointUW::default();
        let _ = MaskSplinePoint::default();
        let _ = MaskSpline::default();
        let _ = MaskLayerShape::default();
        let _ = MaskLayer::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(MaskParentType::MASK_PARENT_POINT_TRACK.to_raw() as i64, 0);
        assert_eq!(MaskParentType::MASK_PARENT_PLANE_TRACK.to_raw() as i64, 1);
        assert_eq!(MaskLayerBlendFlag::MASK_BLENDFLAG_INVERT.to_raw() as i64, 1);
        assert_eq!(MaskLayerFillSolverType::MASK_FILL_SOLVER_SWEEP_LINE.to_raw() as i64, 0);
        assert_eq!(MaskLayerFillSolverType::MASK_FILL_SOLVER_CDT.to_raw() as i64, 1);
        assert_eq!(MaskSplineFlag::MASK_SPLINE_SELECT.to_raw() as i64, 1);
        assert_eq!(MaskSplineFlag::MASK_SPLINE_CYCLIC.to_raw() as i64, 2);
        assert_eq!(MaskSplineFlag::MASK_SPLINE_NOFILL.to_raw() as i64, 4);
        assert_eq!(MaskSplineFlag::MASK_SPLINE_NOINTERSECT.to_raw() as i64, 8);
        assert_eq!(MaskSplineInterp::MASK_SPLINE_INTERP_LINEAR.to_raw() as i64, 1);
        assert_eq!(MaskSplineInterp::MASK_SPLINE_INTERP_EASE.to_raw() as i64, 2);
        assert_eq!(MaskLayerFlag::MASK_LAYERFLAG_LOCKED.to_raw() as i64, 16);
        assert_eq!(MaskLayerFlag::MASK_LAYERFLAG_SELECT.to_raw() as i64, 32);
        assert_eq!(MaskLayerFlag::MASK_LAYERFLAG_FILL_DISCRETE.to_raw() as i64, 64);
        assert_eq!(MaskLayerShapeFlag::MASK_SHAPE_SELECT.to_raw() as i64, 1);
        assert_eq!(MaskLayerBlend::MASK_BLEND_ADD.to_raw() as i64, 0);
        assert_eq!(MaskLayerBlend::MASK_BLEND_SUBTRACT.to_raw() as i64, 1);
        assert_eq!(MaskLayerBlend::MASK_BLEND_LIGHTEN.to_raw() as i64, 2);
        assert_eq!(MaskLayerBlend::MASK_BLEND_DARKEN.to_raw() as i64, 3);
        assert_eq!(MaskLayerBlend::MASK_BLEND_MUL.to_raw() as i64, 4);
        assert_eq!(MaskLayerBlend::MASK_BLEND_REPLACE.to_raw() as i64, 5);
        assert_eq!(MaskLayerBlend::MASK_BLEND_DIFFERENCE.to_raw() as i64, 6);
        assert_eq!(MaskLayerBlend::MASK_BLEND_MERGE_ADD.to_raw() as i64, 7);
        assert_eq!(MaskLayerBlend::MASK_BLEND_MERGE_SUBTRACT.to_raw() as i64, 8);
        assert_eq!(MaskDrawType::MASK_DT_OUTLINE.to_raw() as i64, 0);
        assert_eq!(MaskDrawType::MASK_DT_DASH.to_raw() as i64, 1);
        assert_eq!(MaskDrawType::MASK_DT_BLACK.to_raw() as i64, 2);
        assert_eq!(MaskDrawType::MASK_DT_WHITE.to_raw() as i64, 3);
        assert_eq!(MaskOverlayMode::MASK_OVERLAY_ALPHACHANNEL.to_raw() as i64, 0);
        assert_eq!(MaskOverlayMode::MASK_OVERLAY_COMBINED.to_raw() as i64, 1);
        assert_eq!(MaskSplineOffset::MASK_SPLINE_OFFSET_EVEN.to_raw() as i64, 0);
        assert_eq!(MaskSplineOffset::MASK_SPLINE_OFFSET_SMOOTH.to_raw() as i64, 1);
        assert_eq!(MaskLayerVisibility::MASK_HIDE_VIEW.to_raw() as i64, 1);
        assert_eq!(MaskLayerVisibility::MASK_HIDE_SELECT.to_raw() as i64, 2);
        assert_eq!(MaskLayerVisibility::MASK_HIDE_RENDER.to_raw() as i64, 4);
        assert_eq!(MaskDrawFlag::MASK_DRAWFLAG_SMOOTH_DEPRECATED.to_raw() as i64, 1);
        assert_eq!(MaskDrawFlag::MASK_DRAWFLAG_OVERLAY.to_raw() as i64, 2);
        assert_eq!(MaskDrawFlag::MASK_DRAWFLAG_SPLINE.to_raw() as i64, 4);
        assert_eq!(MaskAnimFlag::MASK_ANIMF_EXPAND.to_raw() as i64, 16);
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
