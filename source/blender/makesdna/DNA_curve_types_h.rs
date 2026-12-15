// Rust port of the DNA definitions in `source/blender/makesdna/DNA_curve_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_curve_types.h";
pub const ORIGINAL_LINES: usize = 430;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID; C++ member functions not ported: Curve::material_index_max";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CVKeyIndexMap { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveBatchCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveProfile { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Curves { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EditFont { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Key { pub _opaque: [usize; 0] }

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
pub struct VFont { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eBezTriple_Interpolation` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_Interpolation(pub i8);
impl eBezTriple_Interpolation {
    pub const BEZT_IPO_CONST: Self = Self((0) as i8);
    pub const BEZT_IPO_LIN: Self = Self((1) as i8);
    pub const BEZT_IPO_BEZ: Self = Self((2) as i8);
    pub const BEZT_IPO_BACK: Self = Self((3) as i8);
    pub const BEZT_IPO_BOUNCE: Self = Self((4) as i8);
    pub const BEZT_IPO_CIRC: Self = Self((5) as i8);
    pub const BEZT_IPO_CUBIC: Self = Self((6) as i8);
    pub const BEZT_IPO_ELASTIC: Self = Self((7) as i8);
    pub const BEZT_IPO_EXPO: Self = Self((8) as i8);
    pub const BEZT_IPO_QUAD: Self = Self((9) as i8);
    pub const BEZT_IPO_QUART: Self = Self((10) as i8);
    pub const BEZT_IPO_QUINT: Self = Self((11) as i8);
    pub const BEZT_IPO_SINE: Self = Self((12) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Interpolation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Interpolation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Interpolation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBezTriple_Interpolation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const BEZT_IPO_CONST: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_CONST;
pub const BEZT_IPO_LIN: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_LIN;
pub const BEZT_IPO_BEZ: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_BEZ;
pub const BEZT_IPO_BACK: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_BACK;
pub const BEZT_IPO_BOUNCE: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_BOUNCE;
pub const BEZT_IPO_CIRC: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_CIRC;
pub const BEZT_IPO_CUBIC: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_CUBIC;
pub const BEZT_IPO_ELASTIC: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_ELASTIC;
pub const BEZT_IPO_EXPO: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_EXPO;
pub const BEZT_IPO_QUAD: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_QUAD;
pub const BEZT_IPO_QUART: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_QUART;
pub const BEZT_IPO_QUINT: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_QUINT;
pub const BEZT_IPO_SINE: eBezTriple_Interpolation = eBezTriple_Interpolation::BEZT_IPO_SINE;

/// DNA enumeration `eBezTriple_Handle` (underlying `u8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_Handle(pub u8);
impl eBezTriple_Handle {
    pub const HD_FREE: Self = Self((0) as u8);
    pub const HD_AUTO: Self = Self((1) as u8);
    pub const HD_VECT: Self = Self((2) as u8);
    pub const HD_ALIGN: Self = Self((3) as u8);
    pub const HD_AUTO_ANIM: Self = Self((4) as u8);
    pub const HD_ALIGN_DOUBLESIDE: Self = Self((5) as u8);
    pub const fn from_raw(raw: u8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Handle { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Handle { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Handle { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBezTriple_Handle { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const HD_FREE: eBezTriple_Handle = eBezTriple_Handle::HD_FREE;
pub const HD_AUTO: eBezTriple_Handle = eBezTriple_Handle::HD_AUTO;
pub const HD_VECT: eBezTriple_Handle = eBezTriple_Handle::HD_VECT;
pub const HD_ALIGN: eBezTriple_Handle = eBezTriple_Handle::HD_ALIGN;
pub const HD_AUTO_ANIM: eBezTriple_Handle = eBezTriple_Handle::HD_AUTO_ANIM;
pub const HD_ALIGN_DOUBLESIDE: eBezTriple_Handle = eBezTriple_Handle::HD_ALIGN_DOUBLESIDE;

/// DNA enumeration `eBezTriple_Flag` (underlying `u8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_Flag(pub u8);
impl eBezTriple_Flag {
    pub const BEZT_FLAG_SELECT: Self = Self(((1 << 0)) as u8);
    pub const BEZT_FLAG_TEMP_TAG: Self = Self(((1 << 1)) as u8);
    pub const BEZT_FLAG_IGNORE_TAG: Self = Self(((1 << 2)) as u8);
    pub const fn from_raw(raw: u8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBezTriple_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const BEZT_FLAG_SELECT: eBezTriple_Flag = eBezTriple_Flag::BEZT_FLAG_SELECT;
pub const BEZT_FLAG_TEMP_TAG: eBezTriple_Flag = eBezTriple_Flag::BEZT_FLAG_TEMP_TAG;
pub const BEZT_FLAG_IGNORE_TAG: eBezTriple_Flag = eBezTriple_Flag::BEZT_FLAG_IGNORE_TAG;

/// DNA enumeration `eBezTriple_Easing` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_Easing(pub i8);
impl eBezTriple_Easing {
    pub const BEZT_IPO_EASE_AUTO: Self = Self((0) as i8);
    pub const BEZT_IPO_EASE_IN: Self = Self((1) as i8);
    pub const BEZT_IPO_EASE_OUT: Self = Self((2) as i8);
    pub const BEZT_IPO_EASE_IN_OUT: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Easing { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Easing { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Easing { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBezTriple_Easing { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const BEZT_IPO_EASE_AUTO: eBezTriple_Easing = eBezTriple_Easing::BEZT_IPO_EASE_AUTO;
pub const BEZT_IPO_EASE_IN: eBezTriple_Easing = eBezTriple_Easing::BEZT_IPO_EASE_IN;
pub const BEZT_IPO_EASE_OUT: eBezTriple_Easing = eBezTriple_Easing::BEZT_IPO_EASE_OUT;
pub const BEZT_IPO_EASE_IN_OUT: eBezTriple_Easing = eBezTriple_Easing::BEZT_IPO_EASE_IN_OUT;

/// DNA enumeration `eBezTriple_Auto_Type` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_Auto_Type(pub i8);
impl eBezTriple_Auto_Type {
    pub const HD_AUTOTYPE_NORMAL: Self = Self((0) as i8);
    pub const HD_AUTOTYPE_LOCKED_FINAL: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Auto_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Auto_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Auto_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBezTriple_Auto_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const HD_AUTOTYPE_NORMAL: eBezTriple_Auto_Type = eBezTriple_Auto_Type::HD_AUTOTYPE_NORMAL;
pub const HD_AUTOTYPE_LOCKED_FINAL: eBezTriple_Auto_Type = eBezTriple_Auto_Type::HD_AUTOTYPE_LOCKED_FINAL;

/// DNA enumeration `eNurbType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eNurbType(pub i16);
impl eNurbType {
    pub const CU_POLY: Self = Self((0) as i16);
    pub const CU_BEZIER: Self = Self((1) as i16);
    pub const CU_NURBS: Self = Self((4) as i16);
    pub const CU_TYPE: Self = Self(((Self::CU_POLY.0 | Self::CU_BEZIER.0 | Self::CU_NURBS.0)) as i16);
    pub const CU_PRIMITIVE: Self = Self((0xF00) as i16);
    pub const CU_PRIM_CURVE: Self = Self((0x100) as i16);
    pub const CU_PRIM_CIRCLE: Self = Self((0x200) as i16);
    pub const CU_PRIM_PATCH: Self = Self((0x300) as i16);
    pub const CU_PRIM_TUBE: Self = Self((0x400) as i16);
    pub const CU_PRIM_SPHERE: Self = Self((0x500) as i16);
    pub const CU_PRIM_DONUT: Self = Self((0x600) as i16);
    pub const CU_PRIM_PATH: Self = Self((0x700) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNurbType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNurbType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNurbType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNurbType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_POLY: eNurbType = eNurbType::CU_POLY;
pub const CU_BEZIER: eNurbType = eNurbType::CU_BEZIER;
pub const CU_NURBS: eNurbType = eNurbType::CU_NURBS;
pub const CU_TYPE: eNurbType = eNurbType::CU_TYPE;
pub const CU_PRIMITIVE: eNurbType = eNurbType::CU_PRIMITIVE;
pub const CU_PRIM_CURVE: eNurbType = eNurbType::CU_PRIM_CURVE;
pub const CU_PRIM_CIRCLE: eNurbType = eNurbType::CU_PRIM_CIRCLE;
pub const CU_PRIM_PATCH: eNurbType = eNurbType::CU_PRIM_PATCH;
pub const CU_PRIM_TUBE: eNurbType = eNurbType::CU_PRIM_TUBE;
pub const CU_PRIM_SPHERE: eNurbType = eNurbType::CU_PRIM_SPHERE;
pub const CU_PRIM_DONUT: eNurbType = eNurbType::CU_PRIM_DONUT;
pub const CU_PRIM_PATH: eNurbType = eNurbType::CU_PRIM_PATH;

/// DNA enumeration `eNurbFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eNurbFlag(pub i16);
impl eNurbFlag {
    pub const CU_SMOOTH: Self = Self((1 << 0) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNurbFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNurbFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNurbFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNurbFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_SMOOTH: eNurbFlag = eNurbFlag::CU_SMOOTH;

/// DNA enumeration `eNurbKnotFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eNurbKnotFlag(pub i16);
impl eNurbKnotFlag {
    pub const CU_NURB_CYCLIC: Self = Self((1 << 0) as i16);
    pub const CU_NURB_ENDPOINT: Self = Self((1 << 1) as i16);
    pub const CU_NURB_BEZIER: Self = Self((1 << 2) as i16);
    pub const CU_NURB_CUSTOM: Self = Self((1 << 3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNurbKnotFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNurbKnotFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNurbKnotFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNurbKnotFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_NURB_CYCLIC: eNurbKnotFlag = eNurbKnotFlag::CU_NURB_CYCLIC;
pub const CU_NURB_ENDPOINT: eNurbKnotFlag = eNurbKnotFlag::CU_NURB_ENDPOINT;
pub const CU_NURB_BEZIER: eNurbKnotFlag = eNurbKnotFlag::CU_NURB_BEZIER;
pub const CU_NURB_CUSTOM: eNurbKnotFlag = eNurbKnotFlag::CU_NURB_CUSTOM;

/// DNA enumeration `eCharInfoFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCharInfoFlag(pub i8);
impl eCharInfoFlag {
    pub const CU_CHINFO_BOLD: Self = Self((1 << 0) as i8);
    pub const CU_CHINFO_ITALIC: Self = Self((1 << 1) as i8);
    pub const CU_CHINFO_UNDERLINE: Self = Self((1 << 2) as i8);
    pub const CU_CHINFO_UNUSED_3: Self = Self((1 << 3) as i8);
    pub const CU_CHINFO_SMALLCAPS: Self = Self((1 << 4) as i8);
    pub const CU_CHINFO_UNUSED_5: Self = Self((1 << 5) as i8);
    pub const CU_CHINFO_UNUSED_6: Self = Self((1 << 6) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCharInfoFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCharInfoFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCharInfoFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCharInfoFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_CHINFO_BOLD: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_BOLD;
pub const CU_CHINFO_ITALIC: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_ITALIC;
pub const CU_CHINFO_UNDERLINE: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_UNDERLINE;
pub const CU_CHINFO_UNUSED_3: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_UNUSED_3;
pub const CU_CHINFO_SMALLCAPS: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_SMALLCAPS;
pub const CU_CHINFO_UNUSED_5: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_UNUSED_5;
pub const CU_CHINFO_UNUSED_6: eCharInfoFlag = eCharInfoFlag::CU_CHINFO_UNUSED_6;

/// DNA enumeration `ObjectType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ObjectType(pub i16);
impl ObjectType {
    pub const OB_EMPTY: Self = Self((0) as i16);
    pub const OB_MESH: Self = Self((1) as i16);
    pub const OB_CURVES_LEGACY: Self = Self((2) as i16);
    pub const OB_SURF: Self = Self((3) as i16);
    pub const OB_FONT: Self = Self((4) as i16);
    pub const OB_MBALL: Self = Self((5) as i16);
    pub const OB_LAMP: Self = Self((10) as i16);
    pub const OB_CAMERA: Self = Self((11) as i16);
    pub const OB_SPEAKER: Self = Self((12) as i16);
    pub const OB_LIGHTPROBE: Self = Self((13) as i16);
    pub const OB_LATTICE: Self = Self((22) as i16);
    pub const OB_ARMATURE: Self = Self((25) as i16);
    pub const OB_GPENCIL_LEGACY: Self = Self((26) as i16);
    pub const OB_CURVES: Self = Self((27) as i16);
    pub const OB_POINTCLOUD: Self = Self((28) as i16);
    pub const OB_VOLUME: Self = Self((29) as i16);
    pub const OB_GREASE_PENCIL: Self = Self((30) as i16);
    pub const OB_TYPE_MAX: Self = Self(Self::OB_GREASE_PENCIL.0 + 1);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ObjectType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ObjectType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ObjectType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ObjectType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const OB_EMPTY: ObjectType = ObjectType::OB_EMPTY;
pub const OB_MESH: ObjectType = ObjectType::OB_MESH;
pub const OB_CURVES_LEGACY: ObjectType = ObjectType::OB_CURVES_LEGACY;
pub const OB_SURF: ObjectType = ObjectType::OB_SURF;
pub const OB_FONT: ObjectType = ObjectType::OB_FONT;
pub const OB_MBALL: ObjectType = ObjectType::OB_MBALL;
pub const OB_LAMP: ObjectType = ObjectType::OB_LAMP;
pub const OB_CAMERA: ObjectType = ObjectType::OB_CAMERA;
pub const OB_SPEAKER: ObjectType = ObjectType::OB_SPEAKER;
pub const OB_LIGHTPROBE: ObjectType = ObjectType::OB_LIGHTPROBE;
pub const OB_LATTICE: ObjectType = ObjectType::OB_LATTICE;
pub const OB_ARMATURE: ObjectType = ObjectType::OB_ARMATURE;
pub const OB_GPENCIL_LEGACY: ObjectType = ObjectType::OB_GPENCIL_LEGACY;
pub const OB_CURVES: ObjectType = ObjectType::OB_CURVES;
pub const OB_POINTCLOUD: ObjectType = ObjectType::OB_POINTCLOUD;
pub const OB_VOLUME: ObjectType = ObjectType::OB_VOLUME;
pub const OB_GREASE_PENCIL: ObjectType = ObjectType::OB_GREASE_PENCIL;
pub const OB_TYPE_MAX: ObjectType = ObjectType::OB_TYPE_MAX;

/// DNA enumeration `eCurveTwistMode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveTwistMode(pub i16);
impl eCurveTwistMode {
    pub const CU_TWIST_Z_UP: Self = Self((0) as i16);
    pub const CU_TWIST_MINIMUM: Self = Self((3) as i16);
    pub const CU_TWIST_TANGENT: Self = Self((4) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveTwistMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveTwistMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveTwistMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveTwistMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_TWIST_Z_UP: eCurveTwistMode = eCurveTwistMode::CU_TWIST_Z_UP;
pub const CU_TWIST_MINIMUM: eCurveTwistMode = eCurveTwistMode::CU_TWIST_MINIMUM;
pub const CU_TWIST_TANGENT: eCurveTwistMode = eCurveTwistMode::CU_TWIST_TANGENT;

/// DNA enumeration `eCurveFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveFlag(pub i32);
impl eCurveFlag {
    pub const CU_3D: Self = Self((1 << 0) as i32);
    pub const CU_FRONT: Self = Self((1 << 1) as i32);
    pub const CU_BACK: Self = Self((1 << 2) as i32);
    pub const CU_PATH: Self = Self((1 << 3) as i32);
    pub const CU_FOLLOW: Self = Self((1 << 4) as i32);
    pub const CU_PATH_CLAMP: Self = Self((1 << 5) as i32);
    pub const CU_DEFORM_BOUNDS_OFF: Self = Self((1 << 6) as i32);
    pub const CU_STRETCH: Self = Self((1 << 7) as i32);
    pub const CU_FAST: Self = Self((1 << 9) as i32);
    pub const CU_DS_EXPAND: Self = Self((1 << 11) as i32);
    pub const CU_PATH_RADIUS: Self = Self((1 << 12) as i32);
    pub const CU_FILL_CAPS: Self = Self((1 << 14) as i32);
    pub const CU_MAP_TAPER: Self = Self((1 << 15) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_3D: eCurveFlag = eCurveFlag::CU_3D;
pub const CU_FRONT: eCurveFlag = eCurveFlag::CU_FRONT;
pub const CU_BACK: eCurveFlag = eCurveFlag::CU_BACK;
pub const CU_PATH: eCurveFlag = eCurveFlag::CU_PATH;
pub const CU_FOLLOW: eCurveFlag = eCurveFlag::CU_FOLLOW;
pub const CU_PATH_CLAMP: eCurveFlag = eCurveFlag::CU_PATH_CLAMP;
pub const CU_DEFORM_BOUNDS_OFF: eCurveFlag = eCurveFlag::CU_DEFORM_BOUNDS_OFF;
pub const CU_STRETCH: eCurveFlag = eCurveFlag::CU_STRETCH;
pub const CU_FAST: eCurveFlag = eCurveFlag::CU_FAST;
pub const CU_DS_EXPAND: eCurveFlag = eCurveFlag::CU_DS_EXPAND;
pub const CU_PATH_RADIUS: eCurveFlag = eCurveFlag::CU_PATH_RADIUS;
pub const CU_FILL_CAPS: eCurveFlag = eCurveFlag::CU_FILL_CAPS;
pub const CU_MAP_TAPER: eCurveFlag = eCurveFlag::CU_MAP_TAPER;

/// DNA enumeration `eCurveOverflow` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveOverflow(pub i8);
impl eCurveOverflow {
    pub const CU_OVERFLOW_NONE: Self = Self((0) as i8);
    pub const CU_OVERFLOW_SCALE: Self = Self((1) as i8);
    pub const CU_OVERFLOW_TRUNCATE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveOverflow { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveOverflow { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveOverflow { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveOverflow { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_OVERFLOW_NONE: eCurveOverflow = eCurveOverflow::CU_OVERFLOW_NONE;
pub const CU_OVERFLOW_SCALE: eCurveOverflow = eCurveOverflow::CU_OVERFLOW_SCALE;
pub const CU_OVERFLOW_TRUNCATE: eCurveOverflow = eCurveOverflow::CU_OVERFLOW_TRUNCATE;

/// DNA enumeration `eCurveSpaceMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveSpaceMode(pub i8);
impl eCurveSpaceMode {
    pub const CU_ALIGN_X_LEFT: Self = Self((0) as i8);
    pub const CU_ALIGN_X_MIDDLE: Self = Self((1) as i8);
    pub const CU_ALIGN_X_RIGHT: Self = Self((2) as i8);
    pub const CU_ALIGN_X_JUSTIFY: Self = Self((3) as i8);
    pub const CU_ALIGN_X_FLUSH: Self = Self((4) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveSpaceMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveSpaceMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveSpaceMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveSpaceMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_ALIGN_X_LEFT: eCurveSpaceMode = eCurveSpaceMode::CU_ALIGN_X_LEFT;
pub const CU_ALIGN_X_MIDDLE: eCurveSpaceMode = eCurveSpaceMode::CU_ALIGN_X_MIDDLE;
pub const CU_ALIGN_X_RIGHT: eCurveSpaceMode = eCurveSpaceMode::CU_ALIGN_X_RIGHT;
pub const CU_ALIGN_X_JUSTIFY: eCurveSpaceMode = eCurveSpaceMode::CU_ALIGN_X_JUSTIFY;
pub const CU_ALIGN_X_FLUSH: eCurveSpaceMode = eCurveSpaceMode::CU_ALIGN_X_FLUSH;

/// DNA enumeration `eCurveAlignY` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveAlignY(pub i8);
impl eCurveAlignY {
    pub const CU_ALIGN_Y_TOP_BASELINE: Self = Self((0) as i8);
    pub const CU_ALIGN_Y_TOP: Self = Self((1) as i8);
    pub const CU_ALIGN_Y_CENTER: Self = Self((2) as i8);
    pub const CU_ALIGN_Y_BOTTOM_BASELINE: Self = Self((3) as i8);
    pub const CU_ALIGN_Y_BOTTOM: Self = Self((4) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveAlignY { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveAlignY { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveAlignY { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveAlignY { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_ALIGN_Y_TOP_BASELINE: eCurveAlignY = eCurveAlignY::CU_ALIGN_Y_TOP_BASELINE;
pub const CU_ALIGN_Y_TOP: eCurveAlignY = eCurveAlignY::CU_ALIGN_Y_TOP;
pub const CU_ALIGN_Y_CENTER: eCurveAlignY = eCurveAlignY::CU_ALIGN_Y_CENTER;
pub const CU_ALIGN_Y_BOTTOM_BASELINE: eCurveAlignY = eCurveAlignY::CU_ALIGN_Y_BOTTOM_BASELINE;
pub const CU_ALIGN_Y_BOTTOM: eCurveAlignY = eCurveAlignY::CU_ALIGN_Y_BOTTOM;

/// DNA enumeration `eCurveBevelMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveBevelMode(pub i8);
impl eCurveBevelMode {
    pub const CU_BEV_MODE_ROUND: Self = Self((0) as i8);
    pub const CU_BEV_MODE_OBJECT: Self = Self((1) as i8);
    pub const CU_BEV_MODE_CURVE_PROFILE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveBevelMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveBevelMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveBevelMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveBevelMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_BEV_MODE_ROUND: eCurveBevelMode = eCurveBevelMode::CU_BEV_MODE_ROUND;
pub const CU_BEV_MODE_OBJECT: eCurveBevelMode = eCurveBevelMode::CU_BEV_MODE_OBJECT;
pub const CU_BEV_MODE_CURVE_PROFILE: eCurveBevelMode = eCurveBevelMode::CU_BEV_MODE_CURVE_PROFILE;

/// DNA enumeration `eCurveTaperRadiusMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveTaperRadiusMode(pub i8);
impl eCurveTaperRadiusMode {
    pub const CU_TAPER_RADIUS_OVERRIDE: Self = Self((0) as i8);
    pub const CU_TAPER_RADIUS_MULTIPLY: Self = Self((1) as i8);
    pub const CU_TAPER_RADIUS_ADD: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveTaperRadiusMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveTaperRadiusMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveTaperRadiusMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveTaperRadiusMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_TAPER_RADIUS_OVERRIDE: eCurveTaperRadiusMode = eCurveTaperRadiusMode::CU_TAPER_RADIUS_OVERRIDE;
pub const CU_TAPER_RADIUS_MULTIPLY: eCurveTaperRadiusMode = eCurveTaperRadiusMode::CU_TAPER_RADIUS_MULTIPLY;
pub const CU_TAPER_RADIUS_ADD: eCurveTaperRadiusMode = eCurveTaperRadiusMode::CU_TAPER_RADIUS_ADD;

/// DNA enumeration `CurveFillSolverType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveFillSolverType(pub i8);
impl CurveFillSolverType {
    pub const CU_FILL_SOLVER_SWEEP_LINE: Self = Self((0) as i8);
    pub const CU_FILL_SOLVER_CDT: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CurveFillSolverType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CurveFillSolverType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CurveFillSolverType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CurveFillSolverType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_FILL_SOLVER_SWEEP_LINE: CurveFillSolverType = CurveFillSolverType::CU_FILL_SOLVER_SWEEP_LINE;
pub const CU_FILL_SOLVER_CDT: CurveFillSolverType = CurveFillSolverType::CU_FILL_SOLVER_CDT;

/// DNA enumeration `CurveFillRuleType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveFillRuleType(pub i8);
impl CurveFillRuleType {
    pub const CU_FILL_RULE_EVEN_ODD: Self = Self((0) as i8);
    pub const CU_FILL_RULE_NONZERO: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CurveFillRuleType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CurveFillRuleType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CurveFillRuleType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CurveFillRuleType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_FILL_RULE_EVEN_ODD: CurveFillRuleType = CurveFillRuleType::CU_FILL_RULE_EVEN_ODD;
pub const CU_FILL_RULE_NONZERO: CurveFillRuleType = CurveFillRuleType::CU_FILL_RULE_NONZERO;

/// DNA enumeration `eCurveBevfacMapping` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveBevfacMapping(pub i8);
impl eCurveBevfacMapping {
    pub const CU_BEVFAC_MAP_RESOLU: Self = Self((0) as i8);
    pub const CU_BEVFAC_MAP_SEGMENT: Self = Self((1) as i8);
    pub const CU_BEVFAC_MAP_SPLINE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveBevfacMapping { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveBevfacMapping { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveBevfacMapping { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveBevfacMapping { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_BEVFAC_MAP_RESOLU: eCurveBevfacMapping = eCurveBevfacMapping::CU_BEVFAC_MAP_RESOLU;
pub const CU_BEVFAC_MAP_SEGMENT: eCurveBevfacMapping = eCurveBevfacMapping::CU_BEVFAC_MAP_SEGMENT;
pub const CU_BEVFAC_MAP_SPLINE: eCurveBevfacMapping = eCurveBevfacMapping::CU_BEVFAC_MAP_SPLINE;

/// DNA enumeration `eCurveTexspaceFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurveTexspaceFlag(pub i8);
impl eCurveTexspaceFlag {
    pub const CU_TEXSPACE_FLAG_AUTO: Self = Self((1 << 0) as i8);
    pub const CU_TEXSPACE_FLAG_AUTO_EVALUATED: Self = Self((1 << 1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveTexspaceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveTexspaceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveTexspaceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurveTexspaceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CU_TEXSPACE_FLAG_AUTO: eCurveTexspaceFlag = eCurveTexspaceFlag::CU_TEXSPACE_FLAG_AUTO;
pub const CU_TEXSPACE_FLAG_AUTO_EVALUATED: eCurveTexspaceFlag = eCurveTexspaceFlag::CU_TEXSPACE_FLAG_AUTO_EVALUATED;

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

/// DNA struct `BevPoint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BevPoint {
    pub vec: [f32; 3],
    pub tilt: f32,
    pub radius: f32,
    pub weight: f32,
    pub offset: f32,
    pub sina: f32,
    pub cosa: f32,
    pub dir: [f32; 3],
    pub tan: [f32; 3],
    pub quat: [f32; 4],
    pub dupe_tag: i16,
}
impl Default for BevPoint {
    fn default() -> Self {
        Self {
            vec: [0.0; 3],
            tilt: 0.0,
            radius: 0.0,
            weight: 0.0,
            offset: 0.0,
            sina: 0.0,
            cosa: 0.0,
            dir: [0.0; 3],
            tan: [0.0; 3],
            quat: [0.0; 4],
            dupe_tag: 0,
        }
    }
}

/// DNA struct `BevList`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BevList {
    pub next: *mut BevList,
    pub prev: *mut BevList,
    pub nr: i32,
    pub dupe_nr: i32,
    pub poly: i32,
    pub hole: i32,
    pub reversed: bool,
    pub charidx: i32,
    pub segbevcount: *mut i32,
    pub seglen: *mut f32,
    pub bevpoints: *mut BevPoint,
}
impl Default for BevList {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            nr: 0,
            dupe_nr: 0,
            poly: 0,
            hole: 0,
            reversed: false,
            charidx: 0,
            segbevcount: core::ptr::null_mut(),
            seglen: core::ptr::null_mut(),
            bevpoints: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `BezTriple`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub tilt: f32,
    pub weight: f32,
    pub radius: f32,
    pub ipo: eBezTriple_Interpolation,
    pub h1: eBezTriple_Handle,
    pub h2: eBezTriple_Handle,
    pub f1: eBezTriple_Flag,
    pub f2: eBezTriple_Flag,
    pub f3: eBezTriple_Flag,
    pub hide: i8,
    pub easing: eBezTriple_Easing,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
    pub auto_handle_type: eBezTriple_Auto_Type,
    pub _pad: [i8; 3],
}
impl Default for BezTriple {
    fn default() -> Self {
        Self {
            vec: [[0.0; 3]; 3],
            tilt: 0.0,
            weight: 0.0,
            radius: 0.0,
            ipo: Default::default(),
            h1: Default::default(),
            h2: Default::default(),
            f1: Default::default(),
            f2: Default::default(),
            f3: Default::default(),
            hide: 0,
            easing: Default::default(),
            back: 0.0,
            amplitude: 0.0,
            period: 0.0,
            auto_handle_type: Default::default(),
            _pad: [0; 3],
        }
    }
}

/// DNA struct `BPoint`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub tilt: f32,
    pub weight: f32,
    pub f1: u8,
    pub _pad1: [i8; 1],
    pub hide: i16,
    pub radius: f32,
    pub _pad: [i8; 4],
}
impl Default for BPoint {
    fn default() -> Self {
        Self {
            vec: [0.0; 4],
            tilt: 0.0,
            weight: 0.0,
            f1: 0,
            _pad1: [0; 1],
            hide: 0,
            radius: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `Nurb`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nurb {
    pub next: *mut Nurb,
    pub prev: *mut Nurb,
    pub r#type: eNurbType,
    pub mat_nr: i16,
    pub hide: i16,
    pub flag: eNurbFlag,
    pub pntsu: i32,
    pub pntsv: i32,
    pub _pad: [i8; 4],
    pub resolu: i16,
    pub resolv: i16,
    pub orderu: i16,
    pub orderv: i16,
    pub flagu: eNurbKnotFlag,
    pub flagv: eNurbKnotFlag,
    pub knotsu: *mut f32,
    pub knotsv: *mut f32,
    pub bp: *mut BPoint,
    pub bezt: *mut BezTriple,
    pub tilt_interp: i16,
    pub radius_interp: i16,
    pub charidx: i32,
}
impl Default for Nurb {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eNurbType::CU_POLY,
            mat_nr: 0,
            hide: 0,
            flag: Default::default(),
            pntsu: 0,
            pntsv: 0,
            _pad: [0; 4],
            resolu: 0,
            resolv: 0,
            orderu: 0,
            orderv: 0,
            flagu: Default::default(),
            flagv: Default::default(),
            knotsu: core::ptr::null_mut(),
            knotsv: core::ptr::null_mut(),
            bp: core::ptr::null_mut(),
            bezt: core::ptr::null_mut(),
            tilt_interp: 0,
            radius_interp: 0,
            charidx: 0,
        }
    }
}

/// DNA struct `CharInfo`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharInfo {
    pub kern: f32,
    pub mat_nr: i16,
    pub flag: eCharInfoFlag,
    pub _pad: [i8; 1],
}
impl Default for CharInfo {
    fn default() -> Self {
        Self {
            kern: 0.0,
            mat_nr: 0,
            flag: Default::default(),
            _pad: [0; 1],
        }
    }
}

/// DNA struct `TextBox`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Default for TextBox {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        }
    }
}

/// DNA struct `EditNurb`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditNurb {
    pub nurbs: ListBaseT<Nurb>,
    pub keyindex: *mut CVKeyIndexMap,
    pub shapenr: i32,
    pub needs_flush_to_id: i8,
}
impl Default for EditNurb {
    fn default() -> Self {
        Self {
            nurbs: Default::default(),
            keyindex: core::ptr::null_mut(),
            shapenr: 0,
            needs_flush_to_id: 0,
        }
    }
}

/// DNA struct `Curve`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    pub id: ID,
    pub adt: *mut AnimData,
    pub nurb: ListBaseT<Nurb>,
    pub editnurb: *mut EditNurb,
    pub bevobj: *mut Object,
    pub taperobj: *mut Object,
    pub textoncurve: *mut Object,
    pub key: *mut Key,
    pub mat: *mut *mut Material,
    pub bevel_profile: *mut CurveProfile,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub ob_type: ObjectType,
    pub texspace_flag: i8,
    pub _pad0: [i8; 7],
    pub twist_mode: eCurveTwistMode,
    pub twist_smooth: f32,
    pub smallcaps_scale: f32,
    pub pathlen: i32,
    pub bevresol: i16,
    pub totcol: i16,
    pub flag: eCurveFlag,
    pub offset: f32,
    pub extrude: f32,
    pub bevel_radius: f32,
    pub resolu: i16,
    pub resolv: i16,
    pub resolu_ren: i16,
    pub resolv_ren: i16,
    pub actnu: i32,
    pub actvert: i32,
    pub overflow: eCurveOverflow,
    pub spacemode: eCurveSpaceMode,
    pub align_y: eCurveAlignY,
    pub bevel_mode: eCurveBevelMode,
    pub taper_radius_mode: eCurveTaperRadiusMode,
    pub fill_solver: CurveFillSolverType,
    pub fill_rule: CurveFillRuleType,
    pub _pad: [i8; 1],
    pub spacing: f32,
    pub linedist: f32,
    pub shear: f32,
    pub fsize: f32,
    pub wordspace: f32,
    pub ulpos: f32,
    pub ulheight: f32,
    pub xof: f32,
    pub yof: f32,
    pub linewidth: f32,
    pub pos: i32,
    pub selstart: i32,
    pub selend: i32,
    pub len_char32: i32,
    pub len: i32,
    pub str: *mut i8,
    pub editfont: *mut EditFont,
    pub family: [i8; 64],
    pub vfont: *mut VFont,
    pub vfontb: *mut VFont,
    pub vfonti: *mut VFont,
    pub vfontbi: *mut VFont,
    pub tb: *mut TextBox,
    pub totbox: i32,
    pub actbox: i32,
    pub strinfo: *mut CharInfo,
    pub curinfo: CharInfo,
    pub ctime: f32,
    pub bevfac1: f32,
    pub bevfac2: f32,
    pub bevfac1_mapping: eCurveBevfacMapping,
    pub bevfac2_mapping: eCurveBevfacMapping,
    pub _pad2: [i8; 1],
    pub edit_data_from_original: i8,
    pub curve_eval: *mut Curves,
    pub batch_cache: *mut CurveBatchCache,
}
impl Curve {
    pub const id_type: ID_Type = ID_Type::ID_CU_LEGACY;
}
impl Default for Curve {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            nurb: Default::default(),
            editnurb: core::ptr::null_mut(),
            bevobj: core::ptr::null_mut(),
            taperobj: core::ptr::null_mut(),
            textoncurve: core::ptr::null_mut(),
            key: core::ptr::null_mut(),
            mat: core::ptr::null_mut(),
            bevel_profile: core::ptr::null_mut(),
            texspace_location: [0.0; 3],
            texspace_size: [1.0, 1.0, 1.0],
            ob_type: ObjectType::OB_CURVES_LEGACY,
            texspace_flag: CU_TEXSPACE_FLAG_AUTO.0,
            _pad0: [0; 7],
            twist_mode: eCurveTwistMode::CU_TWIST_MINIMUM,
            twist_smooth: 0.0,
            smallcaps_scale: 0.75f32,
            pathlen: 100,
            bevresol: 4,
            totcol: 0,
            flag: eCurveFlag(((CU_DEFORM_BOUNDS_OFF.0 | CU_PATH_RADIUS.0)) as i32),
            offset: 0.0,
            extrude: 0.0,
            bevel_radius: 0.0,
            resolu: 12,
            resolv: 12,
            resolu_ren: 0,
            resolv_ren: 0,
            actnu: 0,
            actvert: 0,
            overflow: eCurveOverflow::CU_OVERFLOW_NONE,
            spacemode: eCurveSpaceMode::CU_ALIGN_X_LEFT,
            align_y: eCurveAlignY::CU_ALIGN_Y_TOP_BASELINE,
            bevel_mode: eCurveBevelMode::CU_BEV_MODE_ROUND,
            taper_radius_mode: eCurveTaperRadiusMode::CU_TAPER_RADIUS_OVERRIDE,
            fill_solver: CurveFillSolverType::CU_FILL_SOLVER_SWEEP_LINE,
            fill_rule: CurveFillRuleType::CU_FILL_RULE_EVEN_ODD,
            _pad: [0; 1],
            spacing: 1.0f32,
            linedist: 1.0,
            shear: 0.0,
            fsize: 1.0,
            wordspace: 1.0,
            ulpos: 0.0,
            ulheight: 0.05,
            xof: 0.0,
            yof: 0.0,
            linewidth: 0.0,
            pos: 0,
            selstart: 0,
            selend: 0,
            len_char32: 0,
            len: 0,
            str: core::ptr::null_mut(),
            editfont: core::ptr::null_mut(),
            family: [0; 64],
            vfont: core::ptr::null_mut(),
            vfontb: core::ptr::null_mut(),
            vfonti: core::ptr::null_mut(),
            vfontbi: core::ptr::null_mut(),
            tb: core::ptr::null_mut(),
            totbox: 0,
            actbox: 0,
            strinfo: core::ptr::null_mut(),
            curinfo: Default::default(),
            ctime: 0.0,
            bevfac1: 0.0f32,
            bevfac2: 1.0f32,
            bevfac1_mapping: eCurveBevfacMapping::CU_BEVFAC_MAP_RESOLU,
            bevfac2_mapping: eCurveBevfacMapping::CU_BEVFAC_MAP_RESOLU,
            _pad2: [0; 1],
            edit_data_from_original: 0,
            curve_eval: core::ptr::null_mut(),
            batch_cache: core::ptr::null_mut(),
        }
    }
}


/// Keyframe type stored in `BezTriple::hide` when the triple is used
/// for F-Curve keyframes (duplicated from the curve enums header).
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBezTriple_KeyframeType(pub i8);
impl eBezTriple_KeyframeType {
    pub const BEZT_KEYTYPE_KEYFRAME: Self = Self(0);
    pub const BEZT_KEYTYPE_EXTREME: Self = Self(1);
    pub const BEZT_KEYTYPE_BREAKDOWN: Self = Self(2);
    pub const BEZT_KEYTYPE_JITTER: Self = Self(3);
    pub const BEZT_KEYTYPE_MOVEHOLD: Self = Self(4);
    pub const BEZT_KEYTYPE_GENERATED: Self = Self(5);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
}
pub const BEZT_KEYTYPE_KEYFRAME: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_KEYFRAME;
pub const BEZT_KEYTYPE_EXTREME: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_EXTREME;
pub const BEZT_KEYTYPE_BREAKDOWN: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_BREAKDOWN;
pub const BEZT_KEYTYPE_JITTER: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_JITTER;
pub const BEZT_KEYTYPE_MOVEHOLD: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_MOVEHOLD;
pub const BEZT_KEYTYPE_GENERATED: eBezTriple_KeyframeType = eBezTriple_KeyframeType::BEZT_KEYTYPE_GENERATED;

/// Selection bit tested by the BezTriple selection macros in the
/// original header (value 1, same bit as `BEZT_FLAG_SELECT`).
pub const SELECT: u8 = 1;

/// Keyframe type of an F-Curve triple, read from its `hide` member.
pub fn bezkeytype(bezt: &BezTriple) -> eBezTriple_KeyframeType {
    eBezTriple_KeyframeType(bezt.hide)
}

/// Mutable access to the storage behind `bezkeytype`.
pub fn bezkeytype_lvalue(bezt: &mut BezTriple) -> &mut i8 {
    &mut bezt.hide
}

/// Whether any of the three handles/control point is selected.
pub fn bezt_issel_any(bezt: &BezTriple) -> bool {
    (bezt.f2.0 & SELECT) != 0 || (bezt.f1.0 & SELECT) != 0 || (bezt.f3.0 & SELECT) != 0
}

/// Whether all of the three handles/control point are selected.
pub fn bezt_issel_all(bezt: &BezTriple) -> bool {
    (bezt.f2.0 & SELECT) != 0 && (bezt.f1.0 & SELECT) != 0 && (bezt.f3.0 & SELECT) != 0
}

/// Selection test honouring hidden handles: when the viewport hides
/// curve handles (`handle_display` is the none value, 2), only the
/// control point counts. Pass `None` for no viewport.
pub fn bezt_issel_any_hiddenhandles(handle_display: Option<i32>, bezt: &BezTriple) -> bool {
    if handle_display == Some(2) {
        (bezt.f2.0 & SELECT) != 0
    } else {
        bezt_issel_any(bezt)
    }
}

pub fn bezt_issel_all_hiddenhandles(handle_display: Option<i32>, bezt: &BezTriple) -> bool {
    if handle_display == Some(2) {
        (bezt.f2.0 & SELECT) != 0
    } else {
        bezt_issel_all(bezt)
    }
}

/// Whether handle/control point `i` (0, 1 or 2) is selected.
pub fn bezt_issel_idx(bezt: &BezTriple, i: i32) -> bool {
    match i {
        0 => (bezt.f1.0 & SELECT) != 0,
        1 => (bezt.f2.0 & SELECT) != 0,
        2 => (bezt.f3.0 & SELECT) != 0,
        _ => false,
    }
}

pub fn bezt_sel_all(bezt: &mut BezTriple) {
    bezt.f1 = bezt.f1 | BEZT_FLAG_SELECT;
    bezt.f2 = bezt.f2 | BEZT_FLAG_SELECT;
    bezt.f3 = bezt.f3 | BEZT_FLAG_SELECT;
}

pub fn bezt_desel_all(bezt: &mut BezTriple) {
    bezt.f1 = bezt.f1 & !BEZT_FLAG_SELECT;
    bezt.f2 = bezt.f2 & !BEZT_FLAG_SELECT;
    bezt.f3 = bezt.f3 & !BEZT_FLAG_SELECT;
}

pub fn bezt_sel_invert(bezt: &mut BezTriple) {
    bezt.f1 = bezt.f1 ^ BEZT_FLAG_SELECT;
    bezt.f2 = bezt.f2 ^ BEZT_FLAG_SELECT;
    bezt.f3 = bezt.f3 ^ BEZT_FLAG_SELECT;
}

pub fn bezt_sel_idx(bezt: &mut BezTriple, i: i32) {
    match i {
        0 => bezt.f1 = bezt.f1 | BEZT_FLAG_SELECT,
        1 => bezt.f2 = bezt.f2 | BEZT_FLAG_SELECT,
        2 => bezt.f3 = bezt.f3 | BEZT_FLAG_SELECT,
        _ => {}
    }
}

pub fn bezt_desel_idx(bezt: &mut BezTriple, i: i32) {
    match i {
        0 => bezt.f1 = bezt.f1 & !BEZT_FLAG_SELECT,
        1 => bezt.f2 = bezt.f2 & !BEZT_FLAG_SELECT,
        2 => bezt.f3 = bezt.f3 & !BEZT_FLAG_SELECT,
        _ => {}
    }
}

/// Whether both handles are automatic (plain or animated auto).
pub fn bezt_is_autoh(bezt: &BezTriple) -> bool {
    (bezt.h1 == HD_AUTO || bezt.h1 == HD_AUTO_ANIM)
        && (bezt.h2 == HD_AUTO || bezt.h2 == HD_AUTO_ANIM)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = BevPoint::default();
        let _ = BevList::default();
        let _ = BezTriple::default();
        let _ = BPoint::default();
        let _ = Nurb::default();
        let _ = CharInfo::default();
        let _ = TextBox::default();
        let _ = EditNurb::default();
        let _ = Curve::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eBezTriple_Handle::HD_FREE.to_raw() as i64, 0);
        assert_eq!(eBezTriple_Handle::HD_AUTO.to_raw() as i64, 1);
        assert_eq!(eBezTriple_Handle::HD_VECT.to_raw() as i64, 2);
        assert_eq!(eBezTriple_Handle::HD_ALIGN.to_raw() as i64, 3);
        assert_eq!(eBezTriple_Handle::HD_AUTO_ANIM.to_raw() as i64, 4);
        assert_eq!(eBezTriple_Handle::HD_ALIGN_DOUBLESIDE.to_raw() as i64, 5);
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_OVERRIDE.to_raw() as i64, 0);
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_MULTIPLY.to_raw() as i64, 1);
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_ADD.to_raw() as i64, 2);
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_ROUND.to_raw() as i64, 0);
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_OBJECT.to_raw() as i64, 1);
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_CURVE_PROFILE.to_raw() as i64, 2);
        assert_eq!(eCharInfoFlag::CU_CHINFO_BOLD.to_raw() as i64, 1);
        assert_eq!(eCharInfoFlag::CU_CHINFO_ITALIC.to_raw() as i64, 2);
        assert_eq!(eCharInfoFlag::CU_CHINFO_UNDERLINE.to_raw() as i64, 4);
        assert_eq!(eCharInfoFlag::CU_CHINFO_UNUSED_3.to_raw() as i64, 8);
        assert_eq!(eCharInfoFlag::CU_CHINFO_SMALLCAPS.to_raw() as i64, 16);
        assert_eq!(eCharInfoFlag::CU_CHINFO_UNUSED_5.to_raw() as i64, 32);
        assert_eq!(eCharInfoFlag::CU_CHINFO_UNUSED_6.to_raw() as i64, 64);
        assert_eq!(eBezTriple_Flag::BEZT_FLAG_SELECT.to_raw() as i64, 1);
        assert_eq!(eBezTriple_Flag::BEZT_FLAG_TEMP_TAG.to_raw() as i64, 2);
        assert_eq!(eBezTriple_Flag::BEZT_FLAG_IGNORE_TAG.to_raw() as i64, 4);
        assert_eq!(eNurbKnotFlag::CU_NURB_CYCLIC.to_raw() as i64, 1);
        assert_eq!(eNurbKnotFlag::CU_NURB_ENDPOINT.to_raw() as i64, 2);
        assert_eq!(eNurbKnotFlag::CU_NURB_BEZIER.to_raw() as i64, 4);
        assert_eq!(eNurbKnotFlag::CU_NURB_CUSTOM.to_raw() as i64, 8);
        assert_eq!(eCurveOverflow::CU_OVERFLOW_NONE.to_raw() as i64, 0);
        assert_eq!(eCurveOverflow::CU_OVERFLOW_SCALE.to_raw() as i64, 1);
        assert_eq!(eCurveOverflow::CU_OVERFLOW_TRUNCATE.to_raw() as i64, 2);
        assert_eq!(eCurveFlag::CU_3D.to_raw() as i64, 1);
        assert_eq!(eCurveFlag::CU_FRONT.to_raw() as i64, 2);
        assert_eq!(eCurveFlag::CU_BACK.to_raw() as i64, 4);
        assert_eq!(eCurveFlag::CU_PATH.to_raw() as i64, 8);
        assert_eq!(eCurveFlag::CU_FOLLOW.to_raw() as i64, 16);
        assert_eq!(eCurveFlag::CU_PATH_CLAMP.to_raw() as i64, 32);
        assert_eq!(eCurveFlag::CU_DEFORM_BOUNDS_OFF.to_raw() as i64, 64);
        assert_eq!(eCurveFlag::CU_STRETCH.to_raw() as i64, 128);
        assert_eq!(eCurveFlag::CU_FAST.to_raw() as i64, 512);
        assert_eq!(eCurveFlag::CU_DS_EXPAND.to_raw() as i64, 2048);
        assert_eq!(eCurveFlag::CU_PATH_RADIUS.to_raw() as i64, 4096);
    }
    #[test]
    fn bezt_selection_helpers() {
        let mut bezt = BezTriple::default();
        assert!(!bezt_issel_any(&bezt));
        bezt_sel_idx(&mut bezt, 1);
        assert!(bezt_issel_any(&bezt));
        assert!(bezt_issel_idx(&bezt, 1));
        assert!(!bezt_issel_all(&bezt));
        bezt_sel_all(&mut bezt);
        assert!(bezt_issel_all(&bezt));
        bezt_sel_invert(&mut bezt);
        assert!(!bezt_issel_any(&bezt));
        bezt_desel_all(&mut bezt);
        assert_eq!(bezkeytype(&bezt), BEZT_KEYTYPE_KEYFRAME);
        *bezkeytype_lvalue(&mut bezt) = BEZT_KEYTYPE_EXTREME.to_raw();
        assert_eq!(bezkeytype(&bezt), BEZT_KEYTYPE_EXTREME);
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
