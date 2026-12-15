// Rust port of the DNA definitions in `source/blender/makesdna/DNA_freestyle_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_freestyle_types.h";
pub const ORIGINAL_LINES: usize = 142;
pub const STATUS: &str = "written";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FreestyleLineStyle { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Text { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eFreestyleConfig_Flags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleConfig_Flags(pub i32);
impl eFreestyleConfig_Flags {
    pub const FREESTYLE_SUGGESTIVE_CONTOURS_FLAG: Self = Self((1 << 0) as i32);
    pub const FREESTYLE_RIDGES_AND_VALLEYS_FLAG: Self = Self((1 << 1) as i32);
    pub const FREESTYLE_MATERIAL_BOUNDARIES_FLAG: Self = Self((1 << 2) as i32);
    pub const FREESTYLE_FACE_SMOOTHNESS_FLAG: Self = Self((1 << 3) as i32);
    pub const FREESTYLE_CULLING: Self = Self((1 << 5) as i32);
    pub const FREESTYLE_VIEW_MAP_CACHE: Self = Self((1 << 6) as i32);
    pub const FREESTYLE_AS_RENDER_PASS: Self = Self((1 << 7) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleConfig_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleConfig_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleConfig_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleConfig_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_SUGGESTIVE_CONTOURS_FLAG: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_SUGGESTIVE_CONTOURS_FLAG;
pub const FREESTYLE_RIDGES_AND_VALLEYS_FLAG: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_RIDGES_AND_VALLEYS_FLAG;
pub const FREESTYLE_MATERIAL_BOUNDARIES_FLAG: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_MATERIAL_BOUNDARIES_FLAG;
pub const FREESTYLE_FACE_SMOOTHNESS_FLAG: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_FACE_SMOOTHNESS_FLAG;
pub const FREESTYLE_CULLING: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_CULLING;
pub const FREESTYLE_VIEW_MAP_CACHE: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_VIEW_MAP_CACHE;
pub const FREESTYLE_AS_RENDER_PASS: eFreestyleConfig_Flags = eFreestyleConfig_Flags::FREESTYLE_AS_RENDER_PASS;

/// DNA enumeration `eFreestyleControl_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleControl_Mode(pub i32);
impl eFreestyleControl_Mode {
    pub const FREESTYLE_CONTROL_SCRIPT_MODE: Self = Self((1) as i32);
    pub const FREESTYLE_CONTROL_EDITOR_MODE: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleControl_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleControl_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleControl_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleControl_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_CONTROL_SCRIPT_MODE: eFreestyleControl_Mode = eFreestyleControl_Mode::FREESTYLE_CONTROL_SCRIPT_MODE;
pub const FREESTYLE_CONTROL_EDITOR_MODE: eFreestyleControl_Mode = eFreestyleControl_Mode::FREESTYLE_CONTROL_EDITOR_MODE;

/// DNA enumeration `eFreestyleLineSet_Flags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleLineSet_Flags(pub i32);
impl eFreestyleLineSet_Flags {
    pub const FREESTYLE_LINESET_CURRENT: Self = Self((1 << 0) as i32);
    pub const FREESTYLE_LINESET_ENABLED: Self = Self((1 << 1) as i32);
    pub const FREESTYLE_LINESET_FE_NOT: Self = Self((1 << 2) as i32);
    pub const FREESTYLE_LINESET_FE_AND: Self = Self((1 << 3) as i32);
    pub const FREESTYLE_LINESET_GR_NOT: Self = Self((1 << 4) as i32);
    pub const FREESTYLE_LINESET_FM_NOT: Self = Self((1 << 5) as i32);
    pub const FREESTYLE_LINESET_FM_BOTH: Self = Self((1 << 6) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleLineSet_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleLineSet_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleLineSet_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleLineSet_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_LINESET_CURRENT: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_CURRENT;
pub const FREESTYLE_LINESET_ENABLED: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_ENABLED;
pub const FREESTYLE_LINESET_FE_NOT: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_FE_NOT;
pub const FREESTYLE_LINESET_FE_AND: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_FE_AND;
pub const FREESTYLE_LINESET_GR_NOT: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_GR_NOT;
pub const FREESTYLE_LINESET_FM_NOT: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_FM_NOT;
pub const FREESTYLE_LINESET_FM_BOTH: eFreestyleLineSet_Flags = eFreestyleLineSet_Flags::FREESTYLE_LINESET_FM_BOTH;

/// DNA enumeration `eFreestyleLineSet_Selection` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleLineSet_Selection(pub i32);
impl eFreestyleLineSet_Selection {
    pub const FREESTYLE_SEL_VISIBILITY: Self = Self((1 << 0) as i32);
    pub const FREESTYLE_SEL_EDGE_TYPES: Self = Self((1 << 1) as i32);
    pub const FREESTYLE_SEL_GROUP: Self = Self((1 << 2) as i32);
    pub const FREESTYLE_SEL_IMAGE_BORDER: Self = Self((1 << 3) as i32);
    pub const FREESTYLE_SEL_FACE_MARK: Self = Self((1 << 4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleLineSet_Selection { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleLineSet_Selection { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleLineSet_Selection { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleLineSet_Selection { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_SEL_VISIBILITY: eFreestyleLineSet_Selection = eFreestyleLineSet_Selection::FREESTYLE_SEL_VISIBILITY;
pub const FREESTYLE_SEL_EDGE_TYPES: eFreestyleLineSet_Selection = eFreestyleLineSet_Selection::FREESTYLE_SEL_EDGE_TYPES;
pub const FREESTYLE_SEL_GROUP: eFreestyleLineSet_Selection = eFreestyleLineSet_Selection::FREESTYLE_SEL_GROUP;
pub const FREESTYLE_SEL_IMAGE_BORDER: eFreestyleLineSet_Selection = eFreestyleLineSet_Selection::FREESTYLE_SEL_IMAGE_BORDER;
pub const FREESTYLE_SEL_FACE_MARK: eFreestyleLineSet_Selection = eFreestyleLineSet_Selection::FREESTYLE_SEL_FACE_MARK;

/// DNA enumeration `eFreestyleLineSet_EdgeTypes` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleLineSet_EdgeTypes(pub i32);
impl eFreestyleLineSet_EdgeTypes {
    pub const FREESTYLE_FE_SILHOUETTE: Self = Self((1 << 0) as i32);
    pub const FREESTYLE_FE_BORDER: Self = Self((1 << 1) as i32);
    pub const FREESTYLE_FE_CREASE: Self = Self((1 << 2) as i32);
    pub const FREESTYLE_FE_RIDGE_VALLEY: Self = Self((1 << 3) as i32);
    pub const FREESTYLE_FE_SUGGESTIVE_CONTOUR: Self = Self((1 << 5) as i32);
    pub const FREESTYLE_FE_MATERIAL_BOUNDARY: Self = Self((1 << 6) as i32);
    pub const FREESTYLE_FE_CONTOUR: Self = Self((1 << 7) as i32);
    pub const FREESTYLE_FE_EXTERNAL_CONTOUR: Self = Self((1 << 8) as i32);
    pub const FREESTYLE_FE_EDGE_MARK: Self = Self((1 << 9) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleLineSet_EdgeTypes { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleLineSet_EdgeTypes { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleLineSet_EdgeTypes { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleLineSet_EdgeTypes { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_FE_SILHOUETTE: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_SILHOUETTE;
pub const FREESTYLE_FE_BORDER: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_BORDER;
pub const FREESTYLE_FE_CREASE: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_CREASE;
pub const FREESTYLE_FE_RIDGE_VALLEY: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_RIDGE_VALLEY;
pub const FREESTYLE_FE_SUGGESTIVE_CONTOUR: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_SUGGESTIVE_CONTOUR;
pub const FREESTYLE_FE_MATERIAL_BOUNDARY: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_MATERIAL_BOUNDARY;
pub const FREESTYLE_FE_CONTOUR: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_CONTOUR;
pub const FREESTYLE_FE_EXTERNAL_CONTOUR: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_EXTERNAL_CONTOUR;
pub const FREESTYLE_FE_EDGE_MARK: eFreestyleLineSet_EdgeTypes = eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_EDGE_MARK;

/// DNA enumeration `eFreestyleLineSet_QI` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleLineSet_QI(pub i16);
impl eFreestyleLineSet_QI {
    pub const FREESTYLE_QI_VISIBLE: Self = Self((1) as i16);
    pub const FREESTYLE_QI_HIDDEN: Self = Self((2) as i16);
    pub const FREESTYLE_QI_RANGE: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleLineSet_QI { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleLineSet_QI { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleLineSet_QI { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleLineSet_QI { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_QI_VISIBLE: eFreestyleLineSet_QI = eFreestyleLineSet_QI::FREESTYLE_QI_VISIBLE;
pub const FREESTYLE_QI_HIDDEN: eFreestyleLineSet_QI = eFreestyleLineSet_QI::FREESTYLE_QI_HIDDEN;
pub const FREESTYLE_QI_RANGE: eFreestyleLineSet_QI = eFreestyleLineSet_QI::FREESTYLE_QI_RANGE;

/// DNA enumeration `eFreestyleRaycastingAlgorithm` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFreestyleRaycastingAlgorithm(pub i32);
impl eFreestyleRaycastingAlgorithm {
    pub const FREESTYLE_ALGO_REGULAR: Self = Self((1) as i32);
    pub const FREESTYLE_ALGO_FAST: Self = Self((2) as i32);
    pub const FREESTYLE_ALGO_VERYFAST: Self = Self((3) as i32);
    pub const FREESTYLE_ALGO_CULLED_ADAPTIVE_TRADITIONAL: Self = Self((4) as i32);
    pub const FREESTYLE_ALGO_ADAPTIVE_TRADITIONAL: Self = Self((5) as i32);
    pub const FREESTYLE_ALGO_CULLED_ADAPTIVE_CUMULATIVE: Self = Self((6) as i32);
    pub const FREESTYLE_ALGO_ADAPTIVE_CUMULATIVE: Self = Self((7) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFreestyleRaycastingAlgorithm { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleRaycastingAlgorithm { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleRaycastingAlgorithm { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleRaycastingAlgorithm { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FREESTYLE_ALGO_REGULAR: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_REGULAR;
pub const FREESTYLE_ALGO_FAST: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_FAST;
pub const FREESTYLE_ALGO_VERYFAST: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_VERYFAST;
pub const FREESTYLE_ALGO_CULLED_ADAPTIVE_TRADITIONAL: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_CULLED_ADAPTIVE_TRADITIONAL;
pub const FREESTYLE_ALGO_ADAPTIVE_TRADITIONAL: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_ADAPTIVE_TRADITIONAL;
pub const FREESTYLE_ALGO_CULLED_ADAPTIVE_CUMULATIVE: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_CULLED_ADAPTIVE_CUMULATIVE;
pub const FREESTYLE_ALGO_ADAPTIVE_CUMULATIVE: eFreestyleRaycastingAlgorithm = eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_ADAPTIVE_CUMULATIVE;

/// DNA struct `FreestyleLineSet`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreestyleLineSet {
    pub next: *mut FreestyleLineSet,
    pub prev: *mut FreestyleLineSet,
    pub name: [i8; 64],
    pub flags: eFreestyleLineSet_Flags,
    pub selection: eFreestyleLineSet_Selection,
    pub qi: eFreestyleLineSet_QI,
    pub _pad1: [i8; 2],
    pub qi_start: i32,
    pub qi_end: i32,
    pub edge_types: eFreestyleLineSet_EdgeTypes,
    pub exclude_edge_types: eFreestyleLineSet_EdgeTypes,
    pub _pad2: [i8; 4],
    pub group: *mut Collection,
    pub linestyle: *mut FreestyleLineStyle,
}
impl Default for FreestyleLineSet {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flags: Default::default(),
            selection: Default::default(),
            qi: Default::default(),
            _pad1: [0; 2],
            qi_start: 0,
            qi_end: 0,
            edge_types: Default::default(),
            exclude_edge_types: Default::default(),
            _pad2: [0; 4],
            group: core::ptr::null_mut(),
            linestyle: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `FreestyleModuleConfig`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreestyleModuleConfig {
    pub next: *mut FreestyleModuleConfig,
    pub prev: *mut FreestyleModuleConfig,
    pub script: *mut Text,
    pub is_displayed: i16,
    pub _pad: [i8; 6],
}
impl Default for FreestyleModuleConfig {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            script: core::ptr::null_mut(),
            is_displayed: 0,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `FreestyleConfig`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreestyleConfig {
    pub modules: ListBaseT<FreestyleModuleConfig>,
    pub mode: eFreestyleControl_Mode,
    pub raycasting_algorithm: i32,
    pub flags: eFreestyleConfig_Flags,
    pub sphere_radius: f32,
    pub dkr_epsilon: f32,
    pub crease_angle: f32,
    pub linesets: ListBaseT<FreestyleLineSet>,
}
impl Default for FreestyleConfig {
    fn default() -> Self {
        Self {
            modules: Default::default(),
            mode: Default::default(),
            raycasting_algorithm: 0,
            flags: Default::default(),
            sphere_radius: 0.0,
            dkr_epsilon: 0.0,
            crease_angle: 0.0,
            linesets: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = FreestyleLineSet::default();
        let _ = FreestyleModuleConfig::default();
        let _ = FreestyleConfig::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_SUGGESTIVE_CONTOURS_FLAG.to_raw() as i64, 1);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_RIDGES_AND_VALLEYS_FLAG.to_raw() as i64, 2);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_MATERIAL_BOUNDARIES_FLAG.to_raw() as i64, 4);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_FACE_SMOOTHNESS_FLAG.to_raw() as i64, 8);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_CULLING.to_raw() as i64, 32);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_VIEW_MAP_CACHE.to_raw() as i64, 64);
        assert_eq!(eFreestyleConfig_Flags::FREESTYLE_AS_RENDER_PASS.to_raw() as i64, 128);
        assert_eq!(eFreestyleLineSet_Selection::FREESTYLE_SEL_VISIBILITY.to_raw() as i64, 1);
        assert_eq!(eFreestyleLineSet_Selection::FREESTYLE_SEL_EDGE_TYPES.to_raw() as i64, 2);
        assert_eq!(eFreestyleLineSet_Selection::FREESTYLE_SEL_GROUP.to_raw() as i64, 4);
        assert_eq!(eFreestyleLineSet_Selection::FREESTYLE_SEL_IMAGE_BORDER.to_raw() as i64, 8);
        assert_eq!(eFreestyleLineSet_Selection::FREESTYLE_SEL_FACE_MARK.to_raw() as i64, 16);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_REGULAR.to_raw() as i64, 1);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_FAST.to_raw() as i64, 2);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_VERYFAST.to_raw() as i64, 3);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_CULLED_ADAPTIVE_TRADITIONAL.to_raw() as i64, 4);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_ADAPTIVE_TRADITIONAL.to_raw() as i64, 5);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_CULLED_ADAPTIVE_CUMULATIVE.to_raw() as i64, 6);
        assert_eq!(eFreestyleRaycastingAlgorithm::FREESTYLE_ALGO_ADAPTIVE_CUMULATIVE.to_raw() as i64, 7);
        assert_eq!(eFreestyleLineSet_QI::FREESTYLE_QI_VISIBLE.to_raw() as i64, 1);
        assert_eq!(eFreestyleLineSet_QI::FREESTYLE_QI_HIDDEN.to_raw() as i64, 2);
        assert_eq!(eFreestyleLineSet_QI::FREESTYLE_QI_RANGE.to_raw() as i64, 3);
        assert_eq!(eFreestyleControl_Mode::FREESTYLE_CONTROL_SCRIPT_MODE.to_raw() as i64, 1);
        assert_eq!(eFreestyleControl_Mode::FREESTYLE_CONTROL_EDITOR_MODE.to_raw() as i64, 2);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_SILHOUETTE.to_raw() as i64, 1);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_BORDER.to_raw() as i64, 2);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_CREASE.to_raw() as i64, 4);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_RIDGE_VALLEY.to_raw() as i64, 8);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_SUGGESTIVE_CONTOUR.to_raw() as i64, 32);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_MATERIAL_BOUNDARY.to_raw() as i64, 64);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_CONTOUR.to_raw() as i64, 128);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_EXTERNAL_CONTOUR.to_raw() as i64, 256);
        assert_eq!(eFreestyleLineSet_EdgeTypes::FREESTYLE_FE_EDGE_MARK.to_raw() as i64, 512);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_CURRENT.to_raw() as i64, 1);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_ENABLED.to_raw() as i64, 2);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_FE_NOT.to_raw() as i64, 4);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_FE_AND.to_raw() as i64, 8);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_GR_NOT.to_raw() as i64, 16);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_FM_NOT.to_raw() as i64, 32);
        assert_eq!(eFreestyleLineSet_Flags::FREESTYLE_LINESET_FM_BOTH.to_raw() as i64, 64);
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
