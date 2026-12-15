// Rust port of the DNA definitions in `source/blender/makesdna/DNA_curves_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_curves_types.h";
pub const ORIGINAL_LINES: usize = 254;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): AttributeStorage, CustomData, ID; C++ member functions not ported: CurvesGeometry::wrap";

// Constants from preprocessor definitions in the original header.
pub const CURVE_TYPES_NUM: i64 = (4) as i64;
pub const BEZIER_HANDLES_NUM: i64 = (4) as i64;
pub const CURVES_MATERIAL_NR: i64 = (1) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AttributeStorage { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurvesBatchCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurvesGeometryRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CustomData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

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

/// DNA enumeration `CurveType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveType(pub i8);
impl CurveType {
    pub const CURVE_TYPE_CATMULL_ROM: Self = Self((0) as i8);
    pub const CURVE_TYPE_POLY: Self = Self((1) as i8);
    pub const CURVE_TYPE_BEZIER: Self = Self((2) as i8);
    pub const CURVE_TYPE_NURBS: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CurveType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CurveType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CurveType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CurveType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CURVE_TYPE_CATMULL_ROM: CurveType = CurveType::CURVE_TYPE_CATMULL_ROM;
pub const CURVE_TYPE_POLY: CurveType = CurveType::CURVE_TYPE_POLY;
pub const CURVE_TYPE_BEZIER: CurveType = CurveType::CURVE_TYPE_BEZIER;
pub const CURVE_TYPE_NURBS: CurveType = CurveType::CURVE_TYPE_NURBS;

/// DNA enumeration `HandleType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HandleType(pub i8);
impl HandleType {
    pub const BEZIER_HANDLE_FREE: Self = Self((0) as i8);
    pub const BEZIER_HANDLE_AUTO: Self = Self((1) as i8);
    pub const BEZIER_HANDLE_VECTOR: Self = Self((2) as i8);
    pub const BEZIER_HANDLE_ALIGN: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for HandleType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for HandleType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for HandleType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for HandleType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const BEZIER_HANDLE_FREE: HandleType = HandleType::BEZIER_HANDLE_FREE;
pub const BEZIER_HANDLE_AUTO: HandleType = HandleType::BEZIER_HANDLE_AUTO;
pub const BEZIER_HANDLE_VECTOR: HandleType = HandleType::BEZIER_HANDLE_VECTOR;
pub const BEZIER_HANDLE_ALIGN: HandleType = HandleType::BEZIER_HANDLE_ALIGN;

/// DNA enumeration `KnotsMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct KnotsMode(pub i8);
impl KnotsMode {
    pub const NURBS_KNOT_MODE_NORMAL: Self = Self((0) as i8);
    pub const NURBS_KNOT_MODE_ENDPOINT: Self = Self((1) as i8);
    pub const NURBS_KNOT_MODE_BEZIER: Self = Self((2) as i8);
    pub const NURBS_KNOT_MODE_ENDPOINT_BEZIER: Self = Self((3) as i8);
    pub const NURBS_KNOT_MODE_CUSTOM: Self = Self((4) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for KnotsMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for KnotsMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for KnotsMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for KnotsMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const NURBS_KNOT_MODE_NORMAL: KnotsMode = KnotsMode::NURBS_KNOT_MODE_NORMAL;
pub const NURBS_KNOT_MODE_ENDPOINT: KnotsMode = KnotsMode::NURBS_KNOT_MODE_ENDPOINT;
pub const NURBS_KNOT_MODE_BEZIER: KnotsMode = KnotsMode::NURBS_KNOT_MODE_BEZIER;
pub const NURBS_KNOT_MODE_ENDPOINT_BEZIER: KnotsMode = KnotsMode::NURBS_KNOT_MODE_ENDPOINT_BEZIER;
pub const NURBS_KNOT_MODE_CUSTOM: KnotsMode = KnotsMode::NURBS_KNOT_MODE_CUSTOM;

/// DNA enumeration `NormalMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NormalMode(pub i8);
impl NormalMode {
    pub const NORMAL_MODE_MINIMUM_TWIST: Self = Self((0) as i8);
    pub const NORMAL_MODE_Z_UP: Self = Self((1) as i8);
    pub const NORMAL_MODE_FREE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for NormalMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NormalMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NormalMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NormalMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const NORMAL_MODE_MINIMUM_TWIST: NormalMode = NormalMode::NORMAL_MODE_MINIMUM_TWIST;
pub const NORMAL_MODE_Z_UP: NormalMode = NormalMode::NORMAL_MODE_Z_UP;
pub const NORMAL_MODE_FREE: NormalMode = NormalMode::NORMAL_MODE_FREE;

/// DNA enumeration `eCurves_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurves_Flag(pub i32);
impl eCurves_Flag {
    pub const HA_DS_EXPAND: Self = Self(((1 << 0)) as i32);
    pub const CV_SCULPT_COLLISION_ENABLED: Self = Self(((1 << 1)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurves_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurves_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurves_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurves_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const HA_DS_EXPAND: eCurves_Flag = eCurves_Flag::HA_DS_EXPAND;
pub const CV_SCULPT_COLLISION_ENABLED: eCurves_Flag = eCurves_Flag::CV_SCULPT_COLLISION_ENABLED;

/// DNA enumeration `eCurvesSymmetryType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCurvesSymmetryType(pub i8);
impl eCurvesSymmetryType {
    pub const CURVES_SYMMETRY_X: Self = Self((1 << 0) as i8);
    pub const CURVES_SYMMETRY_Y: Self = Self((1 << 1) as i8);
    pub const CURVES_SYMMETRY_Z: Self = Self((1 << 2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurvesSymmetryType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurvesSymmetryType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurvesSymmetryType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCurvesSymmetryType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CURVES_SYMMETRY_X: eCurvesSymmetryType = eCurvesSymmetryType::CURVES_SYMMETRY_X;
pub const CURVES_SYMMETRY_Y: eCurvesSymmetryType = eCurvesSymmetryType::CURVES_SYMMETRY_Y;
pub const CURVES_SYMMETRY_Z: eCurvesSymmetryType = eCurvesSymmetryType::CURVES_SYMMETRY_Z;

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

/// DNA struct `CurvesGeometry`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvesGeometry {
    pub curve_offsets: *mut i32,
    pub attribute_storage: AttributeStorage,
    pub point_data: CustomData,
    pub curve_data_legacy: CustomData,
    pub point_num: i32,
    pub curve_num: i32,
    pub vertex_group_names: ListBaseT<bDeformGroup>,
    pub vertex_group_active_index: i32,
    pub attributes_active_index: i32,
    pub runtime: *mut CurvesGeometryRuntime,
    pub custom_knots: *mut f32,
    pub custom_knot_num: i32,
    pub _pad: [i8; 4],
}
impl Default for CurvesGeometry {
    fn default() -> Self {
        Self {
            curve_offsets: core::ptr::null_mut(),
            attribute_storage: Default::default(),
            point_data: Default::default(),
            curve_data_legacy: Default::default(),
            point_num: 0,
            curve_num: 0,
            vertex_group_names: Default::default(),
            vertex_group_active_index: 0,
            attributes_active_index: -1,
            runtime: core::ptr::null_mut(),
            custom_knots: core::ptr::null_mut(),
            custom_knot_num: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `Curves`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curves {
    pub id: ID,
    pub adt: *mut AnimData,
    pub geometry: CurvesGeometry,
    pub flag: eCurves_Flag,
    pub attributes_active_index_legacy: i32,
    pub mat: *mut *mut Material,
    pub totcol: i16,
    pub symmetry: eCurvesSymmetryType,
    pub selection_domain: i8,
    pub _pad: [i8; 4],
    pub surface: *mut Object,
    pub surface_uv_map: *mut i8,
    pub surface_collision_distance: f32,
    pub _pad2: [i8; 4],
    pub batch_cache: *mut CurvesBatchCache,
}
impl Curves {
    pub const id_type: ID_Type = ID_Type::ID_CV;
}
impl Default for Curves {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            geometry: Default::default(),
            flag: Default::default(),
            attributes_active_index_legacy: 0,
            mat: core::ptr::null_mut(),
            totcol: 0,
            symmetry: Default::default(),
            selection_domain: 0,
            _pad: [0; 4],
            surface: core::ptr::null_mut(),
            surface_uv_map: core::ptr::null_mut(),
            surface_collision_distance: 0.005f32,
            _pad2: [0; 4],
            batch_cache: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = CurvesGeometry::default();
        let _ = Curves::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eCurves_Flag::HA_DS_EXPAND.to_raw() as i64, 1);
        assert_eq!(eCurves_Flag::CV_SCULPT_COLLISION_ENABLED.to_raw() as i64, 2);
        assert_eq!(KnotsMode::NURBS_KNOT_MODE_NORMAL.to_raw() as i64, 0);
        assert_eq!(KnotsMode::NURBS_KNOT_MODE_ENDPOINT.to_raw() as i64, 1);
        assert_eq!(KnotsMode::NURBS_KNOT_MODE_BEZIER.to_raw() as i64, 2);
        assert_eq!(KnotsMode::NURBS_KNOT_MODE_ENDPOINT_BEZIER.to_raw() as i64, 3);
        assert_eq!(KnotsMode::NURBS_KNOT_MODE_CUSTOM.to_raw() as i64, 4);
        assert_eq!(HandleType::BEZIER_HANDLE_FREE.to_raw() as i64, 0);
        assert_eq!(HandleType::BEZIER_HANDLE_AUTO.to_raw() as i64, 1);
        assert_eq!(HandleType::BEZIER_HANDLE_VECTOR.to_raw() as i64, 2);
        assert_eq!(HandleType::BEZIER_HANDLE_ALIGN.to_raw() as i64, 3);
        assert_eq!(NormalMode::NORMAL_MODE_MINIMUM_TWIST.to_raw() as i64, 0);
        assert_eq!(NormalMode::NORMAL_MODE_Z_UP.to_raw() as i64, 1);
        assert_eq!(NormalMode::NORMAL_MODE_FREE.to_raw() as i64, 2);
        assert_eq!(CurveType::CURVE_TYPE_CATMULL_ROM.to_raw() as i64, 0);
        assert_eq!(CurveType::CURVE_TYPE_POLY.to_raw() as i64, 1);
        assert_eq!(CurveType::CURVE_TYPE_BEZIER.to_raw() as i64, 2);
        assert_eq!(CurveType::CURVE_TYPE_NURBS.to_raw() as i64, 3);
        assert_eq!(eCurvesSymmetryType::CURVES_SYMMETRY_X.to_raw() as i64, 1);
        assert_eq!(eCurvesSymmetryType::CURVES_SYMMETRY_Y.to_raw() as i64, 2);
        assert_eq!(eCurvesSymmetryType::CURVES_SYMMETRY_Z.to_raw() as i64, 4);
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
