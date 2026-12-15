// Rust port of Blender's `source/blender/makesdna/DNA_object_types.h` (DNA data definitions).
//
// Field order and the explicit `_pad*` members mirror the C++ structs
// exactly: DNA layout is part of the .blend file format, so these types
// are `#[repr(C)]` and padding is preserved rather than recomputed.
// Pointer fields stay raw pointers (non-owning, as in DNA; null by
// default), char buffers stay fixed-size `[i8; N]` arrays, and C++
// flag/plain enums become transparent newtypes over their DNA integer
// type so flag combinations and values read from older files remain
// representable. Neighbour types used by value are duplicated locally
// (marked as such) until module wiring dedupes them; pointer-only
// neighbours are opaque. Deprecated DNA members kept under
// `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_object_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 790;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Object methods object_to_world, world_to_object (declared in header, bodies live outside it; zero-initialisation is covered by Default)";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Doubly-linked list head, duplicated from `DNA_listBase.h`.
/// Written to .blend files as two pointers; never change this layout.
#[derive(Copy, Debug, Hash)]
#[repr(C)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}

impl Default for ListBase {
    fn default() -> Self {
        Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }
    }
}

/// Typed list head; layout-identical to `ListBase` (two pointers).
#[derive(Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}

impl<T> ListBaseT<T> {
    pub const EMPTY: Self = Self {
        first_: core::ptr::null_mut(),
        last_: core::ptr::null_mut(),
    };

    pub fn is_empty(&self) -> bool {
        self.first_.is_null()
    }

    pub fn is_single(&self) -> bool {
        !self.first_.is_null() && self.last_ == self.first_
    }

    pub fn clear_no_delete(&mut self) {
        self.first_ = core::ptr::null_mut();
        self.last_ = core::ptr::null_mut();
    }

    pub fn first(&self) -> *mut T {
        self.first_
    }

    pub fn last(&self) -> *mut T {
        self.last_
    }
}

impl<T> Default for ListBaseT<T> {
    fn default() -> Self {
        Self::EMPTY
    }
}

// Manual impls without a `T: Copy` bound: the head is just two raw
// pointers, and list element types are often themselves non-Copy or
// contain a ListBaseT of their own type.
impl<T> Clone for ListBaseT<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for ListBaseT<T> {}

/// Neighbour type duplicated from `DNA_ID_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ID_Type(pub u16);
#[allow(non_upper_case_globals)]
impl ID_Type {
    pub const ID_SCE: Self = Self(17235);
    pub const ID_LI: Self = Self(18764);
    pub const ID_OB: Self = Self(16975);
    pub const ID_ME: Self = Self(17741);
    pub const ID_CU_LEGACY: Self = Self(21827);
    pub const ID_MB: Self = Self(16973);
    pub const ID_MA: Self = Self(16717);
    pub const ID_TE: Self = Self(17748);
    pub const ID_IM: Self = Self(19785);
    pub const ID_LT: Self = Self(21580);
    pub const ID_LA: Self = Self(16716);
    pub const ID_CA: Self = Self(16707);
    pub const ID_KE: Self = Self(17739);
    pub const ID_WO: Self = Self(20311);
    pub const ID_SCR: Self = Self(21075);
    pub const ID_VF: Self = Self(18006);
    pub const ID_TXT: Self = Self(22612);
    pub const ID_SPK: Self = Self(19283);
    pub const ID_SO: Self = Self(20307);
    pub const ID_GR: Self = Self(21063);
    pub const ID_AR: Self = Self(21057);
    pub const ID_AC: Self = Self(17217);
    pub const ID_NT: Self = Self(21582);
    pub const ID_BR: Self = Self(21058);
    pub const ID_PA: Self = Self(16720);
    pub const ID_GD_LEGACY: Self = Self(17479);
    pub const ID_WM: Self = Self(19799);
    pub const ID_MC: Self = Self(17229);
    pub const ID_MSK: Self = Self(21325);
    pub const ID_LS: Self = Self(21324);
    pub const ID_PAL: Self = Self(19536);
    pub const ID_PC: Self = Self(17232);
    pub const ID_CF: Self = Self(17987);
    pub const ID_WS: Self = Self(21335);
    pub const ID_LP: Self = Self(20556);
    pub const ID_CV: Self = Self(22083);
    pub const ID_PT: Self = Self(21584);
    pub const ID_VO: Self = Self(20310);
    pub const ID_GP: Self = Self(20551);
    pub const ID_OV: Self = Self(22095);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ID_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ID_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ID_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ID_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ID_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ID_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ID_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for ID_Type {
    fn from(bits: u16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eAnimViz_RecalcFlags(pub i16);
#[allow(non_upper_case_globals)]
impl eAnimViz_RecalcFlags {
    pub const ANIMVIZ_RECALC_PATHS: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eAnimViz_RecalcFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eAnimViz_RecalcFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eAnimViz_RecalcFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eAnimViz_RecalcFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eAnimViz_RecalcFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eAnimViz_RecalcFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eAnimViz_RecalcFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eAnimViz_RecalcFlags {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_object_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eDrawType(pub i8);
#[allow(non_upper_case_globals)]
impl eDrawType {
    pub const OB_BOUNDBOX: Self = Self(1);
    pub const OB_WIRE: Self = Self(2);
    pub const OB_SOLID: Self = Self(3);
    pub const OB_MATERIAL: Self = Self(4);
    pub const OB_TEXTURE: Self = Self(5);
    pub const OB_RENDER: Self = Self(6);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eDrawType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eDrawType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eDrawType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eDrawType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eDrawType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eDrawType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eDrawType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eDrawType {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMotionPath_BakeFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eMotionPath_BakeFlag {
    pub const MOTIONPATH_BAKE_HEADS: Self = Self(2);
    pub const MOTIONPATH_BAKE_HAS_PATHS: Self = Self(4);
    pub const MOTIONPATH_BAKE_CAMERA_SPACE: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMotionPath_BakeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMotionPath_BakeFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMotionPath_BakeFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMotionPath_BakeFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMotionPath_BakeFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMotionPath_BakeFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMotionPath_BakeFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eMotionPath_BakeFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMotionPath_Ranges(pub i16);
#[allow(non_upper_case_globals)]
impl eMotionPath_Ranges {
    pub const MOTIONPATH_RANGE_SCENE: Self = Self(0);
    pub const MOTIONPATH_RANGE_KEYS_SELECTED: Self = Self(1);
    pub const MOTIONPATH_RANGE_KEYS_ALL: Self = Self(2);
    pub const MOTIONPATH_RANGE_MANUAL: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMotionPath_Ranges {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMotionPath_Ranges {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMotionPath_Ranges {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMotionPath_Ranges {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMotionPath_Ranges {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMotionPath_Ranges {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMotionPath_Ranges {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eMotionPath_Ranges {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMotionPaths_Types(pub i16);
#[allow(non_upper_case_globals)]
impl eMotionPaths_Types {
    pub const MOTIONPATH_TYPE_RANGE: Self = Self(0);
    pub const MOTIONPATH_TYPE_ACFRA: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMotionPaths_Types {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMotionPaths_Types {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMotionPaths_Types {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMotionPaths_Types {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMotionPaths_Types {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMotionPaths_Types {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMotionPaths_Types {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eMotionPaths_Types {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMotionPaths_ViewFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eMotionPaths_ViewFlag {
    pub const MOTIONPATH_VIEW_FNUMS: Self = Self(1);
    pub const MOTIONPATH_VIEW_KFRAS: Self = Self(2);
    pub const MOTIONPATH_VIEW_KFNOS: Self = Self(4);
    pub const MOTIONPATH_VIEW_KFACT: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMotionPaths_ViewFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMotionPaths_ViewFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMotionPaths_ViewFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMotionPaths_ViewFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMotionPaths_ViewFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMotionPaths_ViewFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMotionPaths_ViewFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eMotionPaths_ViewFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_object_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObjectMode(pub i32);
#[allow(non_upper_case_globals)]
impl eObjectMode {
    pub const OB_MODE_OBJECT: Self = Self(0);
    pub const OB_MODE_EDIT: Self = Self(1);
    pub const OB_MODE_SCULPT: Self = Self(2);
    pub const OB_MODE_VERTEX_PAINT: Self = Self(4);
    pub const OB_MODE_WEIGHT_PAINT: Self = Self(8);
    pub const OB_MODE_TEXTURE_PAINT: Self = Self(16);
    pub const OB_MODE_PARTICLE_EDIT: Self = Self(32);
    pub const OB_MODE_POSE: Self = Self(64);
    pub const OB_MODE_EDIT_GPENCIL_LEGACY: Self = Self(128);
    pub const OB_MODE_PAINT_GREASE_PENCIL: Self = Self(256);
    pub const OB_MODE_SCULPT_GREASE_PENCIL: Self = Self(512);
    pub const OB_MODE_WEIGHT_GREASE_PENCIL: Self = Self(1024);
    pub const OB_MODE_VERTEX_GREASE_PENCIL: Self = Self(2048);
    pub const OB_MODE_SCULPT_CURVES: Self = Self(4096);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObjectMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObjectMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObjectMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObjectMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObjectMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObjectMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObjectMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eObjectMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct IDHash {
    pub data: [i8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: [0; 16],
        }
    }
}

/// Neighbour type duplicated from `DNA_action_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct bAnimVizSettings {
    pub recalc: eAnimViz_RecalcFlags,
    pub path_type: eMotionPaths_Types,
    pub path_step: i16,
    pub path_range: eMotionPath_Ranges,
    pub path_viewflag: eMotionPaths_ViewFlag,
    pub path_bakeflag: eMotionPath_BakeFlag,
    pub _pad: [i8; 4],
    pub path_sf: i32,
    pub path_ef: i32,
    pub path_bc: i32,
    pub path_ac: i32,
}
impl Default for bAnimVizSettings {
    fn default() -> Self {
        Self {
            recalc: Default::default(),
            path_type: Default::default(),
            path_step: 0,
            path_range: Default::default(),
            path_viewflag: eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFRAS | eMotionPaths_ViewFlag::MOTIONPATH_VIEW_KFNOS,
            path_bakeflag: Default::default(),
            _pad: Default::default(),
            path_sf: 1,
            path_ef: 250,
            path_bc: 10,
            path_ac: 10,
        }
    }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: *mut ID,
    pub lib: *mut Library,
    pub asset_data: *mut AssetMetaData,
    pub name: [i8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: *mut IDProperty,
    pub system_properties: *mut IDProperty,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: *mut IDOverrideLibrary,
    pub orig_id: *mut ID,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: *mut LibraryWeakReference,
    pub runtime: *mut ID_Runtime,
}
impl ID {

    /// Two-letter data-block type code stored in the first bytes of `name`.
    pub fn id_type(&self) -> ID_Type {
        ID_Type(u16::from(self.name[0] as u8) | (u16::from(self.name[1] as u8) << 8))
    }
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: core::ptr::null_mut(),
            lib: core::ptr::null_mut(),
            asset_data: core::ptr::null_mut(),
            name: [0; 258],
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            _pad1: core::ptr::null_mut(),
            override_library: core::ptr::null_mut(),
            orig_id: core::ptr::null_mut(),
            py_instance: core::ptr::null_mut(),
            library_weak_reference: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// Opaque neighbour type (defined in DNA_anim_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AnimData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetMetaData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_collection_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Collection {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_effect_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Effect {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_fluidsim_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct FluidsimSettings {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_grease_pencil_modifier_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct GpencilModifierData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDOverrideLibrary {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDProperty {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ID_Runtime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_image_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ImageUser {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Library {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LibraryWeakReference {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_lightprobe_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LightProbeObjectCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_layer_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LightgroupMembership {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_listBase.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LinkData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_material_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Material {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_modifier_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ModifierData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ObjectRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_force_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PartDeflect {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_particle_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ParticleSystem {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PreviewImage {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_rigidbody_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct RigidBodyCon {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_rigidbody_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct RigidBodyOb {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_shader_fx_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ShaderFxData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_force_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct SoftBody {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_action_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bAction {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_constraint_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bConstraint {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_gpencil_legacy_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bGPdata {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_action_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bMotionPath {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_action_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bPose {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_object_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ebDeformGroup_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl ebDeformGroup_Flag {
    pub const DG_LOCK_WEIGHT: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ebDeformGroup_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ebDeformGroup_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ebDeformGroup_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ebDeformGroup_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ebDeformGroup_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ebDeformGroup_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ebDeformGroup_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for ebDeformGroup_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_Flag {
    pub const OB_SELECT: Self = Self(1);
    pub const BA_WAS_SEL: Self = Self(2);
    pub const BA_SNAP_FIX_DEPS_FIASCO: Self = Self(4);
    pub const BA_TEMP_TAG: Self = Self(32);
    pub const BA_TRANSFORM_LOCKED_IN_PLACE: Self = Self(128);
    pub const BA_TRANSFORM_CHILD: Self = Self(256);
    pub const BA_TRANSFORM_PARENT: Self = Self(8192);
    pub const OB_FROMDUPLI: Self = Self(512);
    pub const OB_DONE: Self = Self(1024);
    pub const OB_FLAG_USE_SIMULATION_CACHE: Self = Self(2048);
    pub const OB_FLAG_ACTIVE_CLIPBOARD: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const MAX_VGROUP_NAME: i32 = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ObjectType(pub i16);
#[allow(non_upper_case_globals)]
impl ObjectType {
    pub const OB_EMPTY: Self = Self(0);
    pub const OB_MESH: Self = Self(1);
    pub const OB_CURVES_LEGACY: Self = Self(2);
    pub const OB_SURF: Self = Self(3);
    pub const OB_FONT: Self = Self(4);
    pub const OB_MBALL: Self = Self(5);
    pub const OB_LAMP: Self = Self(10);
    pub const OB_CAMERA: Self = Self(11);
    pub const OB_SPEAKER: Self = Self(12);
    pub const OB_LIGHTPROBE: Self = Self(13);
    pub const OB_LATTICE: Self = Self(22);
    pub const OB_ARMATURE: Self = Self(25);
    pub const OB_GPENCIL_LEGACY: Self = Self(26);
    pub const OB_CURVES: Self = Self(27);
    pub const OB_POINTCLOUD: Self = Self(28);
    pub const OB_VOLUME: Self = Self(29);
    pub const OB_GREASE_PENCIL: Self = Self(30);
    pub const OB_TYPE_MAX: Self = Self(31);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ObjectType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ObjectType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ObjectType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ObjectType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ObjectType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ObjectType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ObjectType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ObjectType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_Partype(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_Partype {
    pub const PAROBJECT: Self = Self(0);
    pub const PARSKEL: Self = Self(4);
    pub const PARVERT1: Self = Self(5);
    pub const PARVERT3: Self = Self(6);
    pub const PARBONE: Self = Self(7);
    pub const PARTYPE: Self = Self(15);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_Partype {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_Partype {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_Partype {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_Partype {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_Partype {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_Partype {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_Partype {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_Partype {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_TransFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_TransFlag {
    pub const OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK: Self = Self(1);
    pub const OB_TRANSFLAG_UNUSED_1: Self = Self(2);
    pub const OB_NEG_SCALE: Self = Self(4);
    pub const OB_TRANSFLAG_UNUSED_3: Self = Self(8);
    pub const OB_DUPLIVERTS: Self = Self(16);
    pub const OB_DUPLIROT: Self = Self(32);
    pub const OB_TRANSFLAG_UNUSED_6: Self = Self(64);
    pub const OB_TRANSFLAG_UNUSED_7: Self = Self(128);
    pub const OB_DUPLICOLLECTION: Self = Self(256);
    pub const OB_DUPLIFACES: Self = Self(512);
    pub const OB_DUPLIFACES_SCALE: Self = Self(1024);
    pub const OB_DUPLIPARTS: Self = Self(2048);
    pub const OB_TRANSFLAG_UNUSED_12: Self = Self(4096);
    pub const OB_NO_CONSTRAINTS: Self = Self(8192);
    pub const OB_PARENT_USE_FINAL_INDICES: Self = Self(16384);
    pub const OB_DUPLI: Self = Self(2832);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_TransFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_TransFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_TransFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_TransFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_TransFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_TransFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_TransFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_TransFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_Axis(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_Axis {
    pub const OB_POSX: Self = Self(0);
    pub const OB_POSY: Self = Self(1);
    pub const OB_POSZ: Self = Self(2);
    pub const OB_NEGX: Self = Self(3);
    pub const OB_NEGY: Self = Self(4);
    pub const OB_NEGZ: Self = Self(5);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_Axis {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_Axis {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_Axis {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_Axis {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_Axis {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_Axis {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_Axis {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_Axis {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_DrawExtraFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_DrawExtraFlag {
    pub const OB_DRAWBOUNDOX: Self = Self(1);
    pub const OB_AXIS: Self = Self(2);
    pub const OB_TEXSPACE: Self = Self(4);
    pub const OB_DRAWNAME: Self = Self(8);
    pub const OB_DRAWWIRE: Self = Self(32);
    pub const OB_DRAW_IN_FRONT: Self = Self(64);
    pub const OB_DRAWTRANSP: Self = Self(128);
    pub const OB_DRAW_ALL_EDGES: Self = Self(256);
    pub const OB_DRAW_NO_SHADOW_CAST: Self = Self(512);
    pub const OB_USE_GPENCIL_LIGHTS: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_DrawExtraFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_DrawExtraFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_DrawExtraFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_DrawExtraFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_DrawExtraFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_DrawExtraFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_DrawExtraFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_DrawExtraFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_EmptyDrawType(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_EmptyDrawType {
    pub const OB_ARROWS: Self = Self(1);
    pub const OB_PLAINAXES: Self = Self(2);
    pub const OB_CIRCLE: Self = Self(3);
    pub const OB_SINGLE_ARROW: Self = Self(4);
    pub const OB_CUBE: Self = Self(5);
    pub const OB_EMPTY_SPHERE: Self = Self(6);
    pub const OB_EMPTY_CONE: Self = Self(7);
    pub const OB_EMPTY_IMAGE: Self = Self(8);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_EmptyDrawType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_EmptyDrawType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_EmptyDrawType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_EmptyDrawType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_EmptyDrawType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_EmptyDrawType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_EmptyDrawType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_EmptyDrawType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGpencil_AddType(pub i32);
#[allow(non_upper_case_globals)]
impl eGpencil_AddType {
    pub const GP_EMPTY: Self = Self(0);
    pub const GP_STROKE: Self = Self(1);
    pub const GP_MONKEY: Self = Self(2);
    pub const GREASE_PENCIL_LINEART_SCENE: Self = Self(3);
    pub const GREASE_PENCIL_LINEART_OBJECT: Self = Self(4);
    pub const GREASE_PENCIL_LINEART_COLLECTION: Self = Self(5);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGpencil_AddType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGpencil_AddType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGpencil_AddType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGpencil_AddType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGpencil_AddType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGpencil_AddType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGpencil_AddType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGpencil_AddType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_BoundType(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_BoundType {
    pub const OB_BOUND_BOX: Self = Self(0);
    pub const OB_BOUND_SPHERE: Self = Self(1);
    pub const OB_BOUND_CYLINDER: Self = Self(2);
    pub const OB_BOUND_CONE: Self = Self(3);
    pub const OB_BOUND_CAPSULE: Self = Self(7);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_BoundType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_BoundType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_BoundType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_BoundType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_BoundType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_BoundType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_BoundType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_BoundType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_VisibilityFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eObject_VisibilityFlag {
    pub const OB_HIDE_VIEWPORT: Self = Self(1);
    pub const OB_HIDE_SELECT: Self = Self(2);
    pub const OB_HIDE_RENDER: Self = Self(4);
    pub const OB_HIDE_CAMERA: Self = Self(8);
    pub const OB_HIDE_DIFFUSE: Self = Self(16);
    pub const OB_HIDE_GLOSSY: Self = Self(32);
    pub const OB_HIDE_TRANSMISSION: Self = Self(64);
    pub const OB_HIDE_VOLUME_SCATTER: Self = Self(128);
    pub const OB_HIDE_SHADOW: Self = Self(256);
    pub const OB_HOLDOUT: Self = Self(512);
    pub const OB_SHADOW_CATCHER: Self = Self(1024);
    pub const OB_HIDE_PROBE_VOLUME: Self = Self(2048);
    pub const OB_HIDE_PROBE_CUBEMAP: Self = Self(4096);
    pub const OB_HIDE_PROBE_PLANAR: Self = Self(8192);
    pub const OB_HIDE_SURFACE_PICK: Self = Self(16384);
    pub const OB_HIDE_RAYCAST: Self = Self(32768);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_VisibilityFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_VisibilityFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_VisibilityFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_VisibilityFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_VisibilityFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_VisibilityFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_VisibilityFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eObject_VisibilityFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_ShapeFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_ShapeFlag {
    pub const OB_SHAPE_LOCK: Self = Self(1);
    pub const OB_SHAPE_FLAG_UNUSED_1: Self = Self(2);
    pub const OB_SHAPE_EDIT_MODE: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_ShapeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_ShapeFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_ShapeFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_ShapeFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_ShapeFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_ShapeFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_ShapeFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_ShapeFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_NlaFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_NlaFlag {
    pub const OB_ADS_UNUSED_1: Self = Self(1);
    pub const OB_ADS_UNUSED_2: Self = Self(2);
    pub const OB_ADS_COLLAPSED: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_NlaFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_NlaFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_NlaFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_NlaFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_NlaFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_NlaFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_NlaFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_NlaFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_ProtectFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eObject_ProtectFlag {
    pub const OB_LOCK_LOCX: Self = Self(1);
    pub const OB_LOCK_LOCY: Self = Self(2);
    pub const OB_LOCK_LOCZ: Self = Self(4);
    pub const OB_LOCK_LOC: Self = Self(7);
    pub const OB_LOCK_ROTX: Self = Self(8);
    pub const OB_LOCK_ROTY: Self = Self(16);
    pub const OB_LOCK_ROTZ: Self = Self(32);
    pub const OB_LOCK_ROT: Self = Self(56);
    pub const OB_LOCK_SCALEX: Self = Self(64);
    pub const OB_LOCK_SCALEY: Self = Self(128);
    pub const OB_LOCK_SCALEZ: Self = Self(256);
    pub const OB_LOCK_SCALE: Self = Self(448);
    pub const OB_LOCK_ROTW: Self = Self(512);
    pub const OB_LOCK_ROT4D: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_ProtectFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_ProtectFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_ProtectFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_ProtectFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_ProtectFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_ProtectFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_ProtectFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObject_ProtectFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_DuplicatorVisibilityFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_DuplicatorVisibilityFlag {
    pub const OB_DUPLI_FLAG_VIEWPORT: Self = Self(1);
    pub const OB_DUPLI_FLAG_RENDER: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_DuplicatorVisibilityFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_DuplicatorVisibilityFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_DuplicatorVisibilityFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_DuplicatorVisibilityFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_DuplicatorVisibilityFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_DuplicatorVisibilityFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_DuplicatorVisibilityFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_DuplicatorVisibilityFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_EmptyImageDepth(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_EmptyImageDepth {
    pub const OB_EMPTY_IMAGE_DEPTH_DEFAULT: Self = Self(0);
    pub const OB_EMPTY_IMAGE_DEPTH_FRONT: Self = Self(1);
    pub const OB_EMPTY_IMAGE_DEPTH_BACK: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_EmptyImageDepth {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_EmptyImageDepth {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_EmptyImageDepth {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_EmptyImageDepth {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_EmptyImageDepth {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_EmptyImageDepth {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_EmptyImageDepth {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_EmptyImageDepth {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_EmptyImageVisibilityFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_EmptyImageVisibilityFlag {
    pub const OB_EMPTY_IMAGE_HIDE_PERSPECTIVE: Self = Self(1);
    pub const OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC: Self = Self(2);
    pub const OB_EMPTY_IMAGE_HIDE_BACK: Self = Self(4);
    pub const OB_EMPTY_IMAGE_HIDE_FRONT: Self = Self(8);
    pub const OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_EmptyImageVisibilityFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_EmptyImageVisibilityFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_EmptyImageVisibilityFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_EmptyImageVisibilityFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_EmptyImageVisibilityFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_EmptyImageVisibilityFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_EmptyImageVisibilityFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_EmptyImageVisibilityFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObject_EmptyImageFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eObject_EmptyImageFlag {
    pub const OB_EMPTY_IMAGE_USE_ALPHA_BLEND: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObject_EmptyImageFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObject_EmptyImageFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObject_EmptyImageFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObject_EmptyImageFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObject_EmptyImageFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObject_EmptyImageFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObject_EmptyImageFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eObject_EmptyImageFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ObjectModifierFlag(pub u8);
#[allow(non_upper_case_globals)]
impl ObjectModifierFlag {
    pub const OB_MODIFIER_FLAG_ADD_REST_POSITION: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ObjectModifierFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ObjectModifierFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ObjectModifierFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ObjectModifierFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ObjectModifierFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ObjectModifierFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ObjectModifierFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for ObjectModifierFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct bDeformGroup {
    pub next: *mut bDeformGroup,
    pub prev: *mut bDeformGroup,
    pub name: [i8; 64],
    pub flag: ebDeformGroup_Flag,
    pub _pad0: [i8; 7],
}
impl Default for bDeformGroup {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flag: Default::default(),
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct bFaceMap {
    pub next: *mut bFaceMap,
    pub prev: *mut bFaceMap,
    pub name: [i8; 64],
    pub flag: i8,
    pub _pad0: [i8; 7],
}
impl Default for bFaceMap {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flag: 0,
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BoundBox {
    pub vec: [[f32; 3]; 8],
}
impl Default for BoundBox {
    fn default() -> Self {
        Self {
            vec: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObjectLineArt_Usage(pub i16);
#[allow(non_upper_case_globals)]
impl eObjectLineArt_Usage {
    pub const OBJECT_LRT_INHERIT: Self = Self(0);
    pub const OBJECT_LRT_INCLUDE: Self = Self(1);
    pub const OBJECT_LRT_OCCLUSION_ONLY: Self = Self(2);
    pub const OBJECT_LRT_EXCLUDE: Self = Self(4);
    pub const OBJECT_LRT_INTERSECTION_ONLY: Self = Self(8);
    pub const OBJECT_LRT_NO_INTERSECTION: Self = Self(16);
    pub const OBJECT_LRT_FORCE_INTERSECTION: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObjectLineArt_Usage {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObjectLineArt_Usage {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObjectLineArt_Usage {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObjectLineArt_Usage {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObjectLineArt_Usage {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObjectLineArt_Usage {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObjectLineArt_Usage {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObjectLineArt_Usage {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObjectLineArt_Flags(pub i16);
#[allow(non_upper_case_globals)]
impl eObjectLineArt_Flags {
    pub const OBJECT_LRT_OWN_CREASE: Self = Self(1);
    pub const OBJECT_LRT_OWN_INTERSECTION_PRIORITY: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObjectLineArt_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObjectLineArt_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObjectLineArt_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObjectLineArt_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObjectLineArt_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObjectLineArt_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObjectLineArt_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eObjectLineArt_Flags {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ObjectLineArt {
    pub usage: eObjectLineArt_Usage,
    pub flags: eObjectLineArt_Flags,
    pub crease_threshold: f32,
    pub intersection_priority: u8,
    pub _pad: [i8; 7],
}
impl Default for ObjectLineArt {
    fn default() -> Self {
        Self {
            usage: eObjectLineArt_Usage::OBJECT_LRT_INHERIT,
            flags: Default::default(),
            crease_threshold: 2.443460952792061,
            intersection_priority: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct LightLinkingRuntime {
    pub light_set_membership: u64,
    pub shadow_set_membership: u64,
    pub receiver_light_set: u8,
    pub blocker_shadow_set: u8,
    pub _pad: [u8; 6],
}
impl Default for LightLinkingRuntime {
    fn default() -> Self {
        Self {
            light_set_membership: 0,
            shadow_set_membership: 0,
            receiver_light_set: 0,
            blocker_shadow_set: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct LightLinking {
    pub receiver_collection: *mut Collection,
    pub blocker_collection: *mut Collection,
    pub runtime: LightLinkingRuntime,
}
impl Default for LightLinking {
    fn default() -> Self {
        Self {
            receiver_collection: core::ptr::null_mut(),
            blocker_collection: core::ptr::null_mut(),
            runtime: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Object {
    pub id: ID,
    pub adt: *mut AnimData,
    pub r#type: ObjectType,
    pub partype: eObject_Partype,
    pub par1: i32,
    pub par2: i32,
    pub par3: i32,
    pub parsubstr: [i8; 64],
    pub parent: *mut Object,
    pub track: *mut Object,
    pub parent_bone_head_tail_factor: f32,
    pub _pad4: [i8; 4],
    pub proxy: *mut Object,
    pub proxy_group: *mut Object,
    pub proxy_from: *mut Object,
    pub poselib: *mut bAction,
    pub pose: *mut bPose,
    pub data: *mut ID,
    pub gpd: *mut bGPdata,
    pub avs: bAnimVizSettings,
    pub mpath: *mut bMotionPath,
    pub effect: ListBaseT<Effect>,
    pub defbase: ListBaseT<bDeformGroup>,
    pub fmaps: ListBaseT<bFaceMap>,
    pub modifiers: ListBaseT<ModifierData>,
    pub greasepencil_modifiers: ListBaseT<GpencilModifierData>,
    pub shader_fx: ListBaseT<ShaderFxData>,
    pub mode: eObjectMode,
    pub restore_mode: eObjectMode,
    pub mat: *mut *mut Material,
    pub matbits: *mut i8,
    pub totcol: i32,
    pub actcol: i32,
    pub loc: [f32; 3],
    pub dloc: [f32; 3],
    pub scale: [f32; 3],
    pub dsize: [f32; 3],
    pub dscale: [f32; 3],
    pub rot: [f32; 3],
    pub drot: [f32; 3],
    pub quat: [f32; 4],
    pub dquat: [f32; 4],
    pub rotAxis: [f32; 3],
    pub drotAxis: [f32; 3],
    pub rotAngle: f32,
    pub drotAngle: f32,
    pub parentinv: [[f32; 4]; 4],
    pub constinv: [[f32; 4]; 4],
    pub lay: u32,
    pub flag: eObject_Flag,
    pub colbits: i16,
    pub transflag: eObject_TransFlag,
    pub protectflag: eObject_ProtectFlag,
    pub trackflag: eObject_Axis,
    pub upflag: eObject_Axis,
    pub nlaflag: eObject_NlaFlag,
    pub _pad1: i8,
    pub duplicator_visibility_flag: eObject_DuplicatorVisibilityFlag,
    pub base_flag: i16,
    pub base_local_view_bits: u16,
    pub col_group: u16,
    pub col_mask: u16,
    pub rotmode: i16,
    pub boundtype: eObject_BoundType,
    pub collision_boundtype: eObject_BoundType,
    pub dtx: eObject_DrawExtraFlag,
    pub dt: eDrawType,
    pub empty_drawtype: eObject_EmptyDrawType,
    pub empty_drawsize: f32,
    pub instance_faces_scale: f32,
    pub index: i16,
    pub actdef: u16,
    pub color: [f32; 4],
    pub visibility_flag: eObject_VisibilityFlag,
    pub softflag: i16,
    pub shapenr: i16,
    pub shapeflag: eObject_ShapeFlag,
    pub _pad3: [i8; 3],
    pub constraints: ListBaseT<bConstraint>,
    pub hooks: ListBaseT<ObHook>,
    pub particlesystem: ListBaseT<ParticleSystem>,
    pub pd: *mut PartDeflect,
    pub soft: *mut SoftBody,
    pub instance_collection: *mut Collection,
    pub fluidsimSettings: *mut FluidsimSettings,
    pub pc_ids: ListBaseT<LinkData>,
    pub rigidbody_object: *mut RigidBodyOb,
    pub rigidbody_constraint: *mut RigidBodyCon,
    pub ima_ofs: [f32; 2],
    pub iuser: *mut ImageUser,
    pub empty_image_visibility_flag: eObject_EmptyImageVisibilityFlag,
    pub empty_image_depth: eObject_EmptyImageDepth,
    pub empty_image_flag: eObject_EmptyImageFlag,
    pub modifier_flag: ObjectModifierFlag,
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub shadow_terminator_shading_offset: f32,
    pub preview: *mut PreviewImage,
    pub lineart: ObjectLineArt,
    pub lightgroup: *mut LightgroupMembership,
    pub light_linking: *mut LightLinking,
    pub lightprobe_cache: *mut LightProbeObjectCache,
    pub runtime: *mut ObjectRuntime,
}
impl Object {
    pub const id_type: ID_Type = ID_Type::ID_OB;
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for Object {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            r#type: ObjectType::OB_EMPTY,
            partype: eObject_Partype::PAROBJECT,
            par1: 0,
            par2: 0,
            par3: 0,
            parsubstr: [0; 64],
            parent: core::ptr::null_mut(),
            track: core::ptr::null_mut(),
            parent_bone_head_tail_factor: 1.0,
            _pad4: Default::default(),
            proxy: core::ptr::null_mut(),
            proxy_group: core::ptr::null_mut(),
            proxy_from: core::ptr::null_mut(),
            poselib: core::ptr::null_mut(),
            pose: core::ptr::null_mut(),
            data: core::ptr::null_mut(),
            gpd: core::ptr::null_mut(),
            avs: Default::default(),
            mpath: core::ptr::null_mut(),
            effect: ListBaseT::EMPTY,
            defbase: ListBaseT::EMPTY,
            fmaps: ListBaseT::EMPTY,
            modifiers: ListBaseT::EMPTY,
            greasepencil_modifiers: ListBaseT::EMPTY,
            shader_fx: ListBaseT::EMPTY,
            mode: eObjectMode::OB_MODE_OBJECT,
            restore_mode: eObjectMode::OB_MODE_OBJECT,
            mat: core::ptr::null_mut(),
            matbits: core::ptr::null_mut(),
            totcol: 0,
            actcol: 0,
            loc: Default::default(),
            dloc: Default::default(),
            scale: [1.0, 1.0, 1.0],
            dsize: Default::default(),
            dscale: [1.0, 1.0, 1.0],
            rot: Default::default(),
            drot: Default::default(),
            quat: [1.0, 0.0, 0.0, 0.0],
            dquat: [1.0, 0.0, 0.0, 0.0],
            rotAxis: [0.0, 1.0, 0.0],
            drotAxis: [0.0, 1.0, 0.0],
            rotAngle: 0.0,
            drotAngle: 0.0,
            parentinv: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            constinv: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            lay: 0,
            flag: eObject_Flag::OB_FLAG_USE_SIMULATION_CACHE,
            colbits: 0,
            transflag: Default::default(),
            protectflag: eObject_ProtectFlag::OB_LOCK_ROT4D,
            trackflag: eObject_Axis::OB_POSY,
            upflag: eObject_Axis::OB_POSZ,
            nlaflag: Default::default(),
            _pad1: Default::default(),
            duplicator_visibility_flag: eObject_DuplicatorVisibilityFlag::OB_DUPLI_FLAG_VIEWPORT | eObject_DuplicatorVisibilityFlag::OB_DUPLI_FLAG_RENDER,
            base_flag: 0,
            base_local_view_bits: 0,
            col_group: 1,
            col_mask: 65535,
            rotmode: 1,
            boundtype: eObject_BoundType::OB_BOUND_BOX,
            collision_boundtype: eObject_BoundType::OB_BOUND_BOX,
            dtx: Default::default(),
            dt: eDrawType::OB_TEXTURE,
            empty_drawtype: eObject_EmptyDrawType::OB_PLAINAXES,
            empty_drawsize: 1.0,
            instance_faces_scale: 1.0,
            index: 0,
            actdef: 0,
            color: [1.0, 1.0, 1.0, 1.0],
            visibility_flag: Default::default(),
            softflag: 0,
            shapenr: 0,
            shapeflag: Default::default(),
            _pad3: Default::default(),
            constraints: ListBaseT::EMPTY,
            hooks: ListBaseT::EMPTY,
            particlesystem: ListBaseT::EMPTY,
            pd: core::ptr::null_mut(),
            soft: core::ptr::null_mut(),
            instance_collection: core::ptr::null_mut(),
            fluidsimSettings: core::ptr::null_mut(),
            pc_ids: ListBaseT::EMPTY,
            rigidbody_object: core::ptr::null_mut(),
            rigidbody_constraint: core::ptr::null_mut(),
            ima_ofs: [-0.5, -0.5],
            iuser: core::ptr::null_mut(),
            empty_image_visibility_flag: Default::default(),
            empty_image_depth: eObject_EmptyImageDepth::OB_EMPTY_IMAGE_DEPTH_DEFAULT,
            empty_image_flag: Default::default(),
            modifier_flag: Default::default(),
            shadow_terminator_normal_offset: 0.0,
            shadow_terminator_geometry_offset: 0.1,
            shadow_terminator_shading_offset: 0.0,
            preview: core::ptr::null_mut(),
            lineart: Default::default(),
            lightgroup: core::ptr::null_mut(),
            light_linking: core::ptr::null_mut(),
            lightprobe_cache: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ObHook {
    pub next: *mut ObHook,
    pub prev: *mut ObHook,
    pub parent: *mut Object,
    pub parentinv: [[f32; 4]; 4],
    pub mat: [[f32; 4]; 4],
    pub cent: [f32; 3],
    pub falloff: f32,
    pub name: [i8; 64],
    pub indexar: *mut i32,
    pub totindex: i32,
    pub curindex: i32,
    pub r#type: i16,
    pub active: i16,
    pub force: f32,
}
impl Default for ObHook {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            parent: core::ptr::null_mut(),
            parentinv: Default::default(),
            mat: Default::default(),
            cent: Default::default(),
            falloff: 0.0,
            name: [0; 64],
            indexar: core::ptr::null_mut(),
            totindex: 0,
            curindex: 0,
            r#type: 0,
            active: 0,
            force: 0.0,
        }
    }
}

pub const SELECT: i32 = 1;

/// `OB_TYPE_SUPPORT_MATERIAL` from the original header.
pub fn ob_type_support_material(object_type: ObjectType) -> bool {
    (ObjectType::OB_MESH.0..=ObjectType::OB_MBALL.0).contains(&object_type.0)
        || (ObjectType::OB_CURVES.0..=ObjectType::OB_GREASE_PENCIL.0).contains(&object_type.0)
}

/// `OB_TYPE_IS_GEOMETRY` from the original header.
pub fn ob_type_is_geometry(object_type: ObjectType) -> bool {
    matches!(
        object_type,
        ObjectType::OB_MESH
            | ObjectType::OB_SURF
            | ObjectType::OB_FONT
            | ObjectType::OB_MBALL
            | ObjectType::OB_CURVES_LEGACY
            | ObjectType::OB_CURVES
            | ObjectType::OB_POINTCLOUD
            | ObjectType::OB_VOLUME
            | ObjectType::OB_GREASE_PENCIL
    )
}

/// `OB_TYPE_SUPPORT_VGROUP` from the original header.
pub fn ob_type_support_vgroup(object_type: ObjectType) -> bool {
    matches!(
        object_type,
        ObjectType::OB_MESH | ObjectType::OB_LATTICE | ObjectType::OB_GREASE_PENCIL
    )
}

/// `OB_TYPE_SUPPORT_EDITMODE` from the original header.
pub fn ob_type_support_editmode(object_type: ObjectType) -> bool {
    matches!(
        object_type,
        ObjectType::OB_MESH
            | ObjectType::OB_FONT
            | ObjectType::OB_CURVES_LEGACY
            | ObjectType::OB_SURF
            | ObjectType::OB_MBALL
            | ObjectType::OB_LATTICE
            | ObjectType::OB_ARMATURE
            | ObjectType::OB_CURVES
            | ObjectType::OB_POINTCLOUD
            | ObjectType::OB_GREASE_PENCIL
    )
}

/// `OB_TYPE_SUPPORT_PARVERT` from the original header.
pub fn ob_type_support_parvert(object_type: ObjectType) -> bool {
    matches!(
        object_type,
        ObjectType::OB_MESH | ObjectType::OB_SURF | ObjectType::OB_CURVES_LEGACY | ObjectType::OB_LATTICE
    )
}

/// `OB_DATA_SUPPORT_EDITMODE` from the original header.
pub fn ob_data_support_editmode(id_type: ID_Type) -> bool {
    matches!(
        id_type,
        ID_Type::ID_ME
            | ID_Type::ID_CU_LEGACY
            | ID_Type::ID_MB
            | ID_Type::ID_LT
            | ID_Type::ID_AR
            | ID_Type::ID_CV
            | ID_Type::ID_GP
    )
}

/// `OB_DATA_SUPPORT_ID` from the original header.
pub fn ob_data_support_id(id_type: ID_Type) -> bool {
    OB_DATA_SUPPORT_ID_CASE.contains(&id_type)
}

/// ID types usable as object data (a switch-case list in C++).
pub const OB_DATA_SUPPORT_ID_CASE: [ID_Type; 14] = [ID_Type::ID_ME, ID_Type::ID_CU_LEGACY, ID_Type::ID_MB, ID_Type::ID_LA, ID_Type::ID_SPK, ID_Type::ID_LP, ID_Type::ID_CA, ID_Type::ID_LT, ID_Type::ID_GD_LEGACY, ID_Type::ID_AR, ID_Type::ID_CV, ID_Type::ID_PT, ID_Type::ID_VO, ID_Type::ID_GP];


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(ebDeformGroup_Flag::DG_LOCK_WEIGHT.0, 1);
        assert_eq!(core::mem::size_of::<ebDeformGroup_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_Flag::OB_SELECT.0, 1);
        assert_eq!(eObject_Flag::OB_FLAG_ACTIVE_CLIPBOARD.0, 4096);
        assert_eq!(core::mem::size_of::<eObject_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(ObjectType::OB_EMPTY.0, 0);
        assert_eq!(ObjectType::OB_TYPE_MAX.0, 31);
        assert_eq!(core::mem::size_of::<ObjectType>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_Partype::PAROBJECT.0, 0);
        assert_eq!(eObject_Partype::PARTYPE.0, 15);
        assert_eq!(core::mem::size_of::<eObject_Partype>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_TransFlag::OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK.0, 1);
        assert_eq!(eObject_TransFlag::OB_DUPLI.0, 2832);
        assert_eq!(core::mem::size_of::<eObject_TransFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_Axis::OB_POSX.0, 0);
        assert_eq!(eObject_Axis::OB_NEGZ.0, 5);
        assert_eq!(core::mem::size_of::<eObject_Axis>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_DrawExtraFlag::OB_DRAWBOUNDOX.0, 1);
        assert_eq!(eObject_DrawExtraFlag::OB_USE_GPENCIL_LIGHTS.0, 1024);
        assert_eq!(core::mem::size_of::<eObject_DrawExtraFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_EmptyDrawType::OB_ARROWS.0, 1);
        assert_eq!(eObject_EmptyDrawType::OB_EMPTY_IMAGE.0, 8);
        assert_eq!(core::mem::size_of::<eObject_EmptyDrawType>(), core::mem::size_of::<i8>());
        assert_eq!(eGpencil_AddType::GP_EMPTY.0, 0);
        assert_eq!(eGpencil_AddType::GREASE_PENCIL_LINEART_COLLECTION.0, 5);
        assert_eq!(core::mem::size_of::<eGpencil_AddType>(), core::mem::size_of::<i32>());
        assert_eq!(eObject_BoundType::OB_BOUND_BOX.0, 0);
        assert_eq!(eObject_BoundType::OB_BOUND_CAPSULE.0, 7);
        assert_eq!(core::mem::size_of::<eObject_BoundType>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_VisibilityFlag::OB_HIDE_VIEWPORT.0, 1);
        assert_eq!(eObject_VisibilityFlag::OB_HIDE_RAYCAST.0, 32768);
        assert_eq!(core::mem::size_of::<eObject_VisibilityFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eObject_ShapeFlag::OB_SHAPE_LOCK.0, 1);
        assert_eq!(eObject_ShapeFlag::OB_SHAPE_EDIT_MODE.0, 4);
        assert_eq!(core::mem::size_of::<eObject_ShapeFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_NlaFlag::OB_ADS_UNUSED_1.0, 1);
        assert_eq!(eObject_NlaFlag::OB_ADS_COLLAPSED.0, 1024);
        assert_eq!(core::mem::size_of::<eObject_NlaFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_ProtectFlag::OB_LOCK_LOCX.0, 1);
        assert_eq!(eObject_ProtectFlag::OB_LOCK_ROT4D.0, 1024);
        assert_eq!(core::mem::size_of::<eObject_ProtectFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eObject_DuplicatorVisibilityFlag::OB_DUPLI_FLAG_VIEWPORT.0, 1);
        assert_eq!(eObject_DuplicatorVisibilityFlag::OB_DUPLI_FLAG_RENDER.0, 2);
        assert_eq!(core::mem::size_of::<eObject_DuplicatorVisibilityFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_EmptyImageDepth::OB_EMPTY_IMAGE_DEPTH_DEFAULT.0, 0);
        assert_eq!(eObject_EmptyImageDepth::OB_EMPTY_IMAGE_DEPTH_BACK.0, 2);
        assert_eq!(core::mem::size_of::<eObject_EmptyImageDepth>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_EmptyImageVisibilityFlag::OB_EMPTY_IMAGE_HIDE_PERSPECTIVE.0, 1);
        assert_eq!(eObject_EmptyImageVisibilityFlag::OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED.0, 16);
        assert_eq!(core::mem::size_of::<eObject_EmptyImageVisibilityFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eObject_EmptyImageFlag::OB_EMPTY_IMAGE_USE_ALPHA_BLEND.0, 1);
        assert_eq!(core::mem::size_of::<eObject_EmptyImageFlag>(), core::mem::size_of::<i8>());
        assert_eq!(ObjectModifierFlag::OB_MODIFIER_FLAG_ADD_REST_POSITION.0, 1);
        assert_eq!(core::mem::size_of::<ObjectModifierFlag>(), core::mem::size_of::<u8>());
        assert_eq!(eObjectLineArt_Usage::OBJECT_LRT_INHERIT.0, 0);
        assert_eq!(eObjectLineArt_Usage::OBJECT_LRT_FORCE_INTERSECTION.0, 32);
        assert_eq!(core::mem::size_of::<eObjectLineArt_Usage>(), core::mem::size_of::<i16>());
        assert_eq!(eObjectLineArt_Flags::OBJECT_LRT_OWN_CREASE.0, 1);
        assert_eq!(eObjectLineArt_Flags::OBJECT_LRT_OWN_INTERSECTION_PRIORITY.0, 2);
        assert_eq!(core::mem::size_of::<eObjectLineArt_Flags>(), core::mem::size_of::<i16>());
        let _ = bDeformGroup::default();
        let _ = bFaceMap::default();
        let _ = BoundBox::default();
        let _ = ObjectLineArt::default();
        assert_eq!(ObjectLineArt::default().usage, eObjectLineArt_Usage::OBJECT_LRT_INHERIT);
        let _ = LightLinkingRuntime::default();
        let _ = LightLinking::default();
        let _ = Object::default();
        assert_eq!(Object::default().r#type, ObjectType::OB_EMPTY);
        assert_eq!(Object::default().partype, eObject_Partype::PAROBJECT);
        let _ = ObHook::default();
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());

        assert!(ob_type_support_material(ObjectType::OB_MESH));
        assert!(!ob_type_support_material(ObjectType::OB_CAMERA));
        assert!(ob_type_is_geometry(ObjectType::OB_GREASE_PENCIL));
        assert!(!ob_type_is_geometry(ObjectType::OB_EMPTY));
        assert!(ob_data_support_id(ID_Type::ID_ME));
        assert!(!ob_data_support_id(ID_Type::ID_SCE));
        let ob = Object::default();
        assert_eq!(ob.scale, [1.0, 1.0, 1.0]);
        assert_eq!(ob.quat, [1.0, 0.0, 0.0, 0.0]);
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
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
