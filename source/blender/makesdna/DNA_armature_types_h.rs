//! Rust port of `source/blender/makesdna/DNA_armature_types.h` (Blender makesdna DNA definitions).
//!
//! Data definitions only: struct field order, names, types, padding fields,
//! default values and enum/flag values follow the original so layouts stay
//! .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
//! handles (raw pointers for `void *` / `char *`); flag enums with bitwise
//! operators become transparent wrapper structs so combinations are valid
//! values. Neighbour types used by value are duplicated locally; pointer-only
//! neighbours are opaque handles. C++ defaulted copy/constructors from
//! DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_armature_types.h";
pub const ORIGINAL_LINES: usize = 605;
pub const STATUS: &str = "written-partial: BoneCollection methods not ported: is_expanded, is_solo, is_visible, is_visible_ancestors, is_visible_with_ancestors; BoneColor methods not ported: wrap; bArmature methods not ported: bone_get_indexed, collection_children, collections_roots, collections_span";


pub const MAXBONENAME: i32 = 64;

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct EditBone { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct GHash { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bArmature_Runtime { pub _opaque: [u8; 0] }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eArmature_Flag(pub i32);
impl eArmature_Flag {
    pub const ARM_RESTPOS: Self = Self(1);
    pub const ARM_FLAG_UNUSED_1: Self = Self(2);
    pub const ARM_DRAWAXES: Self = Self(4);
    pub const ARM_DRAWNAMES: Self = Self(8);
    pub const ARM_DRAW_RELATION_FROM_HEAD: Self = Self(32);
    pub const ARM_BCOLL_SOLO_ACTIVE: Self = Self(64);
    pub const ARM_FLAG_UNUSED_7: Self = Self(128);
    pub const ARM_MIRROR_EDIT: Self = Self(256);
    pub const ARM_FLAG_UNUSED_9: Self = Self(512);
    pub const ARM_NO_CUSTOM: Self = Self(1024);
    pub const ARM_COL_CUSTOM: Self = Self(2048);
    pub const ARM_FLAG_UNUSED_12: Self = Self(4096);
    pub const ARM_DS_EXPAND: Self = Self(8192);
    pub const ARM_HAS_VIZ_DEPS: Self = Self(16384);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eArmature_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArmature_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArmature_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eArmature_Flag { fn bitorassign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eArmature_Flag { fn bitandassign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eArmature_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eArmature_Drawtype {
    ARM_DRAW_TYPE_ARMATURE_DEFINED = -1,
    ARM_DRAW_TYPE_OCTA = 0,
    ARM_DRAW_TYPE_STICK = 1,
    ARM_DRAW_TYPE_B_BONE = 2,
    ARM_DRAW_TYPE_ENVELOPE = 3,
    ARM_DRAW_TYPE_WIRE = 4,
}
impl Default for eArmature_Drawtype { fn default() -> Self { Self::ARM_DRAW_TYPE_OCTA } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eArmature_DeformFlag(pub i16);
impl eArmature_DeformFlag {
    pub const ARM_DEF_VGROUP: Self = Self(1);
    pub const ARM_DEF_ENVELOPE: Self = Self(2);
    pub const ARM_DEF_QUATERNION: Self = Self(4);
    pub const ARM_DEF_B_BONE_REST: Self = Self(8);
    pub const ARM_DEF_INVERT_VGROUP: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eArmature_DeformFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArmature_DeformFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArmature_DeformFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eArmature_DeformFlag { fn bitorassign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eArmature_DeformFlag { fn bitandassign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eArmature_DeformFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eArmature_PathFlag {
    ARM_PATH_FNUMS = 1,
    ARM_PATH_KFRAS = 2,
    ARM_PATH_HEADS = 4,
    ARM_PATH_ACFRA = 8,
    ARM_PATH_KFNOS = 16,
}
impl Default for eArmature_PathFlag { fn default() -> Self { Self::ARM_PATH_FNUMS } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBone_Flag(pub i32);
impl eBone_Flag {
    pub const BONE_SELECTED: Self = Self(1);
    pub const BONE_ROOTSEL: Self = Self(2);
    pub const BONE_TIPSEL: Self = Self(4);
    pub const BONE_TRANSFORM: Self = Self(8);
    pub const BONE_CONNECTED: Self = Self(16);
    pub const BONE_HIDDEN_P: Self = Self(64);
    pub const BONE_DONE: Self = Self(128);
    pub const BONE_DRAW_ACTIVE: Self = Self(256);
    pub const BONE_HINGE: Self = Self(512);
    pub const BONE_HIDDEN_A: Self = Self(1024);
    pub const BONE_MULT_VG_ENV: Self = Self(2048);
    pub const BONE_NO_DEFORM: Self = Self(4096);
    pub const BONE_UNKEYED: Self = Self(8192);
    pub const BONE_HINGE_CHILD_TRANSFORM: Self = Self(16384);
    pub const BONE_NO_SCALE: Self = Self(32768);
    pub const BONE_DRAWWIRE: Self = Self(131072);
    pub const BONE_NO_CYCLICOFFSET: Self = Self(262144);
    pub const BONE_EDITMODE_LOCKED: Self = Self(524288);
    pub const BONE_TRANSFORM_CHILD: Self = Self(1048576);
    pub const BONE_UNSELECTABLE: Self = Self(2097152);
    pub const BONE_NO_LOCAL_LOCATION: Self = Self(4194304);
    pub const BONE_RELATIVE_PARENTING: Self = Self(8388608);
    pub const BONE_ADD_PARENT_END_ROLL: Self = Self(16777216);
    pub const BONE_TRANSFORM_MIRROR: Self = Self(33554432);
    pub const BONE_DRAW_LOCKED_WEIGHT: Self = Self(67108864);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBone_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBone_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBone_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBone_Flag { fn bitorassign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBone_Flag { fn bitandassign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBone_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBone_InheritScaleMode {
    BONE_INHERIT_SCALE_FULL = 0,
    BONE_INHERIT_SCALE_FIX_SHEAR = 1,
    BONE_INHERIT_SCALE_AVERAGE = 2,
    BONE_INHERIT_SCALE_NONE = 3,
    BONE_INHERIT_SCALE_NONE_LEGACY = 4,
    BONE_INHERIT_SCALE_ALIGNED = 5,
}
impl Default for eBone_InheritScaleMode { fn default() -> Self { Self::BONE_INHERIT_SCALE_FULL } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBone_BBoneHandleType {
    BBONE_HANDLE_AUTO = 0,
    BBONE_HANDLE_ABSOLUTE = 1,
    BBONE_HANDLE_RELATIVE = 2,
    BBONE_HANDLE_TANGENT = 3,
}
impl Default for eBone_BBoneHandleType { fn default() -> Self { Self::BBONE_HANDLE_AUTO } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBone_BBoneMappingMode {
    BBONE_MAPPING_STRAIGHT = 0,
    BBONE_MAPPING_CURVED = 1,
}
impl Default for eBone_BBoneMappingMode { fn default() -> Self { Self::BBONE_MAPPING_STRAIGHT } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBone_BBoneFlag(pub i32);
impl eBone_BBoneFlag {
    pub const BBONE_ADD_PARENT_END_ROLL: Self = Self(1);
    pub const BBONE_SCALE_EASING: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBone_BBoneFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBone_BBoneFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBone_BBoneFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBone_BBoneFlag { fn bitorassign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBone_BBoneFlag { fn bitandassign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBone_BBoneFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eBone_BBoneHandleFlag {
    BBONE_HANDLE_SCALE_X = 1,
    BBONE_HANDLE_SCALE_Y = 2,
    BBONE_HANDLE_SCALE_Z = 4,
    BBONE_HANDLE_SCALE_EASE = 8,
    BBONE_HANDLE_SCALE_ANY = 9,
}
impl Default for eBone_BBoneHandleFlag { fn default() -> Self { Self::BBONE_HANDLE_SCALE_X } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBoneCollection_Flag(pub u8);
impl eBoneCollection_Flag {
    pub const BONE_COLLECTION_VISIBLE: Self = Self(1);
    pub const BONE_COLLECTION_SELECTABLE: Self = Self(2);
    pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: Self = Self(4);
    pub const BONE_COLLECTION_ANCESTORS_VISIBLE: Self = Self(8);
    pub const BONE_COLLECTION_SOLO: Self = Self(16);
    pub const BONE_COLLECTION_EXPANDED: Self = Self(32);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBoneCollection_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBoneCollection_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBoneCollection_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBoneCollection_Flag { fn bitorassign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBoneCollection_Flag { fn bitandassign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBoneCollection_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoneColor {
    pub palette_index: i8,
    pub _pad0: [u8; 7],
    pub custom: ThemeWireColor,
}
impl Default for BoneColor {
    fn default() -> Self {
        Self {
            palette_index: 0,
            _pad0: core::array::from_fn(|_| 0),
            custom: Default::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Bone_Runtime {
    pub collections: ListBaseT<BoneCollectionReference>,
}
impl Default for Bone_Runtime {
    fn default() -> Self {
        Self {
            collections: ListBaseT::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Bone {
    pub prop: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad0: *mut core::ffi::c_void,
    pub parent: Option<Box<Bone>>,
    pub childbase: ListBaseT<Bone>,
    pub name: [u8; 64],
    pub roll: f32,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub bone_mat: [[f32; 3]; 3],
    pub flag: eBone_Flag,
    pub drawtype: i8,
    pub _pad1: [u8; 3],
    pub color: BoneColor,
    pub inherit_scale_mode: eBone_InheritScaleMode,
    pub _pad: [u8; 3],
    pub arm_head: [f32; 3],
    pub arm_tail: [f32; 3],
    pub arm_mat: [[f32; 4]; 4],
    pub arm_roll: f32,
    pub dist: f32,
    pub weight: f32,
    pub xwidth: f32,
    pub length: f32,
    pub zwidth: f32,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub ease1: f32,
    pub ease2: f32,
    pub scale_in_x: f32,
    pub scale_in_z: f32,
    pub scale_out_x: f32,
    pub scale_out_z: f32,
    pub scale_in: [f32; 3],
    pub scale_out: [f32; 3],
    pub size: [f32; 3],
    pub layer: i32,
    pub segments: i16,
    pub bbone_mapping_mode: eBone_BBoneMappingMode,
    pub _pad2: [u8; 7],
    pub bbone_prev_type: eBone_BBoneHandleType,
    pub bbone_next_type: eBone_BBoneHandleType,
    pub bbone_flag: eBone_BBoneFlag,
    pub bbone_prev_flag: eBone_BBoneHandleFlag,
    pub bbone_next_flag: eBone_BBoneHandleFlag,
    pub bbone_prev: Option<Box<Bone>>,
    pub bbone_next: Option<Box<Bone>>,
    pub runtime: Bone_Runtime,
}
impl Default for Bone {
    fn default() -> Self {
        Self {
            prop: None,
            system_properties: None,
            _pad0: core::ptr::null_mut(),
            parent: None,
            childbase: ListBaseT::default(),
            name: Default::default(),
            roll: 0.0,
            head: core::array::from_fn(|_| 0.0),
            tail: core::array::from_fn(|_| 0.0),
            bone_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            flag: eBone_Flag(0),
            drawtype: eArmature_Drawtype::ARM_DRAW_TYPE_ARMATURE_DEFINED,
            _pad1: core::array::from_fn(|_| 0),
            color: Default::default(),
            inherit_scale_mode: eBone_InheritScaleMode::BONE_INHERIT_SCALE_FULL,
            _pad: core::array::from_fn(|_| 0),
            arm_head: core::array::from_fn(|_| 0.0),
            arm_tail: core::array::from_fn(|_| 0.0),
            arm_mat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            arm_roll: 0.0,
            dist: 0.0,
            weight: 0.0,
            xwidth: 0.0,
            length: 0.0,
            zwidth: 0.0,
            rad_head: 0.0,
            rad_tail: 0.0,
            roll1: 0.0,
            roll2: 0.0,
            curve_in_x: 0.0,
            curve_in_z: 0.0,
            curve_out_x: 0.0,
            curve_out_z: 0.0,
            ease1: 0.0,
            ease2: 0.0,
            scale_in_x: 0.0,
            scale_in_z: 0.0,
            scale_out_x: 0.0,
            scale_out_z: 0.0,
            scale_in: [1.0, 1.0, 1.0],
            scale_out: [1.0, 1.0, 1.0],
            size: core::array::from_fn(|_| 0.0),
            layer: 0,
            segments: 0,
            bbone_mapping_mode: eBone_BBoneMappingMode::BBONE_MAPPING_STRAIGHT,
            _pad2: core::array::from_fn(|_| 0),
            bbone_prev_type: eBone_BBoneHandleType::BBONE_HANDLE_AUTO,
            bbone_next_type: eBone_BBoneHandleType::BBONE_HANDLE_AUTO,
            bbone_flag: eBone_BBoneFlag(0),
            bbone_prev_flag: eBone_BBoneHandleFlag::BBONE_HANDLE_SCALE_X,
            bbone_next_flag: eBone_BBoneHandleFlag::BBONE_HANDLE_SCALE_X,
            bbone_prev: None,
            bbone_next: None,
            runtime: Default::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bArmature {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub bonebase: ListBaseT<Bone>,
    pub bonehash: Option<Box<GHash>>,
    pub _pad1: *mut core::ffi::c_void,
    pub edbo: Option<Box<ListBaseT<EditBone>>>,
    pub act_bone: Option<Box<Bone>>,
    pub act_edbone: Option<Box<EditBone>>,
    pub needs_flush_to_id: i8,
    pub _pad0: [u8; 3],
    pub flag: eArmature_Flag,
    pub drawtype: eArmature_Drawtype,
    pub deformflag: eArmature_DeformFlag,
    pub pathflag: i16,
    pub collections_legacy: ListBaseT<BoneCollection>,
    pub collection_array: Option<Box<Option<Box<BoneCollection>>>>,
    pub collection_array_num: i32,
    pub collection_root_count: i32,
    pub active_collection_name: [u8; 64],
    pub layer_used: u32,
    pub layer: u32,
    pub layer_protected: u32,
    pub axes_position: f32,
    pub runtime: Option<Box<bArmature_Runtime>>,
}
impl Default for bArmature {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            bonebase: ListBaseT::default(),
            bonehash: None,
            _pad1: core::ptr::null_mut(),
            edbo: None,
            act_bone: None,
            act_edbone: None,
            needs_flush_to_id: 0,
            _pad0: core::array::from_fn(|_| 0),
            flag: eArmature_Flag::ARM_COL_CUSTOM,
            drawtype: eArmature_Drawtype::ARM_DRAW_TYPE_OCTA,
            deformflag: eArmature_DeformFlag::ARM_DEF_VGROUP | eArmature_DeformFlag::ARM_DEF_ENVELOPE,
            pathflag: 0,
            collections_legacy: ListBaseT::default(),
            collection_array: None,
            collection_array_num: 0,
            collection_root_count: 0,
            active_collection_name: Default::default(),
            layer_used: 0,
            layer: 1,
            layer_protected: 0,
            axes_position: 0.0,
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoneCollection {
    pub next: Option<Box<BoneCollection>>,
    pub prev: Option<Box<BoneCollection>>,
    pub name: [u8; 64],
    pub bones: ListBaseT<BoneCollectionMember>,
    pub flags: eBoneCollection_Flag,
    pub _pad0: [u8; 7],
    pub child_index: i32,
    pub child_count: i32,
    pub prop: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
}
impl Default for BoneCollection {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            name: Default::default(),
            bones: ListBaseT::default(),
            flags: eBoneCollection_Flag(0),
            _pad0: core::array::from_fn(|_| 0),
            child_index: 0,
            child_count: 0,
            prop: None,
            system_properties: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoneCollectionMember {
    pub next: Option<Box<BoneCollectionMember>>,
    pub prev: Option<Box<BoneCollectionMember>>,
    pub bone: Option<Box<Bone>>,
}
impl Default for BoneCollectionMember {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            bone: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoneCollectionReference {
    pub next: Option<Box<BoneCollectionReference>>,
    pub prev: Option<Box<BoneCollectionReference>>,
    pub bcoll: Option<Box<BoneCollection>>,
}
impl Default for BoneCollectionReference {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            bcoll: None,
        }
    }
}

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_theme_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ThemeWireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
    pub flag: i16,
    pub _pad0: [u8; 2],
}
impl Default for ThemeWireColor {
    fn default() -> Self {
        Self {
            solid: core::array::from_fn(|_| 0),
            select: core::array::from_fn(|_| 0),
            active: core::array::from_fn(|_| 0),
            flag: 0,
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
            name: Default::default(),
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_earmature_flag_values() {
        assert_eq!(eArmature_Flag::ARM_RESTPOS.bits(), 1);
        assert_eq!(eArmature_Flag::ARM_FLAG_UNUSED_1.bits(), 2);
        assert_eq!(eArmature_Flag::ARM_DRAWAXES.bits(), 4);
    }
    #[test] fn enum_earmature_drawtype_values() {
        assert_eq!(eArmature_Drawtype::ARM_DRAW_TYPE_ARMATURE_DEFINED as i64, -1);
        assert_eq!(eArmature_Drawtype::ARM_DRAW_TYPE_OCTA as i64, 0);
        assert_eq!(eArmature_Drawtype::ARM_DRAW_TYPE_STICK as i64, 1);
    }
    #[test] fn enum_earmature_deformflag_values() {
        assert_eq!(eArmature_DeformFlag::ARM_DEF_VGROUP.bits(), 1);
        assert_eq!(eArmature_DeformFlag::ARM_DEF_ENVELOPE.bits(), 2);
        assert_eq!(eArmature_DeformFlag::ARM_DEF_QUATERNION.bits(), 4);
    }
    #[test] fn enum_earmature_pathflag_values() {
        assert_eq!(eArmature_PathFlag::ARM_PATH_FNUMS as i64, 1);
        assert_eq!(eArmature_PathFlag::ARM_PATH_KFRAS as i64, 2);
        assert_eq!(eArmature_PathFlag::ARM_PATH_HEADS as i64, 4);
    }
    #[test] fn enum_ebone_flag_values() {
        assert_eq!(eBone_Flag::BONE_SELECTED.bits(), 1);
        assert_eq!(eBone_Flag::BONE_ROOTSEL.bits(), 2);
        assert_eq!(eBone_Flag::BONE_TIPSEL.bits(), 4);
    }
    #[test] fn enum_ebone_inheritscalemode_values() {
        assert_eq!(eBone_InheritScaleMode::BONE_INHERIT_SCALE_FULL as i64, 0);
        assert_eq!(eBone_InheritScaleMode::BONE_INHERIT_SCALE_FIX_SHEAR as i64, 1);
        assert_eq!(eBone_InheritScaleMode::BONE_INHERIT_SCALE_AVERAGE as i64, 2);
    }
    #[test] fn enum_ebone_bbonehandletype_values() {
        assert_eq!(eBone_BBoneHandleType::BBONE_HANDLE_AUTO as i64, 0);
        assert_eq!(eBone_BBoneHandleType::BBONE_HANDLE_ABSOLUTE as i64, 1);
        assert_eq!(eBone_BBoneHandleType::BBONE_HANDLE_RELATIVE as i64, 2);
    }
    #[test] fn enum_ebone_bbonemappingmode_values() {
        assert_eq!(eBone_BBoneMappingMode::BBONE_MAPPING_STRAIGHT as i64, 0);
        assert_eq!(eBone_BBoneMappingMode::BBONE_MAPPING_CURVED as i64, 1);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<BoneColor>(), 24, "BoneColor");
        assert_eq!(core::mem::size_of::<Bone_Runtime>(), 16, "Bone_Runtime");
        assert_eq!(core::mem::size_of::<Bone>(), 472, "Bone");
        assert_eq!(core::mem::size_of::<bArmature>(), 608, "bArmature");
        assert_eq!(core::mem::size_of::<BoneCollection>(), 128, "BoneCollection");
        assert_eq!(core::mem::size_of::<BoneCollectionMember>(), 24, "BoneCollectionMember");
        assert_eq!(core::mem::size_of::<BoneCollectionReference>(), 24, "BoneCollectionReference");
    }
    #[test] fn struct_defaults() {
        assert_eq!(BoneColor::default().palette_index, 0);
        assert_eq!(Bone::default().layer, 0);
        assert_eq!(bArmature::default().needs_flush_to_id, 0);
        assert_eq!(BoneCollection::default().child_index, 0);
    }
}
