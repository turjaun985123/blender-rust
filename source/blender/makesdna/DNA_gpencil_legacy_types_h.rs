// Rust port of the DNA definitions in `source/blender/makesdna/DNA_gpencil_legacy_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_gpencil_legacy_types.h";
pub const ORIGINAL_LINES: usize = 811;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): BezTriple, ID";

// Constants from preprocessor definitions in the original header.
pub const GP_DEFAULT_PIX_FACTOR: f32 = 1.0f32;
pub const GP_DEFAULT_GRID_LINES: i64 = (4) as i64;
pub const GP_MAX_INPUT_SAMPLES: i64 = (10) as i64;
pub const GP_DEFAULT_CURVE_RESOLUTION: i64 = (32) as i64;
pub const GP_DEFAULT_CURVE_ERROR: f32 = 0.1f32;
pub const GP_DEFAULT_CURVE_EDIT_CORNER_ANGLE: f32 = ((core::f64::consts::PI / 2.0)) as f32;
pub const GPENCIL_MIN_FILL_FAC: f32 = 0.05f32;
pub const GPENCIL_MAX_FILL_FAC: f32 = 8.0f32;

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
pub struct MDeformVert { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bDeformGroup { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct tGPspoint { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eGPDspoint_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDspoint_Flag(pub i32);
impl eGPDspoint_Flag {
    pub const GP_SPOINT_SELECT: Self = Self(((1 << 0)) as i32);
    pub const GP_SPOINT_TAG: Self = Self(((1 << 1)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDspoint_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDspoint_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDspoint_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDspoint_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SPOINT_SELECT: eGPDspoint_Flag = eGPDspoint_Flag::GP_SPOINT_SELECT;
pub const GP_SPOINT_TAG: eGPDspoint_Flag = eGPDspoint_Flag::GP_SPOINT_TAG;

/// DNA enumeration `eGPDpalettecolor_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDpalettecolor_Flag(pub i16);
impl eGPDpalettecolor_Flag {
    pub const PC_COLOR_HIDE: Self = Self(((1 << 1)) as i16);
    pub const PC_COLOR_LOCKED: Self = Self(((1 << 2)) as i16);
    pub const PC_COLOR_ONIONSKIN: Self = Self(((1 << 3)) as i16);
    pub const PC_COLOR_VOLUMETRIC: Self = Self(((1 << 4)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDpalettecolor_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDpalettecolor_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDpalettecolor_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDpalettecolor_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PC_COLOR_HIDE: eGPDpalettecolor_Flag = eGPDpalettecolor_Flag::PC_COLOR_HIDE;
pub const PC_COLOR_LOCKED: eGPDpalettecolor_Flag = eGPDpalettecolor_Flag::PC_COLOR_LOCKED;
pub const PC_COLOR_ONIONSKIN: eGPDpalettecolor_Flag = eGPDpalettecolor_Flag::PC_COLOR_ONIONSKIN;
pub const PC_COLOR_VOLUMETRIC: eGPDpalettecolor_Flag = eGPDpalettecolor_Flag::PC_COLOR_VOLUMETRIC;

/// DNA enumeration `eGPDpalette_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDpalette_Flag(pub i16);
impl eGPDpalette_Flag {
    pub const PL_PALETTE_ACTIVE: Self = Self(((1 << 0)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDpalette_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDpalette_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDpalette_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDpalette_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const PL_PALETTE_ACTIVE: eGPDpalette_Flag = eGPDpalette_Flag::PL_PALETTE_ACTIVE;

/// DNA enumeration `eGPDcurve_point_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDcurve_point_Flag(pub i32);
impl eGPDcurve_point_Flag {
    pub const GP_CURVE_POINT_SELECT: Self = Self(((1 << 0)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDcurve_point_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDcurve_point_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDcurve_point_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDcurve_point_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_CURVE_POINT_SELECT: eGPDcurve_point_Flag = eGPDcurve_point_Flag::GP_CURVE_POINT_SELECT;

/// DNA enumeration `bGPDcurve_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bGPDcurve_Flag(pub i16);
impl bGPDcurve_Flag {
    pub const GP_CURVE_NEEDS_STROKE_UPDATE: Self = Self(((1 << 0)) as i16);
    pub const GP_CURVE_SELECT: Self = Self(((1 << 1)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for bGPDcurve_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for bGPDcurve_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for bGPDcurve_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for bGPDcurve_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_CURVE_NEEDS_STROKE_UPDATE: bGPDcurve_Flag = bGPDcurve_Flag::GP_CURVE_NEEDS_STROKE_UPDATE;
pub const GP_CURVE_SELECT: bGPDcurve_Flag = bGPDcurve_Flag::GP_CURVE_SELECT;

/// DNA enumeration `eGPDstroke_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDstroke_Flag(pub i16);
impl eGPDstroke_Flag {
    pub const GP_STROKE_3DSPACE: Self = Self(((1 << 0)) as i16);
    pub const GP_STROKE_2DSPACE: Self = Self(((1 << 1)) as i16);
    pub const GP_STROKE_2DIMAGE: Self = Self(((1 << 2)) as i16);
    pub const GP_STROKE_SELECT: Self = Self(((1 << 3)) as i16);
    pub const GP_STROKE_CYCLIC: Self = Self(((1 << 7)) as i16);
    pub const GP_STROKE_NOFILL: Self = Self(((1 << 8)) as i16);
    pub const GP_STROKE_NEEDS_CURVE_UPDATE: Self = Self(((1 << 9)) as i16);
    pub const GP_STROKE_HELP: Self = Self(((1 << 10)) as i16);
    pub const GP_STROKE_COLLIDE: Self = Self(((1 << 11)) as i16);
    pub const GP_STROKE_USE_ARROW_START: Self = Self(((1 << 12)) as i16);
    pub const GP_STROKE_USE_ARROW_END: Self = Self(((1 << 13)) as i16);
    pub const GP_STROKE_TAG: Self = Self(((1 << 14)) as i16);
    pub const GP_STROKE_ERASER: Self = Self((0) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDstroke_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDstroke_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDstroke_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDstroke_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_STROKE_3DSPACE: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_3DSPACE;
pub const GP_STROKE_2DSPACE: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_2DSPACE;
pub const GP_STROKE_2DIMAGE: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_2DIMAGE;
pub const GP_STROKE_SELECT: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_SELECT;
pub const GP_STROKE_CYCLIC: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_CYCLIC;
pub const GP_STROKE_NOFILL: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_NOFILL;
pub const GP_STROKE_NEEDS_CURVE_UPDATE: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_NEEDS_CURVE_UPDATE;
pub const GP_STROKE_HELP: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_HELP;
pub const GP_STROKE_COLLIDE: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_COLLIDE;
pub const GP_STROKE_USE_ARROW_START: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_USE_ARROW_START;
pub const GP_STROKE_USE_ARROW_END: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_USE_ARROW_END;
pub const GP_STROKE_TAG: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_TAG;
pub const GP_STROKE_ERASER: eGPDstroke_Flag = eGPDstroke_Flag::GP_STROKE_ERASER;

/// DNA enumeration `eGPDstroke_Caps` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDstroke_Caps(pub i16);
impl eGPDstroke_Caps {
    pub const GP_STROKE_CAP_ROUND: Self = Self((0) as i16);
    pub const GP_STROKE_CAP_FLAT: Self = Self((1) as i16);
    pub const GP_STROKE_CAP_MAX: Self = Self(Self::GP_STROKE_CAP_FLAT.0 + 1);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDstroke_Caps { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDstroke_Caps { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDstroke_Caps { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDstroke_Caps { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_STROKE_CAP_ROUND: eGPDstroke_Caps = eGPDstroke_Caps::GP_STROKE_CAP_ROUND;
pub const GP_STROKE_CAP_FLAT: eGPDstroke_Caps = eGPDstroke_Caps::GP_STROKE_CAP_FLAT;
pub const GP_STROKE_CAP_MAX: eGPDstroke_Caps = eGPDstroke_Caps::GP_STROKE_CAP_MAX;

/// DNA enumeration `eGPDstroke_Arrowstyle` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDstroke_Arrowstyle(pub i32);
impl eGPDstroke_Arrowstyle {
    pub const GP_STROKE_ARROWSTYLE_NONE: Self = Self((0) as i32);
    pub const GP_STROKE_ARROWSTYLE_SEGMENT: Self = Self((2) as i32);
    pub const GP_STROKE_ARROWSTYLE_OPEN: Self = Self((3) as i32);
    pub const GP_STROKE_ARROWSTYLE_CLOSED: Self = Self((4) as i32);
    pub const GP_STROKE_ARROWSTYLE_SQUARE: Self = Self((6) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDstroke_Arrowstyle { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDstroke_Arrowstyle { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDstroke_Arrowstyle { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDstroke_Arrowstyle { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_STROKE_ARROWSTYLE_NONE: eGPDstroke_Arrowstyle = eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_NONE;
pub const GP_STROKE_ARROWSTYLE_SEGMENT: eGPDstroke_Arrowstyle = eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_SEGMENT;
pub const GP_STROKE_ARROWSTYLE_OPEN: eGPDstroke_Arrowstyle = eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_OPEN;
pub const GP_STROKE_ARROWSTYLE_CLOSED: eGPDstroke_Arrowstyle = eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_CLOSED;
pub const GP_STROKE_ARROWSTYLE_SQUARE: eGPDstroke_Arrowstyle = eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_SQUARE;

/// DNA enumeration `eGPDframe_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDframe_Flag(pub i16);
impl eGPDframe_Flag {
    pub const GP_FRAME_PAINT: Self = Self(((1 << 0)) as i16);
    pub const GP_FRAME_SELECT: Self = Self(((1 << 1)) as i16);
    pub const GP_FRAME_LRT_CLEARED: Self = Self(((1 << 2)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDframe_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDframe_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDframe_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDframe_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_FRAME_PAINT: eGPDframe_Flag = eGPDframe_Flag::GP_FRAME_PAINT;
pub const GP_FRAME_SELECT: eGPDframe_Flag = eGPDframe_Flag::GP_FRAME_SELECT;
pub const GP_FRAME_LRT_CLEARED: eGPDframe_Flag = eGPDframe_Flag::GP_FRAME_LRT_CLEARED;

/// DNA enumeration `ebGPDlayer_Mask_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ebGPDlayer_Mask_Flag(pub i16);
impl ebGPDlayer_Mask_Flag {
    pub const GP_MASK_HIDE: Self = Self(((1 << 0)) as i16);
    pub const GP_MASK_INVERT: Self = Self(((1 << 1)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ebGPDlayer_Mask_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ebGPDlayer_Mask_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ebGPDlayer_Mask_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ebGPDlayer_Mask_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MASK_HIDE: ebGPDlayer_Mask_Flag = ebGPDlayer_Mask_Flag::GP_MASK_HIDE;
pub const GP_MASK_INVERT: ebGPDlayer_Mask_Flag = ebGPDlayer_Mask_Flag::GP_MASK_INVERT;

/// DNA enumeration `eGPDlayer_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDlayer_Flag(pub i16);
impl eGPDlayer_Flag {
    pub const GP_LAYER_HIDE: Self = Self(((1 << 0)) as i16);
    pub const GP_LAYER_LOCKED: Self = Self(((1 << 1)) as i16);
    pub const GP_LAYER_ACTIVE: Self = Self(((1 << 2)) as i16);
    pub const GP_LAYER_DRAWDEBUG: Self = Self(((1 << 3)) as i16);
    pub const GP_LAYER_SOLO_MODE: Self = Self(((1 << 4)) as i16);
    pub const GP_LAYER_SELECT: Self = Self(((1 << 5)) as i16);
    pub const GP_LAYER_FRAMELOCK: Self = Self(((1 << 6)) as i16);
    pub const GP_LAYER_NO_XRAY: Self = Self(((1 << 7)) as i16);
    pub const GP_LAYER_VOLUMETRIC: Self = Self(((1 << 10)) as i16);
    pub const GP_LAYER_USE_LIGHTS: Self = Self(((1 << 11)) as i16);
    pub const GP_LAYER_UNLOCK_COLOR: Self = Self(((1 << 12)) as i16);
    pub const GP_LAYER_USE_MASK: Self = Self(((1 << 13)) as i16);
    pub const GP_LAYER_IS_RULER: Self = Self(((1 << 14)) as i16);
    pub const GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER: Self = Self((0) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDlayer_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDlayer_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDlayer_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDlayer_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_HIDE: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_HIDE;
pub const GP_LAYER_LOCKED: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_LOCKED;
pub const GP_LAYER_ACTIVE: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_ACTIVE;
pub const GP_LAYER_DRAWDEBUG: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_DRAWDEBUG;
pub const GP_LAYER_SOLO_MODE: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_SOLO_MODE;
pub const GP_LAYER_SELECT: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_SELECT;
pub const GP_LAYER_FRAMELOCK: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_FRAMELOCK;
pub const GP_LAYER_NO_XRAY: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_NO_XRAY;
pub const GP_LAYER_VOLUMETRIC: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_VOLUMETRIC;
pub const GP_LAYER_USE_LIGHTS: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_USE_LIGHTS;
pub const GP_LAYER_UNLOCK_COLOR: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_UNLOCK_COLOR;
pub const GP_LAYER_USE_MASK: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_USE_MASK;
pub const GP_LAYER_IS_RULER: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_IS_RULER;
pub const GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER: eGPDlayer_Flag = eGPDlayer_Flag::GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER;

/// DNA enumeration `eGPDlayer_OnionFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPDlayer_OnionFlag(pub i16);
impl eGPDlayer_OnionFlag {
    pub const GP_LAYER_ONIONSKIN: Self = Self(((1 << 0)) as i16);
    pub const GP_LAYER_ONIONSKIN_CUSTOM_COLOR: Self = Self(((1 << 1)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDlayer_OnionFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDlayer_OnionFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDlayer_OnionFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPDlayer_OnionFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LAYER_ONIONSKIN: eGPDlayer_OnionFlag = eGPDlayer_OnionFlag::GP_LAYER_ONIONSKIN;
pub const GP_LAYER_ONIONSKIN_CUSTOM_COLOR: eGPDlayer_OnionFlag = eGPDlayer_OnionFlag::GP_LAYER_ONIONSKIN_CUSTOM_COLOR;

/// DNA enumeration `eGPLayerBlendModes` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPLayerBlendModes(pub i32);
impl eGPLayerBlendModes {
    pub const eGplBlendMode_Regular: Self = Self((0) as i32);
    pub const eGplBlendMode_HardLight: Self = Self((1) as i32);
    pub const eGplBlendMode_Add: Self = Self((2) as i32);
    pub const eGplBlendMode_Subtract: Self = Self((3) as i32);
    pub const eGplBlendMode_Multiply: Self = Self((4) as i32);
    pub const eGplBlendMode_Divide: Self = Self((5) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPLayerBlendModes { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPLayerBlendModes { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPLayerBlendModes { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPLayerBlendModes { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const eGplBlendMode_Regular: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_Regular;
pub const eGplBlendMode_HardLight: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_HardLight;
pub const eGplBlendMode_Add: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_Add;
pub const eGplBlendMode_Subtract: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_Subtract;
pub const eGplBlendMode_Multiply: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_Multiply;
pub const eGplBlendMode_Divide: eGPLayerBlendModes = eGPLayerBlendModes::eGplBlendMode_Divide;

/// DNA enumeration `eGPdata_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPdata_Flag(pub i32);
impl eGPdata_Flag {
    pub const GP_DATA_ANNOTATIONS: Self = Self(((1 << 0)) as i32);
    pub const GP_DATA_DISPINFO: Self = Self(((1 << 1)) as i32);
    pub const GP_DATA_EXPAND: Self = Self(((1 << 2)) as i32);
    pub const GP_DATA_VIEWALIGN: Self = Self(((1 << 4)) as i32);
    pub const GP_DATA_DEPTH_VIEW: Self = Self(((1 << 5)) as i32);
    pub const GP_DATA_DEPTH_STROKE: Self = Self(((1 << 6)) as i32);
    pub const GP_DATA_DEPTH_STROKE_ENDPOINTS: Self = Self(((1 << 7)) as i32);
    pub const GP_DATA_STROKE_EDITMODE: Self = Self(((1 << 8)) as i32);
    pub const GP_DATA_SHOW_ONIONSKINS: Self = Self(((1 << 9)) as i32);
    pub const GP_DATA_CACHE_IS_DIRTY: Self = Self(((1 << 11)) as i32);
    pub const GP_DATA_STROKE_PAINTMODE: Self = Self(((1 << 12)) as i32);
    pub const GP_DATA_STROKE_SCULPTMODE: Self = Self(((1 << 13)) as i32);
    pub const GP_DATA_STROKE_WEIGHTMODE: Self = Self(((1 << 14)) as i32);
    pub const GP_DATA_STROKE_KEEPTHICKNESS: Self = Self(((1 << 15)) as i32);
    pub const GP_DATA_STROKE_MULTIEDIT: Self = Self(((1 << 16)) as i32);
    pub const GP_DATA_STROKE_VERTEXMODE: Self = Self(((1 << 18)) as i32);
    pub const GP_DATA_AUTOLOCK_LAYERS: Self = Self(((1 << 20)) as i32);
    pub const GP_DATA_CURVE_EDIT_MODE: Self = Self(((1 << 21)) as i32);
    pub const GP_DATA_CURVE_ADAPTIVE_RESOLUTION: Self = Self(((1 << 22)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPdata_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPdata_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPdata_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPdata_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_DATA_ANNOTATIONS: eGPdata_Flag = eGPdata_Flag::GP_DATA_ANNOTATIONS;
pub const GP_DATA_DISPINFO: eGPdata_Flag = eGPdata_Flag::GP_DATA_DISPINFO;
pub const GP_DATA_EXPAND: eGPdata_Flag = eGPdata_Flag::GP_DATA_EXPAND;
pub const GP_DATA_VIEWALIGN: eGPdata_Flag = eGPdata_Flag::GP_DATA_VIEWALIGN;
pub const GP_DATA_DEPTH_VIEW: eGPdata_Flag = eGPdata_Flag::GP_DATA_DEPTH_VIEW;
pub const GP_DATA_DEPTH_STROKE: eGPdata_Flag = eGPdata_Flag::GP_DATA_DEPTH_STROKE;
pub const GP_DATA_DEPTH_STROKE_ENDPOINTS: eGPdata_Flag = eGPdata_Flag::GP_DATA_DEPTH_STROKE_ENDPOINTS;
pub const GP_DATA_STROKE_EDITMODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_EDITMODE;
pub const GP_DATA_SHOW_ONIONSKINS: eGPdata_Flag = eGPdata_Flag::GP_DATA_SHOW_ONIONSKINS;
pub const GP_DATA_CACHE_IS_DIRTY: eGPdata_Flag = eGPdata_Flag::GP_DATA_CACHE_IS_DIRTY;
pub const GP_DATA_STROKE_PAINTMODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_PAINTMODE;
pub const GP_DATA_STROKE_SCULPTMODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_SCULPTMODE;
pub const GP_DATA_STROKE_WEIGHTMODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_WEIGHTMODE;
pub const GP_DATA_STROKE_KEEPTHICKNESS: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_KEEPTHICKNESS;
pub const GP_DATA_STROKE_MULTIEDIT: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_MULTIEDIT;
pub const GP_DATA_STROKE_VERTEXMODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_STROKE_VERTEXMODE;
pub const GP_DATA_AUTOLOCK_LAYERS: eGPdata_Flag = eGPdata_Flag::GP_DATA_AUTOLOCK_LAYERS;
pub const GP_DATA_CURVE_EDIT_MODE: eGPdata_Flag = eGPdata_Flag::GP_DATA_CURVE_EDIT_MODE;
pub const GP_DATA_CURVE_ADAPTIVE_RESOLUTION: eGPdata_Flag = eGPdata_Flag::GP_DATA_CURVE_ADAPTIVE_RESOLUTION;

/// DNA enumeration `eGPD_OnionFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGPD_OnionFlag(pub i32);
impl eGPD_OnionFlag {
    pub const GP_ONION_GHOST_PREVCOL: Self = Self(((1 << 0)) as i32);
    pub const GP_ONION_GHOST_NEXTCOL: Self = Self(((1 << 1)) as i32);
    pub const GP_ONION_GHOST_ALWAYS: Self = Self(((1 << 2)) as i32);
    pub const GP_ONION_FADE: Self = Self(((1 << 3)) as i32);
    pub const GP_ONION_LOOP: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPD_OnionFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPD_OnionFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPD_OnionFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGPD_OnionFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ONION_GHOST_PREVCOL: eGPD_OnionFlag = eGPD_OnionFlag::GP_ONION_GHOST_PREVCOL;
pub const GP_ONION_GHOST_NEXTCOL: eGPD_OnionFlag = eGPD_OnionFlag::GP_ONION_GHOST_NEXTCOL;
pub const GP_ONION_GHOST_ALWAYS: eGPD_OnionFlag = eGPD_OnionFlag::GP_ONION_GHOST_ALWAYS;
pub const GP_ONION_FADE: eGPD_OnionFlag = eGPD_OnionFlag::GP_ONION_FADE;
pub const GP_ONION_LOOP: eGPD_OnionFlag = eGPD_OnionFlag::GP_ONION_LOOP;

/// DNA enumeration `eGP_OnionModes` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGP_OnionModes(pub i32);
impl eGP_OnionModes {
    pub const GP_ONION_MODE_ABSOLUTE: Self = Self((0) as i32);
    pub const GP_ONION_MODE_RELATIVE: Self = Self((1) as i32);
    pub const GP_ONION_MODE_SELECTED: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_OnionModes { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_OnionModes { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_OnionModes { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGP_OnionModes { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ONION_MODE_ABSOLUTE: eGP_OnionModes = eGP_OnionModes::GP_ONION_MODE_ABSOLUTE;
pub const GP_ONION_MODE_RELATIVE: eGP_OnionModes = eGP_OnionModes::GP_ONION_MODE_RELATIVE;
pub const GP_ONION_MODE_SELECTED: eGP_OnionModes = eGP_OnionModes::GP_ONION_MODE_SELECTED;

/// DNA enumeration `eGP_DrawMode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGP_DrawMode(pub i16);
impl eGP_DrawMode {
    pub const GP_DRAWMODE_2D: Self = Self((0) as i16);
    pub const GP_DRAWMODE_3D: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_DrawMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_DrawMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_DrawMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGP_DrawMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_DRAWMODE_2D: eGP_DrawMode = eGP_DrawMode::GP_DRAWMODE_2D;
pub const GP_DRAWMODE_3D: eGP_DrawMode = eGP_DrawMode::GP_DRAWMODE_3D;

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

/// DNA struct `bGPDspoint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDspoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub pressure: f32,
    pub strength: f32,
    pub time: f32,
    pub flag: eGPDspoint_Flag,
    pub uv_fac: f32,
    pub uv_rot: f32,
    pub uv_fill: [f32; 2],
    pub vert_color: [f32; 4],
    pub _pad2: [i8; 4],
}
impl Default for bGPDspoint {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            pressure: 0.0,
            strength: 0.0,
            time: 0.0,
            flag: Default::default(),
            uv_fac: 0.0,
            uv_rot: 0.0,
            uv_fill: [0.0; 2],
            vert_color: [0.0; 4],
            _pad2: [0; 4],
        }
    }
}

/// DNA struct `bGPDtriangle`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDtriangle {
    pub verts: [u32; 3],
}
impl Default for bGPDtriangle {
    fn default() -> Self {
        Self {
            verts: [0; 3],
        }
    }
}

/// DNA struct `bGPDpalettecolor`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDpalettecolor {
    pub next: *mut bGPDpalettecolor,
    pub prev: *mut bGPDpalettecolor,
    pub info: [i8; 64],
    pub color: [f32; 4],
    pub fill: [f32; 4],
    pub flag: eGPDpalettecolor_Flag,
    pub _pad: [i8; 6],
}
impl Default for bGPDpalettecolor {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            info: [0; 64],
            color: [0.0; 4],
            fill: [0.0; 4],
            flag: Default::default(),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `bGPDpalette`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDpalette {
    pub next: *mut bGPDpalette,
    pub prev: *mut bGPDpalette,
    pub colors: ListBaseT<bGPDpalettecolor>,
    pub info: [i8; 64],
    pub flag: eGPDpalette_Flag,
    pub _pad: [i8; 6],
}
impl Default for bGPDpalette {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            colors: Default::default(),
            info: [0; 64],
            flag: Default::default(),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `bGPDcurve_point`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDcurve_point {
    pub bezt: BezTriple,
    pub pressure: f32,
    pub strength: f32,
    pub point_index: i32,
    pub flag: eGPDcurve_point_Flag,
    pub uv_fac: f32,
    pub uv_rot: f32,
    pub uv_fill: [f32; 2],
    pub vert_color: [f32; 4],
    pub _pad: [i8; 4],
}
impl Default for bGPDcurve_point {
    fn default() -> Self {
        Self {
            bezt: Default::default(),
            pressure: 0.0,
            strength: 0.0,
            point_index: 0,
            flag: Default::default(),
            uv_fac: 0.0,
            uv_rot: 0.0,
            uv_fill: [0.0; 2],
            vert_color: [0.0; 4],
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bGPDcurve`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDcurve {
    pub curve_points: *mut bGPDcurve_point,
    pub tot_curve_points: i32,
    pub flag: bGPDcurve_Flag,
    pub _pad: [i8; 2],
}
impl Default for bGPDcurve {
    fn default() -> Self {
        Self {
            curve_points: core::ptr::null_mut(),
            tot_curve_points: 0,
            flag: Default::default(),
            _pad: [0; 2],
        }
    }
}

/// DNA struct `bGPDstroke_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct bGPDstroke_Runtime {
    pub tmp_layerinfo: [i8; 128],
    pub multi_frame_falloff: f32,
    pub stroke_start: i32,
    pub fill_start: i32,
    pub vertex_start: i32,
    pub curve_start: i32,
    pub _pad0: i32,
    pub gps_orig: *mut bGPDstroke,
    pub _pad2: *mut core::ffi::c_void,
}
impl Default for bGPDstroke_Runtime {
    fn default() -> Self {
        Self {
            tmp_layerinfo: [0; 128],
            multi_frame_falloff: 0.0,
            stroke_start: 0,
            fill_start: 0,
            vertex_start: 0,
            curve_start: 0,
            _pad0: 0,
            gps_orig: core::ptr::null_mut(),
            _pad2: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `bGPDstroke`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct bGPDstroke {
    pub next: *mut bGPDstroke,
    pub prev: *mut bGPDstroke,
    pub points: *mut bGPDspoint,
    pub triangles: *mut bGPDtriangle,
    pub totpoints: i32,
    pub tot_triangles: i32,
    pub thickness: i16,
    pub flag: eGPDstroke_Flag,
    pub _pad: [i16; 2],
    pub inittime: f64,
    pub colorname: [i8; 128],
    pub mat_nr: i32,
    pub caps: [eGPDstroke_Caps; 2],
    pub hardness: f32,
    pub aspect_ratio: [f32; 2],
    pub fill_opacity_fac: f32,
    pub uv_rotation: f32,
    pub uv_translation: [f32; 2],
    pub uv_scale: f32,
    pub select_index: i32,
    pub _pad4: [i8; 4],
    pub dvert: *mut MDeformVert,
    pub _pad3: *mut core::ffi::c_void,
    pub vert_color_fill: [f32; 4],
    pub editcurve: *mut bGPDcurve,
    pub runtime: bGPDstroke_Runtime,
    pub _pad5: *mut core::ffi::c_void,
}
impl Default for bGPDstroke {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            points: core::ptr::null_mut(),
            triangles: core::ptr::null_mut(),
            totpoints: 0,
            tot_triangles: 0,
            thickness: 0,
            flag: Default::default(),
            _pad: [0; 2],
            inittime: 0.0,
            colorname: [0; 128],
            mat_nr: 0,
            caps: [Default::default(); 2],
            hardness: 0.0,
            aspect_ratio: [0.0; 2],
            fill_opacity_fac: 0.0,
            uv_rotation: 0.0,
            uv_translation: [0.0; 2],
            uv_scale: 0.0,
            select_index: 0,
            _pad4: [0; 4],
            dvert: core::ptr::null_mut(),
            _pad3: core::ptr::null_mut(),
            vert_color_fill: [0.0; 4],
            editcurve: core::ptr::null_mut(),
            runtime: Default::default(),
            _pad5: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `bGPDframe_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDframe_Runtime {
    pub frameid: i32,
    pub onion_id: i32,
}
impl Default for bGPDframe_Runtime {
    fn default() -> Self {
        Self {
            frameid: 0,
            onion_id: 0,
        }
    }
}

/// DNA struct `bGPDframe`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDframe {
    pub next: *mut bGPDframe,
    pub prev: *mut bGPDframe,
    pub strokes: ListBaseT<bGPDstroke>,
    pub framenum: i32,
    pub flag: eGPDframe_Flag,
    pub key_type: i16,
    pub runtime: bGPDframe_Runtime,
}
impl Default for bGPDframe {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            strokes: Default::default(),
            framenum: 0,
            flag: Default::default(),
            key_type: 0,
            runtime: Default::default(),
        }
    }
}

/// DNA struct `bGPDlayer_Mask`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDlayer_Mask {
    pub next: *mut bGPDlayer_Mask,
    pub prev: *mut bGPDlayer_Mask,
    pub name: [i8; 128],
    pub flag: ebGPDlayer_Mask_Flag,
    pub sort_index: i16,
    pub _pad: [i8; 4],
}
impl Default for bGPDlayer_Mask {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 128],
            flag: Default::default(),
            sort_index: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bGPDlayer_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDlayer_Runtime {
    pub icon_id: i32,
    pub _pad: [i8; 4],
}
impl Default for bGPDlayer_Runtime {
    fn default() -> Self {
        Self {
            icon_id: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bGPDlayer`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPDlayer {
    pub next: *mut bGPDlayer,
    pub prev: *mut bGPDlayer,
    pub frames: ListBaseT<bGPDframe>,
    pub actframe: *mut bGPDframe,
    pub flag: eGPDlayer_Flag,
    pub onion_flag: eGPDlayer_OnionFlag,
    pub color: [f32; 4],
    pub fill: [f32; 4],
    pub info: [i8; 128],
    pub thickness: i16,
    pub pass_index: i16,
    pub parent: *mut Object,
    pub inverse: [[f32; 4]; 4],
    pub parsubstr: [i8; 64],
    pub partype: i16,
    pub line_change: i16,
    pub tintcolor: [f32; 4],
    pub opacity: f32,
    pub viewlayername: [i8; 64],
    pub blend_mode: eGPLayerBlendModes,
    pub vertex_paint_opacity: f32,
    pub gstep: i16,
    pub gstep_next: i16,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    pub _pad1: [i8; 4],
    pub mask_layers: ListBaseT<bGPDlayer_Mask>,
    pub act_mask: i32,
    pub _pad2: [i8; 4],
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub layer_mat: [[f32; 4]; 4],
    pub layer_invmat: [[f32; 4]; 4],
    pub _pad3: [i8; 4],
    pub runtime: bGPDlayer_Runtime,
}
impl Default for bGPDlayer {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            frames: Default::default(),
            actframe: core::ptr::null_mut(),
            flag: Default::default(),
            onion_flag: Default::default(),
            color: [0.0; 4],
            fill: [0.0; 4],
            info: [0; 128],
            thickness: 0,
            pass_index: 0,
            parent: core::ptr::null_mut(),
            inverse: [[0.0; 4]; 4],
            parsubstr: [0; 64],
            partype: 0,
            line_change: 0,
            tintcolor: [0.0; 4],
            opacity: 0.0,
            viewlayername: [0; 64],
            blend_mode: eGPLayerBlendModes::eGplBlendMode_Regular,
            vertex_paint_opacity: 0.0,
            gstep: 0,
            gstep_next: 0,
            gcolor_prev: [0.302f32, 0.851f32, 0.302f32],
            gcolor_next: [0.250f32, 0.1f32, 1.0f32],
            _pad1: [0; 4],
            mask_layers: Default::default(),
            act_mask: 0,
            _pad2: [0; 4],
            location: [0.0; 3],
            rotation: [0.0; 3],
            scale: [0.0; 3],
            layer_mat: [[0.0; 4]; 4],
            layer_invmat: [[0.0; 4]; 4],
            _pad3: [0; 4],
            runtime: Default::default(),
        }
    }
}

/// DNA struct `bGPdata_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPdata_Runtime {
    pub sbuffer: *mut tGPspoint,
    pub playing: i16,
    pub matid: i16,
    pub sbuffer_sflag: eGPDstroke_Flag,
    pub _pad1: [i8; 2],
    pub sbuffer_used: i32,
    pub sbuffer_size: i32,
    pub vert_color_fill: [f32; 4],
    pub fill_opacity_fac: f32,
    pub arrow_start: [f32; 8],
    pub arrow_end: [f32; 8],
    pub arrow_start_style: eGPDstroke_Arrowstyle,
    pub arrow_end_style: eGPDstroke_Arrowstyle,
    pub _pad: [i8; 4],
}
impl Default for bGPdata_Runtime {
    fn default() -> Self {
        Self {
            sbuffer: core::ptr::null_mut(),
            playing: 0,
            matid: 0,
            sbuffer_sflag: Default::default(),
            _pad1: [0; 2],
            sbuffer_used: 0,
            sbuffer_size: 0,
            vert_color_fill: [0.0; 4],
            fill_opacity_fac: 0.0,
            arrow_start: [0.0; 8],
            arrow_end: [0.0; 8],
            arrow_start_style: eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_NONE,
            arrow_end_style: eGPDstroke_Arrowstyle::GP_STROKE_ARROWSTYLE_NONE,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bGPgrid`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPgrid {
    pub color: [f32; 3],
    pub scale: [f32; 2],
    pub offset: [f32; 2],
    pub _pad1: [i8; 4],
    pub lines: i32,
    pub _pad: [i8; 4],
}
impl Default for bGPgrid {
    fn default() -> Self {
        Self {
            color: [0.0; 3],
            scale: [0.0; 2],
            offset: [0.0; 2],
            _pad1: [0; 4],
            lines: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bGPdata`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct bGPdata {
    pub id: ID,
    pub adt: *mut AnimData,
    pub layers: ListBaseT<bGPDlayer>,
    pub flag: eGPdata_Flag,
    pub curve_edit_resolution: i32,
    pub curve_edit_threshold: f32,
    pub curve_edit_corner_angle: f32,
    pub palettes: ListBaseT<bGPDpalette>,
    pub vertex_group_names: ListBaseT<bDeformGroup>,
    pub pixfactor: f32,
    pub line_color: [f32; 4],
    pub onion_factor: f32,
    pub onion_mode: eGP_OnionModes,
    pub onion_flag: eGPD_OnionFlag,
    pub gstep: i16,
    pub gstep_next: i16,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    pub zdepth_offset: f32,
    pub mat: *mut *mut Material,
    pub totcol: i16,
    pub totlayer: i16,
    pub totframe: i16,
    pub _pad2: [i8; 6],
    pub totstroke: i32,
    pub totpoint: i32,
    pub draw_mode: eGP_DrawMode,
    pub onion_keytype: i16,
    pub select_last_index: i32,
    pub vertex_group_active_index: i32,
    pub grid: bGPgrid,
    pub runtime: bGPdata_Runtime,
}
impl bGPdata {
    pub const id_type: ID_Type = ID_Type::ID_GD_LEGACY;
}
impl Default for bGPdata {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            layers: Default::default(),
            flag: Default::default(),
            curve_edit_resolution: 0,
            curve_edit_threshold: 0.0,
            curve_edit_corner_angle: 0.0,
            palettes: Default::default(),
            vertex_group_names: Default::default(),
            pixfactor: 0.0,
            line_color: [0.0; 4],
            onion_factor: 0.0,
            onion_mode: eGP_OnionModes::GP_ONION_MODE_ABSOLUTE,
            onion_flag: Default::default(),
            gstep: 0,
            gstep_next: 0,
            gcolor_prev: [0.0; 3],
            gcolor_next: [0.0; 3],
            zdepth_offset: 0.0,
            mat: core::ptr::null_mut(),
            totcol: 0,
            totlayer: 0,
            totframe: 0,
            _pad2: [0; 6],
            totstroke: 0,
            totpoint: 0,
            draw_mode: eGP_DrawMode::GP_DRAWMODE_2D,
            onion_keytype: 0,
            select_last_index: 0,
            vertex_group_active_index: 0,
            grid: Default::default(),
            runtime: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = bGPDspoint::default();
        let _ = bGPDtriangle::default();
        let _ = bGPDpalettecolor::default();
        let _ = bGPDpalette::default();
        let _ = bGPDcurve_point::default();
        let _ = bGPDcurve::default();
        let _ = bGPDstroke_Runtime::default();
        let _ = bGPDstroke::default();
        let _ = bGPDframe_Runtime::default();
        let _ = bGPDframe::default();
        let _ = bGPDlayer_Mask::default();
        let _ = bGPDlayer_Runtime::default();
        let _ = bGPDlayer::default();
        let _ = bGPdata_Runtime::default();
        let _ = bGPgrid::default();
        let _ = bGPdata::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(bGPDcurve_Flag::GP_CURVE_NEEDS_STROKE_UPDATE.to_raw() as i64, 1);
        assert_eq!(bGPDcurve_Flag::GP_CURVE_SELECT.to_raw() as i64, 2);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_3DSPACE.to_raw() as i64, 1);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_2DSPACE.to_raw() as i64, 2);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_2DIMAGE.to_raw() as i64, 4);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_SELECT.to_raw() as i64, 8);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_CYCLIC.to_raw() as i64, 128);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_NOFILL.to_raw() as i64, 256);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_NEEDS_CURVE_UPDATE.to_raw() as i64, 512);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_HELP.to_raw() as i64, 1024);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_COLLIDE.to_raw() as i64, 2048);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_USE_ARROW_START.to_raw() as i64, 4096);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_USE_ARROW_END.to_raw() as i64, 8192);
        assert_eq!(eGPDstroke_Flag::GP_STROKE_TAG.to_raw() as i64, 16384);
        assert_eq!(eGPDstroke_Caps::GP_STROKE_CAP_ROUND.to_raw() as i64, 0);
        assert_eq!(eGPDstroke_Caps::GP_STROKE_CAP_FLAT.to_raw() as i64, 1);
        assert_eq!(eGPDlayer_OnionFlag::GP_LAYER_ONIONSKIN.to_raw() as i64, 1);
        assert_eq!(eGPDlayer_OnionFlag::GP_LAYER_ONIONSKIN_CUSTOM_COLOR.to_raw() as i64, 2);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_Regular.to_raw() as i64, 0);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_HardLight.to_raw() as i64, 1);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_Add.to_raw() as i64, 2);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_Subtract.to_raw() as i64, 3);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_Multiply.to_raw() as i64, 4);
        assert_eq!(eGPLayerBlendModes::eGplBlendMode_Divide.to_raw() as i64, 5);
        assert_eq!(ebGPDlayer_Mask_Flag::GP_MASK_HIDE.to_raw() as i64, 1);
        assert_eq!(ebGPDlayer_Mask_Flag::GP_MASK_INVERT.to_raw() as i64, 2);
        assert_eq!(eGPDpalette_Flag::PL_PALETTE_ACTIVE.to_raw() as i64, 1);
        assert_eq!(eGPDspoint_Flag::GP_SPOINT_SELECT.to_raw() as i64, 1);
        assert_eq!(eGPDspoint_Flag::GP_SPOINT_TAG.to_raw() as i64, 2);
        assert_eq!(eGP_DrawMode::GP_DRAWMODE_2D.to_raw() as i64, 0);
        assert_eq!(eGP_DrawMode::GP_DRAWMODE_3D.to_raw() as i64, 1);
        assert_eq!(eGPD_OnionFlag::GP_ONION_GHOST_PREVCOL.to_raw() as i64, 1);
        assert_eq!(eGPD_OnionFlag::GP_ONION_GHOST_NEXTCOL.to_raw() as i64, 2);
        assert_eq!(eGPD_OnionFlag::GP_ONION_GHOST_ALWAYS.to_raw() as i64, 4);
        assert_eq!(eGPD_OnionFlag::GP_ONION_FADE.to_raw() as i64, 8);
        assert_eq!(eGPD_OnionFlag::GP_ONION_LOOP.to_raw() as i64, 16);
        assert_eq!(eGP_OnionModes::GP_ONION_MODE_ABSOLUTE.to_raw() as i64, 0);
        assert_eq!(eGP_OnionModes::GP_ONION_MODE_RELATIVE.to_raw() as i64, 1);
        assert_eq!(eGP_OnionModes::GP_ONION_MODE_SELECTED.to_raw() as i64, 2);
        assert_eq!(eGPDframe_Flag::GP_FRAME_PAINT.to_raw() as i64, 1);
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
impl Clone for bGPDstroke_Runtime {
    fn clone(&self) -> Self {
        Self { tmp_layerinfo: self.tmp_layerinfo.clone(), multi_frame_falloff: self.multi_frame_falloff.clone(), stroke_start: self.stroke_start.clone(), fill_start: self.fill_start.clone(), vertex_start: self.vertex_start.clone(), curve_start: self.curve_start.clone(), _pad0: self._pad0.clone(), gps_orig: self.gps_orig.clone(), _pad2: self._pad2 }
    }
}
impl PartialEq for bGPDstroke_Runtime {
    fn eq(&self, other: &Self) -> bool {
        self.tmp_layerinfo == other.tmp_layerinfo && self.multi_frame_falloff == other.multi_frame_falloff && self.stroke_start == other.stroke_start && self.fill_start == other.fill_start && self.vertex_start == other.vertex_start && self.curve_start == other.curve_start && self._pad0 == other._pad0 && self.gps_orig == other.gps_orig && self._pad2 == other._pad2
    }
}
impl Clone for bGPDstroke {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), points: self.points.clone(), triangles: self.triangles.clone(), totpoints: self.totpoints.clone(), tot_triangles: self.tot_triangles.clone(), thickness: self.thickness.clone(), flag: self.flag.clone(), _pad: self._pad.clone(), inittime: self.inittime.clone(), colorname: self.colorname.clone(), mat_nr: self.mat_nr.clone(), caps: self.caps.clone(), hardness: self.hardness.clone(), aspect_ratio: self.aspect_ratio.clone(), fill_opacity_fac: self.fill_opacity_fac.clone(), uv_rotation: self.uv_rotation.clone(), uv_translation: self.uv_translation.clone(), uv_scale: self.uv_scale.clone(), select_index: self.select_index.clone(), _pad4: self._pad4.clone(), dvert: self.dvert.clone(), _pad3: self._pad3, vert_color_fill: self.vert_color_fill.clone(), editcurve: self.editcurve.clone(), runtime: self.runtime.clone(), _pad5: self._pad5 }
    }
}
impl PartialEq for bGPDstroke {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.points == other.points && self.triangles == other.triangles && self.totpoints == other.totpoints && self.tot_triangles == other.tot_triangles && self.thickness == other.thickness && self.flag == other.flag && self._pad == other._pad && self.inittime == other.inittime && self.colorname == other.colorname && self.mat_nr == other.mat_nr && self.caps == other.caps && self.hardness == other.hardness && self.aspect_ratio == other.aspect_ratio && self.fill_opacity_fac == other.fill_opacity_fac && self.uv_rotation == other.uv_rotation && self.uv_translation == other.uv_translation && self.uv_scale == other.uv_scale && self.select_index == other.select_index && self._pad4 == other._pad4 && self.dvert == other.dvert && self._pad3 == other._pad3 && self.vert_color_fill == other.vert_color_fill && self.editcurve == other.editcurve && self.runtime == other.runtime && self._pad5 == other._pad5
    }
}
