// Rust port of `source/blender/makesdna/DNA_constraint_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_constraint_types.h";
pub const ORIGINAL_LINES: usize = 1204;
pub const STATUS: &str = "written";


pub const CON_SHRINKWRAP_PROJECT_CULL_MASK: u64 = (eShrinkwrap_Flags::CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE.0 | eShrinkwrap_Flags::CON_SHRINKWRAP_PROJECT_CULL_BACKFACE.0) as u64;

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
pub struct CacheFile { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CacheReader { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct MovieClip { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bAction { pub _opaque: [u8; 0] }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eConstraintTargetFlag(pub i16);
impl eConstraintTargetFlag {
    pub const CONSTRAINT_TAR_TEMP: Self = Self(1);
    pub const CONSTRAINT_TAR_CUSTOM_SPACE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eConstraintTargetFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eConstraintTargetFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eConstraintTargetFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eConstraintTargetFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eConstraintTargetFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eConstraintTargetFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eConstraintObType {
    CONSTRAINT_OBTYPE_OBJECT = 1,
    CONSTRAINT_OBTYPE_BONE = 2,
    CONSTRAINT_OBTYPE_VERT = 3,
}
impl Default for eConstraintObType { fn default() -> Self { Self::CONSTRAINT_OBTYPE_OBJECT } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eConstraint_IK_Type {
    CONSTRAINT_IK_COPYPOSE = 0,
    CONSTRAINT_IK_DISTANCE = 1,
}
impl Default for eConstraint_IK_Type { fn default() -> Self { Self::CONSTRAINT_IK_COPYPOSE } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGeometryAttributeConstraint_Flags(pub u8);
impl eGeometryAttributeConstraint_Flags {
    pub const APPLY_TARGET_TRANSFORM: Self = Self(1);
    pub const MIX_LOC: Self = Self(2);
    pub const MIX_ROT: Self = Self(4);
    pub const MIX_SCALE: Self = Self(8);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGeometryAttributeConstraint_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGeometryAttributeConstraint_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGeometryAttributeConstraint_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGeometryAttributeConstraint_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGeometryAttributeConstraint_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGeometryAttributeConstraint_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Attribute_Domain {
    CON_ATTRIBUTE_DOMAIN_POINT = 0,
    CON_ATTRIBUTE_DOMAIN_EDGE = 1,
    CON_ATTRIBUTE_DOMAIN_FACE = 2,
    CON_ATTRIBUTE_DOMAIN_FACE_CORNER = 3,
    CON_ATTRIBUTE_DOMAIN_CURVE = 4,
    CON_ATTRIBUTE_DOMAIN_INSTANCE = 5,
}
impl Default for Attribute_Domain { fn default() -> Self { Self::CON_ATTRIBUTE_DOMAIN_POINT } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Attribute_Data_Type {
    CON_ATTRIBUTE_VECTOR = 0,
    CON_ATTRIBUTE_QUATERNION = 1,
    CON_ATTRIBUTE_4X4MATRIX = 2,
}
impl Default for Attribute_Data_Type { fn default() -> Self { Self::CON_ATTRIBUTE_VECTOR } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Attribute_MixMode {
    CON_ATTRIBUTE_MIX_REPLACE = 0,
    CON_ATTRIBUTE_MIX_BEFORE_SPLIT = 1,
    CON_ATTRIBUTE_MIX_AFTER_SPLIT = 2,
    CON_ATTRIBUTE_MIX_BEFORE_FULL = 3,
    CON_ATTRIBUTE_MIX_AFTER_FULL = 4,
}
impl Default for Attribute_MixMode { fn default() -> Self { Self::CON_ATTRIBUTE_MIX_REPLACE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eBConstraint_Types {
    CONSTRAINT_TYPE_NULL = 0,
    CONSTRAINT_TYPE_CHILDOF = 1,
    CONSTRAINT_TYPE_TRACKTO = 2,
    CONSTRAINT_TYPE_KINEMATIC = 3,
    CONSTRAINT_TYPE_FOLLOWPATH = 4,
    CONSTRAINT_TYPE_ROTLIMIT = 5,
    CONSTRAINT_TYPE_LOCLIMIT = 6,
    CONSTRAINT_TYPE_SIZELIMIT = 7,
    CONSTRAINT_TYPE_ROTLIKE = 8,
    CONSTRAINT_TYPE_LOCLIKE = 9,
    CONSTRAINT_TYPE_SIZELIKE = 10,
    CONSTRAINT_TYPE_ACTION = 12,
    CONSTRAINT_TYPE_LOCKTRACK = 13,
    CONSTRAINT_TYPE_DISTLIMIT = 14,
    CONSTRAINT_TYPE_STRETCHTO = 15,
    CONSTRAINT_TYPE_MINMAX = 16,
    CONSTRAINT_TYPE_CLAMPTO = 18,
    CONSTRAINT_TYPE_TRANSFORM = 19,
    CONSTRAINT_TYPE_SHRINKWRAP = 20,
    CONSTRAINT_TYPE_DAMPTRACK = 21,
    CONSTRAINT_TYPE_SPLINEIK = 22,
    CONSTRAINT_TYPE_TRANSLIKE = 23,
    CONSTRAINT_TYPE_SAMEVOL = 24,
    CONSTRAINT_TYPE_PIVOT = 25,
    CONSTRAINT_TYPE_FOLLOWTRACK = 26,
    CONSTRAINT_TYPE_CAMERASOLVER = 27,
    CONSTRAINT_TYPE_OBJECTSOLVER = 28,
    CONSTRAINT_TYPE_TRANSFORM_CACHE = 29,
    CONSTRAINT_TYPE_ARMATURE = 30,
    CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE = 31,
    NUM_CONSTRAINT_TYPES = 32,
}
impl Default for eBConstraint_Types { fn default() -> Self { Self::CONSTRAINT_TYPE_NULL } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBConstraint_Flags(pub i16);
impl eBConstraint_Flags {
    pub const CONSTRAINT_EXPAND_DEPRECATED: Self = Self(1);
    pub const CONSTRAINT_DISABLE: Self = Self(4);
    pub const CONSTRAINT_ACTIVE: Self = Self(16);
    pub const CONSTRAINT_SPACEONCE: Self = Self(64);
    pub const CONSTRAINT_OWN_IPO: Self = Self(128);
    pub const CONSTRAINT_OFF: Self = Self(512);
    pub const CONSTRAINT_BBONE_SHAPE: Self = Self(1024);
    pub const CONSTRAINT_OVERRIDE_LIBRARY_LOCAL: Self = Self(2048);
    pub const CONSTRAINT_BBONE_SHAPE_FULL: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBConstraint_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBConstraint_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBConstraint_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBConstraint_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBConstraint_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBConstraint_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBConstraint_SpaceTypes {
    CONSTRAINT_SPACE_WORLD = 0,
    CONSTRAINT_SPACE_CUSTOM = 5,
    CONSTRAINT_SPACE_LOCAL = 1,
    CONSTRAINT_SPACE_POSE = 2,
    CONSTRAINT_SPACE_PARLOCAL = 3,
    CONSTRAINT_SPACE_OWNLOCAL = 6,
    CONSTRAINT_SPACE_INVALID = 4,
}
impl Default for eBConstraint_SpaceTypes { fn default() -> Self { Self::CONSTRAINT_SPACE_WORLD } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eConstraint_EulerOrder {
    CONSTRAINT_EULER_AUTO = 0,
    CONSTRAINT_EULER_XYZ = 1,
    CONSTRAINT_EULER_XZY = 2,
    CONSTRAINT_EULER_YXZ = 3,
    CONSTRAINT_EULER_YZX = 4,
    CONSTRAINT_EULER_ZXY = 5,
    CONSTRAINT_EULER_ZYX = 6,
}
impl Default for eConstraint_EulerOrder { fn default() -> Self { Self::CONSTRAINT_EULER_AUTO } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCopyRotation_Flags(pub i32);
impl eCopyRotation_Flags {
    pub const ROTLIKE_X: Self = Self(1);
    pub const ROTLIKE_Y: Self = Self(2);
    pub const ROTLIKE_Z: Self = Self(4);
    pub const ROTLIKE_X_INVERT: Self = Self(16);
    pub const ROTLIKE_Y_INVERT: Self = Self(32);
    pub const ROTLIKE_Z_INVERT: Self = Self(64);
    pub const ROTLIKE_OFFSET: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCopyRotation_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCopyRotation_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCopyRotation_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCopyRotation_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCopyRotation_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCopyRotation_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCopyRotation_MixMode {
    ROTLIKE_MIX_REPLACE = 0,
    ROTLIKE_MIX_OFFSET = 1,
    ROTLIKE_MIX_ADD = 2,
    ROTLIKE_MIX_BEFORE = 3,
    ROTLIKE_MIX_AFTER = 4,
}
impl Default for eCopyRotation_MixMode { fn default() -> Self { Self::ROTLIKE_MIX_REPLACE } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCopyLocation_Flags(pub i32);
impl eCopyLocation_Flags {
    pub const LOCLIKE_X: Self = Self(1);
    pub const LOCLIKE_Y: Self = Self(2);
    pub const LOCLIKE_Z: Self = Self(4);
    pub const LOCLIKE_TIP: Self = Self(8);
    pub const LOCLIKE_X_INVERT: Self = Self(16);
    pub const LOCLIKE_Y_INVERT: Self = Self(32);
    pub const LOCLIKE_Z_INVERT: Self = Self(64);
    pub const LOCLIKE_OFFSET: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCopyLocation_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCopyLocation_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCopyLocation_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCopyLocation_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCopyLocation_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCopyLocation_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCopyScale_Flags(pub i32);
impl eCopyScale_Flags {
    pub const SIZELIKE_X: Self = Self(1);
    pub const SIZELIKE_Y: Self = Self(2);
    pub const SIZELIKE_Z: Self = Self(4);
    pub const SIZELIKE_OFFSET: Self = Self(8);
    pub const SIZELIKE_MULTIPLY: Self = Self(16);
    pub const SIZELIKE_UNIFORM: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCopyScale_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCopyScale_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCopyScale_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCopyScale_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCopyScale_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCopyScale_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCopyTransforms_Flags(pub i32);
impl eCopyTransforms_Flags {
    pub const TRANSLIKE_REMOVE_TARGET_SHEAR: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCopyTransforms_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCopyTransforms_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCopyTransforms_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCopyTransforms_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCopyTransforms_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCopyTransforms_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCopyTransforms_MixMode {
    TRANSLIKE_MIX_REPLACE = 0,
    TRANSLIKE_MIX_BEFORE = 1,
    TRANSLIKE_MIX_AFTER = 2,
    TRANSLIKE_MIX_BEFORE_SPLIT = 3,
    TRANSLIKE_MIX_AFTER_SPLIT = 4,
    TRANSLIKE_MIX_BEFORE_FULL = 5,
    TRANSLIKE_MIX_AFTER_FULL = 6,
}
impl Default for eCopyTransforms_MixMode { fn default() -> Self { Self::TRANSLIKE_MIX_REPLACE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eTransform_ToFrom {
    TRANS_LOCATION = 0,
    TRANS_ROTATION = 1,
    TRANS_SCALE = 2,
}
impl Default for eTransform_ToFrom { fn default() -> Self { Self::TRANS_LOCATION } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eTransform_MixModeLoc {
    TRANS_MIXLOC_ADD = 0,
    TRANS_MIXLOC_REPLACE = 1,
}
impl Default for eTransform_MixModeLoc { fn default() -> Self { Self::TRANS_MIXLOC_ADD } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eTransform_MixModeRot {
    TRANS_MIXROT_ADD = 0,
    TRANS_MIXROT_REPLACE = 1,
    TRANS_MIXROT_BEFORE = 2,
    TRANS_MIXROT_AFTER = 3,
}
impl Default for eTransform_MixModeRot { fn default() -> Self { Self::TRANS_MIXROT_ADD } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eTransform_MixModeScale {
    TRANS_MIXSCALE_REPLACE = 0,
    TRANS_MIXSCALE_MULTIPLY = 1,
}
impl Default for eTransform_MixModeScale { fn default() -> Self { Self::TRANS_MIXSCALE_REPLACE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eSameVolume_Axis {
    SAMEVOL_X = 0,
    SAMEVOL_Y = 1,
    SAMEVOL_Z = 2,
}
impl Default for eSameVolume_Axis { fn default() -> Self { Self::SAMEVOL_X } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eSameVolume_Mode {
    SAMEVOL_STRICT = 0,
    SAMEVOL_UNIFORM = 1,
    SAMEVOL_SINGLE_AXIS = 2,
}
impl Default for eSameVolume_Mode { fn default() -> Self { Self::SAMEVOL_STRICT } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eActionConstraint_Flags(pub i32);
impl eActionConstraint_Flags {
    pub const ACTCON_BONE_USE_OBJECT_ACTION: Self = Self(1);
    pub const ACTCON_USE_EVAL_TIME: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eActionConstraint_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eActionConstraint_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eActionConstraint_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eActionConstraint_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eActionConstraint_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eActionConstraint_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eActionConstraint_MixMode {
    ACTCON_MIX_REPLACE = 6,
    ACTCON_MIX_AFTER_FULL = 0,
    ACTCON_MIX_BEFORE_FULL = 3,
    ACTCON_MIX_AFTER = 1,
    ACTCON_MIX_BEFORE = 2,
    ACTCON_MIX_AFTER_SPLIT = 4,
    ACTCON_MIX_BEFORE_SPLIT = 5,
}
impl Default for eActionConstraint_MixMode { fn default() -> Self { Self::ACTCON_MIX_AFTER_FULL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eLockAxis_Modes {
    LOCK_X = 0,
    LOCK_Y = 1,
    LOCK_Z = 2,
}
impl Default for eLockAxis_Modes { fn default() -> Self { Self::LOCK_X } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eUpAxis_Modes {
    UP_X = 0,
    UP_Y = 1,
    UP_Z = 2,
}
impl Default for eUpAxis_Modes { fn default() -> Self { Self::UP_X } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eTrackToAxis_Modes {
    TRACK_X = 0,
    TRACK_Y = 1,
    TRACK_Z = 2,
    TRACK_nX = 3,
    TRACK_nY = 4,
    TRACK_nZ = 5,
}
impl Default for eTrackToAxis_Modes { fn default() -> Self { Self::TRACK_X } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eShrinkwrap_Flags(pub i8);
impl eShrinkwrap_Flags {
    pub const CON_SHRINKWRAP_PROJECT_OPPOSITE: Self = Self(1);
    pub const CON_SHRINKWRAP_PROJECT_INVERT_CULL: Self = Self(2);
    pub const CON_SHRINKWRAP_TRACK_NORMAL: Self = Self(4);
    pub const CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE: Self = Self(8);
    pub const CON_SHRINKWRAP_PROJECT_CULL_BACKFACE: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eShrinkwrap_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eShrinkwrap_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eShrinkwrap_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eShrinkwrap_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFollowPath_Flags(pub i32);
impl eFollowPath_Flags {
    pub const FOLLOWPATH_FOLLOW: Self = Self(1);
    pub const FOLLOWPATH_STATIC: Self = Self(2);
    pub const FOLLOWPATH_RADIUS: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFollowPath_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFollowPath_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFollowPath_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFollowPath_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFollowPath_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFollowPath_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eTrackTo_Flags(pub i32);
impl eTrackTo_Flags {
    pub const TARGET_Z_UP: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTrackTo_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTrackTo_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTrackTo_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eTrackTo_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eTrackTo_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eTrackTo_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eStretchTo_VolMode {
    VOLUME_XZ = 0,
    VOLUME_X = 1,
    VOLUME_Z = 2,
    NO_VOLUME = 3,
}
impl Default for eStretchTo_VolMode { fn default() -> Self { Self::VOLUME_XZ } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eStretchTo_PlaneMode {
    PLANE_X = 0,
    SWING_Y = 1,
    PLANE_Z = 2,
}
impl Default for eStretchTo_PlaneMode { fn default() -> Self { Self::PLANE_X } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eClampTo_Modes {
    CLAMPTO_AUTO = 0,
    CLAMPTO_X = 1,
    CLAMPTO_Y = 2,
    CLAMPTO_Z = 3,
}
impl Default for eClampTo_Modes { fn default() -> Self { Self::CLAMPTO_AUTO } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eClampTo_Flags(pub i32);
impl eClampTo_Flags {
    pub const CLAMPTO_CYCLIC: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eClampTo_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eClampTo_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eClampTo_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eClampTo_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eClampTo_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eClampTo_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eKinematic_Flags(pub i16);
impl eKinematic_Flags {
    pub const CONSTRAINT_IK_TIP: Self = Self(1);
    pub const CONSTRAINT_IK_ROT: Self = Self(2);
    pub const CONSTRAINT_IK_AUTO: Self = Self(4);
    pub const CONSTRAINT_IK_TEMP: Self = Self(8);
    pub const CONSTRAINT_IK_STRETCH: Self = Self(16);
    pub const CONSTRAINT_IK_POS: Self = Self(32);
    pub const CONSTRAINT_IK_SETANGLE: Self = Self(64);
    pub const CONSTRAINT_IK_GETANGLE: Self = Self(128);
    pub const CONSTRAINT_IK_NO_POS_X: Self = Self(256);
    pub const CONSTRAINT_IK_NO_POS_Y: Self = Self(512);
    pub const CONSTRAINT_IK_NO_POS_Z: Self = Self(1024);
    pub const CONSTRAINT_IK_NO_ROT_X: Self = Self(2048);
    pub const CONSTRAINT_IK_NO_ROT_Y: Self = Self(4096);
    pub const CONSTRAINT_IK_NO_ROT_Z: Self = Self(8192);
    pub const CONSTRAINT_IK_TARGETAXIS: Self = Self(16384);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eKinematic_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eKinematic_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eKinematic_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eKinematic_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eKinematic_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eKinematic_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eSplineIK_Flags(pub i16);
impl eSplineIK_Flags {
    pub const CONSTRAINT_SPLINEIK_BOUND: Self = Self(1);
    pub const CONSTRAINT_SPLINEIK_NO_ROOT: Self = Self(2);
    pub const CONSTRAINT_SPLINEIK_SCALE_LIMITED: Self = Self(4);
    pub const CONSTRAINT_SPLINEIK_EVENSPLITS: Self = Self(8);
    pub const CONSTRAINT_SPLINEIK_NO_CURVERAD: Self = Self(16);
    pub const CONSTRAINT_SPLINEIK_USE_BULGE_MIN: Self = Self(32);
    pub const CONSTRAINT_SPLINEIK_USE_BULGE_MAX: Self = Self(64);
    pub const CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE: Self = Self(128);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSplineIK_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSplineIK_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSplineIK_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eSplineIK_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSplineIK_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eSplineIK_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eSplineIK_XZScaleModes {
    CONSTRAINT_SPLINEIK_XZS_NONE = 0,
    CONSTRAINT_SPLINEIK_XZS_ORIGINAL = 1,
    CONSTRAINT_SPLINEIK_XZS_INVERSE = 2,
    CONSTRAINT_SPLINEIK_XZS_VOLUMETRIC = 3,
}
impl Default for eSplineIK_XZScaleModes { fn default() -> Self { Self::CONSTRAINT_SPLINEIK_XZS_NONE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eSplineIK_YScaleModes {
    CONSTRAINT_SPLINEIK_YS_NONE = 0,
    CONSTRAINT_SPLINEIK_YS_FIT_CURVE = 1,
    CONSTRAINT_SPLINEIK_YS_ORIGINAL = 2,
}
impl Default for eSplineIK_YScaleModes { fn default() -> Self { Self::CONSTRAINT_SPLINEIK_YS_NONE } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eArmature_Flags(pub i32);
impl eArmature_Flags {
    pub const CONSTRAINT_ARMATURE_QUATERNION: Self = Self(1);
    pub const CONSTRAINT_ARMATURE_ENVELOPE: Self = Self(2);
    pub const CONSTRAINT_ARMATURE_CUR_LOCATION: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eArmature_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArmature_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArmature_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eArmature_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eArmature_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eArmature_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFloor_Flags(pub i32);
impl eFloor_Flags {
    pub const MINMAX_USEROT: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFloor_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFloor_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFloor_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFloor_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFloor_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFloor_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eTransformLimits_Flags2(pub i16);
impl eTransformLimits_Flags2 {
    pub const LIMIT_TRANSFORM: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTransformLimits_Flags2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTransformLimits_Flags2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTransformLimits_Flags2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eTransformLimits_Flags2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eTransformLimits_Flags2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eTransformLimits_Flags2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eTransformLimits_Flags(pub i16);
impl eTransformLimits_Flags {
    pub const LIMIT_XMIN: Self = Self(1);
    pub const LIMIT_XMAX: Self = Self(2);
    pub const LIMIT_YMIN: Self = Self(4);
    pub const LIMIT_YMAX: Self = Self(8);
    pub const LIMIT_ZMIN: Self = Self(16);
    pub const LIMIT_ZMAX: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTransformLimits_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTransformLimits_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTransformLimits_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eTransformLimits_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eTransformLimits_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eTransformLimits_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eRotLimit_Flags(pub i16);
impl eRotLimit_Flags {
    pub const LIMIT_XROT: Self = Self(1);
    pub const LIMIT_YROT: Self = Self(2);
    pub const LIMIT_ZROT: Self = Self(4);
    pub const LIMIT_ROT_LEGACY_BEHAVIOR: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eRotLimit_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eRotLimit_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eRotLimit_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eRotLimit_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eRotLimit_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eRotLimit_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDistLimit_Flag(pub i16);
impl eDistLimit_Flag {
    pub const LIMITDIST_USESOFT: Self = Self(1);
    pub const LIMITDIST_TRANSFORM: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDistLimit_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDistLimit_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDistLimit_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDistLimit_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDistLimit_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDistLimit_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eDistLimit_Modes {
    LIMITDIST_INSIDE = 0,
    LIMITDIST_OUTSIDE = 1,
    LIMITDIST_ONSURFACE = 2,
}
impl Default for eDistLimit_Modes { fn default() -> Self { Self::LIMITDIST_INSIDE } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eChildOf_Flags(pub i32);
impl eChildOf_Flags {
    pub const CHILDOF_LOCX: Self = Self(1);
    pub const CHILDOF_LOCY: Self = Self(2);
    pub const CHILDOF_LOCZ: Self = Self(4);
    pub const CHILDOF_ROTX: Self = Self(8);
    pub const CHILDOF_ROTY: Self = Self(16);
    pub const CHILDOF_ROTZ: Self = Self(32);
    pub const CHILDOF_SIZEX: Self = Self(64);
    pub const CHILDOF_SIZEY: Self = Self(128);
    pub const CHILDOF_SIZEZ: Self = Self(256);
    pub const CHILDOF_ALL: Self = Self(511);
    pub const CHILDOF_SET_INVERSE: Self = Self(512);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eChildOf_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eChildOf_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eChildOf_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eChildOf_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eChildOf_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eChildOf_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum ePivotConstraint_Axis {
    PIVOTCON_AXIS_NONE = -1,
    PIVOTCON_AXIS_X_NEG = 0,
    PIVOTCON_AXIS_Y_NEG = 1,
    PIVOTCON_AXIS_Z_NEG = 2,
    PIVOTCON_AXIS_X = 3,
    PIVOTCON_AXIS_Y = 4,
    PIVOTCON_AXIS_Z = 5,
}
impl Default for ePivotConstraint_Axis { fn default() -> Self { Self::PIVOTCON_AXIS_X_NEG } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePivotConstraint_Flag(pub i16);
impl ePivotConstraint_Flag {
    pub const PIVOTCON_FLAG_OFFSET_ABS: Self = Self(1);
    pub const PIVOTCON_FLAG_ROTACT_NEG: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePivotConstraint_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePivotConstraint_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePivotConstraint_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePivotConstraint_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePivotConstraint_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePivotConstraint_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFollowTrack_Flags(pub i32);
impl eFollowTrack_Flags {
    pub const FOLLOWTRACK_ACTIVECLIP: Self = Self(1);
    pub const FOLLOWTRACK_USE_3D_POSITION: Self = Self(2);
    pub const FOLLOWTRACK_USE_UNDISTORTION: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFollowTrack_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFollowTrack_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFollowTrack_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFollowTrack_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFollowTrack_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFollowTrack_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFollowTrack_FrameMethod {
    FOLLOWTRACK_FRAME_STRETCH = 0,
    FOLLOWTRACK_FRAME_FIT = 1,
    FOLLOWTRACK_FRAME_CROP = 2,
}
impl Default for eFollowTrack_FrameMethod { fn default() -> Self { Self::FOLLOWTRACK_FRAME_STRETCH } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCameraSolver_Flags(pub i32);
impl eCameraSolver_Flags {
    pub const CAMERASOLVER_ACTIVECLIP: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCameraSolver_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCameraSolver_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCameraSolver_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCameraSolver_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCameraSolver_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCameraSolver_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eObjectSolver_Flags(pub i32);
impl eObjectSolver_Flags {
    pub const OBJECTSOLVER_ACTIVECLIP: Self = Self(1);
    pub const OBJECTSOLVER_SET_INVERSE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eObjectSolver_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eObjectSolver_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eObjectSolver_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eObjectSolver_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eObjectSolver_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eObjectSolver_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eStretchTo_Flags(pub i32);
impl eStretchTo_Flags {
    pub const STRETCHTOCON_USE_BULGE_MIN: Self = Self(1);
    pub const STRETCHTOCON_USE_BULGE_MAX: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eStretchTo_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eStretchTo_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eStretchTo_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eStretchTo_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eStretchTo_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eStretchTo_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct bConstraint {
    pub next: Option<Box<bConstraint>>,
    pub prev: Option<Box<bConstraint>>,
    pub data: *mut core::ffi::c_void,
    pub r#type: eBConstraint_Types,
    pub flag: eBConstraint_Flags,
    pub ownspace: eBConstraint_SpaceTypes,
    pub tarspace: eBConstraint_SpaceTypes,
    pub ui_expand_flag: i16,
    pub space_object: Option<Box<Object>>,
    pub space_subtarget: [u8; 64],
    pub name: [u8; 64],
    pub enforce: f32,
    pub headtail: f32,
    pub lin_error: f32,
    pub rot_error: f32,
}
impl Default for bConstraint {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            data: core::ptr::null_mut(),
            r#type: eBConstraint_Types::CONSTRAINT_TYPE_NULL,
            flag: eBConstraint_Flags(0),
            ownspace: eBConstraint_SpaceTypes::CONSTRAINT_SPACE_WORLD,
            tarspace: eBConstraint_SpaceTypes::CONSTRAINT_SPACE_WORLD,
            ui_expand_flag: 0,
            space_object: None,
            space_subtarget: core::array::from_fn(|_| Default::default()),
            name: core::array::from_fn(|_| Default::default()),
            enforce: 1.0,
            headtail: 0.0,
            lin_error: 0.0,
            rot_error: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bConstraintTarget {
    pub next: Option<Box<bConstraintTarget>>,
    pub prev: Option<Box<bConstraintTarget>>,
    pub tar: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub matrix: [[f32; 4]; 4],
    pub space: eBConstraint_SpaceTypes,
    pub _pad1: i8,
    pub flag: eConstraintTargetFlag,
    pub r#type: eConstraintObType,
    pub rotOrder: i16,
    pub weight: f32,
    pub _pad: [u8; 4],
}
impl Default for bConstraintTarget {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            tar: None,
            subtarget: core::array::from_fn(|_| Default::default()),
            matrix: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            space: eBConstraint_SpaceTypes::CONSTRAINT_SPACE_WORLD,
            _pad1: 0,
            flag: eConstraintTargetFlag(0),
            r#type: eConstraintObType::CONSTRAINT_OBTYPE_OBJECT,
            rotOrder: 0,
            weight: 0.0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bKinematicConstraint {
    pub tar: Option<Box<Object>>,
    pub iterations: i16,
    pub flag: eKinematic_Flags,
    pub rootbone: i16,
    pub max_rootbone: i16,
    pub subtarget: [u8; 64],
    pub poletar: Option<Box<Object>>,
    pub polesubtarget: [u8; 64],
    pub poleangle: f32,
    pub weight: f32,
    pub orientweight: f32,
    pub grabtarget: [f32; 3],
    pub r#type: eConstraint_IK_Type,
    pub mode: eDistLimit_Modes,
    pub dist: f32,
}
impl Default for bKinematicConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            iterations: 0,
            flag: eKinematic_Flags(0),
            rootbone: 0,
            max_rootbone: 0,
            subtarget: core::array::from_fn(|_| Default::default()),
            poletar: None,
            polesubtarget: core::array::from_fn(|_| Default::default()),
            poleangle: 0.0,
            weight: 0.0,
            orientweight: 0.0,
            grabtarget: core::array::from_fn(|_| 0.0),
            r#type: eConstraint_IK_Type::CONSTRAINT_IK_COPYPOSE,
            mode: eDistLimit_Modes::LIMITDIST_INSIDE,
            dist: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bSplineIKConstraint {
    pub tar: Option<Box<Object>>,
    pub points: Option<Box<f32>>,
    pub numpoints: i16,
    pub chainlen: i16,
    pub flag: eSplineIK_Flags,
    pub xzScaleMode: eSplineIK_XZScaleModes,
    pub yScaleMode: eSplineIK_YScaleModes,
    pub _pad: [i16; 3],
    pub bulge: f32,
    pub bulge_min: f32,
    pub bulge_max: f32,
    pub bulge_smooth: f32,
}
impl Default for bSplineIKConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            points: None,
            numpoints: 0,
            chainlen: 0,
            flag: eSplineIK_Flags(0),
            xzScaleMode: eSplineIK_XZScaleModes::CONSTRAINT_SPLINEIK_XZS_NONE,
            yScaleMode: eSplineIK_YScaleModes::CONSTRAINT_SPLINEIK_YS_NONE,
            _pad: core::array::from_fn(|_| 0),
            bulge: 0.0,
            bulge_min: 0.0,
            bulge_max: 0.0,
            bulge_smooth: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bArmatureConstraint {
    pub flag: eArmature_Flags,
    pub _pad: [u8; 4],
    pub targets: ListBaseT<bConstraintTarget>,
}
impl Default for bArmatureConstraint {
    fn default() -> Self {
        Self {
            flag: eArmature_Flags(0),
            _pad: core::array::from_fn(|_| 0),
            targets: ListBaseT::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bTrackToConstraint {
    pub tar: Option<Box<Object>>,
    pub reserved1: eTrackToAxis_Modes,
    pub reserved2: eUpAxis_Modes,
    pub flags: eTrackTo_Flags,
    pub _pad: [u8; 4],
    pub subtarget: [u8; 64],
}
impl Default for bTrackToConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            reserved1: eTrackToAxis_Modes::TRACK_X,
            reserved2: eUpAxis_Modes::UP_Y,
            flags: eTrackTo_Flags(0),
            _pad: core::array::from_fn(|_| 0),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bRotateLikeConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eCopyRotation_Flags,
    pub euler_order: eConstraint_EulerOrder,
    pub mix_mode: eCopyRotation_MixMode,
    pub _pad: [u8; 2],
    pub subtarget: [u8; 64],
}
impl Default for bRotateLikeConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eCopyRotation_Flags(0),
            euler_order: eConstraint_EulerOrder::CONSTRAINT_EULER_AUTO,
            mix_mode: eCopyRotation_MixMode::ROTLIKE_MIX_REPLACE,
            _pad: core::array::from_fn(|_| 0),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bLocateLikeConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eCopyLocation_Flags,
    pub reserved1: i32,
    pub subtarget: [u8; 64],
}
impl Default for bLocateLikeConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eCopyLocation_Flags(0),
            reserved1: 0,
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bSizeLikeConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eCopyScale_Flags,
    pub power: f32,
    pub subtarget: [u8; 64],
}
impl Default for bSizeLikeConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eCopyScale_Flags::SIZELIKE_MULTIPLY,
            power: 0.0,
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bSameVolumeConstraint {
    pub free_axis: eSameVolume_Axis,
    pub mode: eSameVolume_Mode,
    pub _pad: [u8; 2],
    pub volume: f32,
}
impl Default for bSameVolumeConstraint {
    fn default() -> Self {
        Self {
            free_axis: eSameVolume_Axis::SAMEVOL_X,
            mode: eSameVolume_Mode::SAMEVOL_STRICT,
            _pad: core::array::from_fn(|_| 0),
            volume: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bTransLikeConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eCopyTransforms_Flags,
    pub mix_mode: eCopyTransforms_MixMode,
    pub _pad: [u8; 3],
    pub subtarget: [u8; 64],
}
impl Default for bTransLikeConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eCopyTransforms_Flags(0),
            mix_mode: eCopyTransforms_MixMode::TRANSLIKE_MIX_REPLACE,
            _pad: core::array::from_fn(|_| 0),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bMinMaxConstraint {
    pub tar: Option<Box<Object>>,
    pub minmaxflag: i32,
    pub offset: f32,
    pub flag: eFloor_Flags,
    pub subtarget: [u8; 64],
    pub _pad: i32,
}
impl Default for bMinMaxConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            minmaxflag: 0,
            offset: 0.0,
            flag: eFloor_Flags(0),
            subtarget: core::array::from_fn(|_| Default::default()),
            _pad: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bActionConstraint {
    pub tar: Option<Box<Object>>,
    pub r#type: i16,
    pub local: i16,
    pub start: i32,
    pub end: i32,
    pub min: f32,
    pub max: f32,
    pub flag: eActionConstraint_Flags,
    pub mix_mode: eActionConstraint_MixMode,
    pub _pad: [u8; 3],
    pub eval_time: f32,
    pub act: Option<Box<bAction>>,
    pub action_slot_handle: i32,
    pub last_slot_identifier: [u8; 258],
    pub _pad1: [u8; 2],
    pub subtarget: [u8; 64],
}
impl Default for bActionConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            r#type: 0,
            local: 0,
            start: 0,
            end: 0,
            min: 0.0,
            max: 0.0,
            flag: eActionConstraint_Flags(0),
            mix_mode: eActionConstraint_MixMode::ACTCON_MIX_AFTER_FULL,
            _pad: core::array::from_fn(|_| 0),
            eval_time: 0.0,
            act: None,
            action_slot_handle: 0,
            last_slot_identifier: core::array::from_fn(|_| Default::default()),
            _pad1: core::array::from_fn(|_| 0),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bLockTrackConstraint {
    pub tar: Option<Box<Object>>,
    pub trackflag: eTrackToAxis_Modes,
    pub lockflag: eLockAxis_Modes,
    pub subtarget: [u8; 64],
}
impl Default for bLockTrackConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            trackflag: eTrackToAxis_Modes::TRACK_X,
            lockflag: eLockAxis_Modes::LOCK_X,
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bDampTrackConstraint {
    pub tar: Option<Box<Object>>,
    pub trackflag: eTrackToAxis_Modes,
    pub _pad: [u8; 4],
    pub subtarget: [u8; 64],
}
impl Default for bDampTrackConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            trackflag: eTrackToAxis_Modes::TRACK_X,
            _pad: core::array::from_fn(|_| 0),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bFollowPathConstraint {
    pub tar: Option<Box<Object>>,
    pub offset: f32,
    pub offset_fac: f32,
    pub followflag: eFollowPath_Flags,
    pub trackflag: i16,
    pub upflag: i16,
}
impl Default for bFollowPathConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            offset: 0.0,
            offset_fac: 0.0,
            followflag: eFollowPath_Flags(0),
            trackflag: 0,
            upflag: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bStretchToConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eStretchTo_Flags,
    pub volmode: eStretchTo_VolMode,
    pub plane: eStretchTo_PlaneMode,
    pub orglength: f32,
    pub bulge: f32,
    pub bulge_min: f32,
    pub bulge_max: f32,
    pub bulge_smooth: f32,
    pub subtarget: [u8; 64],
}
impl Default for bStretchToConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eStretchTo_Flags(0),
            volmode: eStretchTo_VolMode::VOLUME_XZ,
            plane: eStretchTo_PlaneMode::PLANE_X,
            orglength: 0.0,
            bulge: 0.0,
            bulge_min: 0.0,
            bulge_max: 0.0,
            bulge_smooth: 0.0,
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bRigidBodyJointConstraint {
    pub tar: Option<Box<Object>>,
    pub child: Option<Box<Object>>,
    pub r#type: i32,
    pub pivX: f32,
    pub pivY: f32,
    pub pivZ: f32,
    pub axX: f32,
    pub axY: f32,
    pub axZ: f32,
    pub minLimit: [f32; 6],
    pub maxLimit: [f32; 6],
    pub extraFz: f32,
    pub flag: i16,
    pub _pad: [u8; 6],
}
impl Default for bRigidBodyJointConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            child: None,
            r#type: 0,
            pivX: 0.0,
            pivY: 0.0,
            pivZ: 0.0,
            axX: 0.0,
            axY: 0.0,
            axZ: 0.0,
            minLimit: core::array::from_fn(|_| 0.0),
            maxLimit: core::array::from_fn(|_| 0.0),
            extraFz: 0.0,
            flag: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bClampToConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eClampTo_Modes,
    pub flag2: eClampTo_Flags,
}
impl Default for bClampToConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eClampTo_Modes::CLAMPTO_AUTO,
            flag2: eClampTo_Flags(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bChildOfConstraint {
    pub tar: Option<Box<Object>>,
    pub flag: eChildOf_Flags,
    pub _pad: [u8; 4],
    pub invmat: [[f32; 4]; 4],
    pub subtarget: [u8; 64],
}
impl Default for bChildOfConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            flag: eChildOf_Flags::CHILDOF_ALL,
            _pad: core::array::from_fn(|_| 0),
            invmat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            subtarget: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bTransformConstraint {
    pub tar: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub from: eTransform_ToFrom,
    pub to: eTransform_ToFrom,
    pub map: [u8; 3],
    pub expo: i8,
    pub from_rotation_mode: i8,
    pub to_euler_order: eConstraint_EulerOrder,
    pub mix_mode_loc: eTransform_MixModeLoc,
    pub mix_mode_rot: eTransform_MixModeRot,
    pub mix_mode_scale: eTransform_MixModeScale,
    pub _pad: [u8; 3],
    pub from_min: [f32; 3],
    pub from_max: [f32; 3],
    pub to_min: [f32; 3],
    pub to_max: [f32; 3],
    pub from_min_rot: [f32; 3],
    pub from_max_rot: [f32; 3],
    pub to_min_rot: [f32; 3],
    pub to_max_rot: [f32; 3],
    pub from_min_scale: [f32; 3],
    pub from_max_scale: [f32; 3],
    pub to_min_scale: [f32; 3],
    pub to_max_scale: [f32; 3],
}
impl Default for bTransformConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            subtarget: core::array::from_fn(|_| Default::default()),
            from: eTransform_ToFrom::TRANS_LOCATION,
            to: eTransform_ToFrom::TRANS_LOCATION,
            map: Default::default(),
            expo: 0,
            from_rotation_mode: 0,
            to_euler_order: eConstraint_EulerOrder::CONSTRAINT_EULER_AUTO,
            mix_mode_loc: eTransform_MixModeLoc::TRANS_MIXLOC_ADD,
            mix_mode_rot: eTransform_MixModeRot::TRANS_MIXROT_ADD,
            mix_mode_scale: eTransform_MixModeScale::TRANS_MIXSCALE_REPLACE,
            _pad: core::array::from_fn(|_| 0),
            from_min: core::array::from_fn(|_| 0.0),
            from_max: core::array::from_fn(|_| 0.0),
            to_min: core::array::from_fn(|_| 0.0),
            to_max: core::array::from_fn(|_| 0.0),
            from_min_rot: core::array::from_fn(|_| 0.0),
            from_max_rot: core::array::from_fn(|_| 0.0),
            to_min_rot: core::array::from_fn(|_| 0.0),
            to_max_rot: core::array::from_fn(|_| 0.0),
            from_min_scale: core::array::from_fn(|_| 0.0),
            from_max_scale: core::array::from_fn(|_| 0.0),
            to_min_scale: core::array::from_fn(|_| 0.0),
            to_max_scale: core::array::from_fn(|_| 0.0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bPivotConstraint {
    pub tar: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub offset: [f32; 3],
    pub rotAxis: ePivotConstraint_Axis,
    pub flag: ePivotConstraint_Flag,
}
impl Default for bPivotConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            subtarget: core::array::from_fn(|_| Default::default()),
            offset: core::array::from_fn(|_| 0.0),
            rotAxis: ePivotConstraint_Axis::PIVOTCON_AXIS_X_NEG,
            flag: ePivotConstraint_Flag(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bLocLimitConstraint {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub zmin: f32,
    pub zmax: f32,
    pub flag: eTransformLimits_Flags,
    pub flag2: eTransformLimits_Flags2,
}
impl Default for bLocLimitConstraint {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
            zmin: 0.0,
            zmax: 0.0,
            flag: eTransformLimits_Flags(0),
            flag2: eTransformLimits_Flags2(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bRotLimitConstraint {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub zmin: f32,
    pub zmax: f32,
    pub flag: eRotLimit_Flags,
    pub flag2: eTransformLimits_Flags2,
    pub euler_order: eConstraint_EulerOrder,
    pub _pad: [u8; 3],
}
impl Default for bRotLimitConstraint {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
            zmin: 0.0,
            zmax: 0.0,
            flag: eRotLimit_Flags(0),
            flag2: eTransformLimits_Flags2(0),
            euler_order: eConstraint_EulerOrder::CONSTRAINT_EULER_AUTO,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bSizeLimitConstraint {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub zmin: f32,
    pub zmax: f32,
    pub flag: eTransformLimits_Flags,
    pub flag2: eTransformLimits_Flags2,
}
impl Default for bSizeLimitConstraint {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
            zmin: 0.0,
            zmax: 0.0,
            flag: eTransformLimits_Flags(0),
            flag2: eTransformLimits_Flags2(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bDistLimitConstraint {
    pub tar: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub dist: f32,
    pub soft: f32,
    pub flag: eDistLimit_Flag,
    pub mode: eDistLimit_Modes,
    pub _pad: [u8; 4],
}
impl Default for bDistLimitConstraint {
    fn default() -> Self {
        Self {
            tar: None,
            subtarget: core::array::from_fn(|_| Default::default()),
            dist: 0.0,
            soft: 0.0,
            flag: eDistLimit_Flag(0),
            mode: eDistLimit_Modes::LIMITDIST_INSIDE,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bShrinkwrapConstraint {
    pub target: Option<Box<Object>>,
    pub dist: f32,
    pub shrinkType: i16,
    pub projAxis: i8,
    pub projAxisSpace: i8,
    pub projLimit: f32,
    pub shrinkMode: i8,
    pub flag: eShrinkwrap_Flags,
    pub trackAxis: i8,
    pub _pad: i8,
}
impl Default for bShrinkwrapConstraint {
    fn default() -> Self {
        Self {
            target: None,
            dist: 0.0,
            shrinkType: 0,
            projAxis: 0,
            projAxisSpace: 0,
            projLimit: 0.0,
            shrinkMode: 0,
            flag: eShrinkwrap_Flags(0),
            trackAxis: 0,
            _pad: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bFollowTrackConstraint {
    pub clip: Option<Box<MovieClip>>,
    pub track: [u8; 64],
    pub flag: eFollowTrack_Flags,
    pub frame_method: eFollowTrack_FrameMethod,
    pub object: [u8; 64],
    pub camera: Option<Box<Object>>,
    pub depth_ob: Option<Box<Object>>,
}
impl Default for bFollowTrackConstraint {
    fn default() -> Self {
        Self {
            clip: None,
            track: core::array::from_fn(|_| Default::default()),
            flag: eFollowTrack_Flags(0),
            frame_method: eFollowTrack_FrameMethod::FOLLOWTRACK_FRAME_STRETCH,
            object: core::array::from_fn(|_| Default::default()),
            camera: None,
            depth_ob: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bCameraSolverConstraint {
    pub clip: Option<Box<MovieClip>>,
    pub flag: eCameraSolver_Flags,
    pub _pad: [u8; 4],
}
impl Default for bCameraSolverConstraint {
    fn default() -> Self {
        Self {
            clip: None,
            flag: eCameraSolver_Flags(0),
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bObjectSolverConstraint {
    pub clip: Option<Box<MovieClip>>,
    pub flag: eObjectSolver_Flags,
    pub _pad: [u8; 4],
    pub object: [u8; 64],
    pub invmat: [[f32; 4]; 4],
    pub camera: Option<Box<Object>>,
}
impl Default for bObjectSolverConstraint {
    fn default() -> Self {
        Self {
            clip: None,
            flag: eObjectSolver_Flags(0),
            _pad: core::array::from_fn(|_| 0),
            object: core::array::from_fn(|_| Default::default()),
            invmat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            camera: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bTransformCacheConstraint {
    pub cache_file: Option<Box<CacheFile>>,
    pub object_path: [u8; 1024],
    pub reader: Option<Box<CacheReader>>,
    pub reader_object_path: [u8; 1024],
}
impl Default for bTransformCacheConstraint {
    fn default() -> Self {
        Self {
            cache_file: None,
            object_path: core::array::from_fn(|_| Default::default()),
            reader: None,
            reader_object_path: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bGeometryAttributeConstraint {
    pub target: Option<Box<Object>>,
    pub attribute_name: *mut core::ffi::c_char,
    pub sample_index: i32,
    pub apply_target_transform: u8,
    pub mix_mode: Attribute_MixMode,
    pub domain: Attribute_Domain,
    pub data_type: Attribute_Data_Type,
    pub flags: eGeometryAttributeConstraint_Flags,
    pub _pad0: [u8; 7],
}
impl Default for bGeometryAttributeConstraint {
    fn default() -> Self {
        Self {
            target: None,
            attribute_name: core::ptr::null_mut(),
            sample_index: 0,
            apply_target_transform: 0,
            mix_mode: Attribute_MixMode::CON_ATTRIBUTE_MIX_REPLACE,
            domain: Attribute_Domain::CON_ATTRIBUTE_DOMAIN_POINT,
            data_type: Attribute_Data_Type::CON_ATTRIBUTE_VECTOR,
            flags: eGeometryAttributeConstraint_Flags(0),
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_econstrainttargetflag_values() {
        assert_eq!(eConstraintTargetFlag::CONSTRAINT_TAR_TEMP.bits(), 1);
        assert_eq!(eConstraintTargetFlag::CONSTRAINT_TAR_CUSTOM_SPACE.bits(), 2);
    }
    #[test] fn enum_econstraintobtype_values() {
        assert_eq!(eConstraintObType::CONSTRAINT_OBTYPE_OBJECT as i64, 1);
        assert_eq!(eConstraintObType::CONSTRAINT_OBTYPE_BONE as i64, 2);
        assert_eq!(eConstraintObType::CONSTRAINT_OBTYPE_VERT as i64, 3);
    }
    #[test] fn enum_econstraint_ik_type_values() {
        assert_eq!(eConstraint_IK_Type::CONSTRAINT_IK_COPYPOSE as i64, 0);
        assert_eq!(eConstraint_IK_Type::CONSTRAINT_IK_DISTANCE as i64, 1);
    }
    #[test] fn enum_egeometryattributeconstraint_flags_values() {
        assert_eq!(eGeometryAttributeConstraint_Flags::APPLY_TARGET_TRANSFORM.bits(), 1);
        assert_eq!(eGeometryAttributeConstraint_Flags::MIX_LOC.bits(), 2);
        assert_eq!(eGeometryAttributeConstraint_Flags::MIX_ROT.bits(), 4);
    }
    #[test] fn enum_attribute_domain_values() {
        assert_eq!(Attribute_Domain::CON_ATTRIBUTE_DOMAIN_POINT as i64, 0);
        assert_eq!(Attribute_Domain::CON_ATTRIBUTE_DOMAIN_EDGE as i64, 1);
        assert_eq!(Attribute_Domain::CON_ATTRIBUTE_DOMAIN_FACE as i64, 2);
    }
    #[test] fn enum_attribute_data_type_values() {
        assert_eq!(Attribute_Data_Type::CON_ATTRIBUTE_VECTOR as i64, 0);
        assert_eq!(Attribute_Data_Type::CON_ATTRIBUTE_QUATERNION as i64, 1);
        assert_eq!(Attribute_Data_Type::CON_ATTRIBUTE_4X4MATRIX as i64, 2);
    }
    #[test] fn enum_attribute_mixmode_values() {
        assert_eq!(Attribute_MixMode::CON_ATTRIBUTE_MIX_REPLACE as i64, 0);
        assert_eq!(Attribute_MixMode::CON_ATTRIBUTE_MIX_BEFORE_SPLIT as i64, 1);
        assert_eq!(Attribute_MixMode::CON_ATTRIBUTE_MIX_AFTER_SPLIT as i64, 2);
    }
    #[test] fn enum_ebconstraint_types_values() {
        assert_eq!(eBConstraint_Types::CONSTRAINT_TYPE_NULL as i64, 0);
        assert_eq!(eBConstraint_Types::CONSTRAINT_TYPE_CHILDOF as i64, 1);
        assert_eq!(eBConstraint_Types::CONSTRAINT_TYPE_TRACKTO as i64, 2);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<bConstraint>(), 184, "bConstraint");
        assert_eq!(core::mem::size_of::<bConstraintTarget>(), 168, "bConstraintTarget");
        assert_eq!(core::mem::size_of::<bKinematicConstraint>(), 184, "bKinematicConstraint");
        assert_eq!(core::mem::size_of::<bSplineIKConstraint>(), 48, "bSplineIKConstraint");
        assert_eq!(core::mem::size_of::<bArmatureConstraint>(), 24, "bArmatureConstraint");
        assert_eq!(core::mem::size_of::<bTrackToConstraint>(), 88, "bTrackToConstraint");
        assert_eq!(core::mem::size_of::<bRotateLikeConstraint>(), 80, "bRotateLikeConstraint");
        assert_eq!(core::mem::size_of::<bLocateLikeConstraint>(), 80, "bLocateLikeConstraint");
        assert_eq!(core::mem::size_of::<bSizeLikeConstraint>(), 80, "bSizeLikeConstraint");
        assert_eq!(core::mem::size_of::<bSameVolumeConstraint>(), 8, "bSameVolumeConstraint");
        assert_eq!(core::mem::size_of::<bTransLikeConstraint>(), 80, "bTransLikeConstraint");
        assert_eq!(core::mem::size_of::<bMinMaxConstraint>(), 88, "bMinMaxConstraint");
        assert_eq!(core::mem::size_of::<bActionConstraint>(), 376, "bActionConstraint");
        assert_eq!(core::mem::size_of::<bLockTrackConstraint>(), 80, "bLockTrackConstraint");
        assert_eq!(core::mem::size_of::<bDampTrackConstraint>(), 80, "bDampTrackConstraint");
        assert_eq!(core::mem::size_of::<bFollowPathConstraint>(), 24, "bFollowPathConstraint");
        assert_eq!(core::mem::size_of::<bStretchToConstraint>(), 104, "bStretchToConstraint");
        assert_eq!(core::mem::size_of::<bRigidBodyJointConstraint>(), 104, "bRigidBodyJointConstraint");
        assert_eq!(core::mem::size_of::<bClampToConstraint>(), 16, "bClampToConstraint");
        assert_eq!(core::mem::size_of::<bChildOfConstraint>(), 144, "bChildOfConstraint");
        assert_eq!(core::mem::size_of::<bTransformConstraint>(), 232, "bTransformConstraint");
        assert_eq!(core::mem::size_of::<bPivotConstraint>(), 88, "bPivotConstraint");
        assert_eq!(core::mem::size_of::<bLocLimitConstraint>(), 28, "bLocLimitConstraint");
        assert_eq!(core::mem::size_of::<bRotLimitConstraint>(), 32, "bRotLimitConstraint");
        assert_eq!(core::mem::size_of::<bSizeLimitConstraint>(), 28, "bSizeLimitConstraint");
        assert_eq!(core::mem::size_of::<bDistLimitConstraint>(), 88, "bDistLimitConstraint");
        assert_eq!(core::mem::size_of::<bShrinkwrapConstraint>(), 24, "bShrinkwrapConstraint");
        assert_eq!(core::mem::size_of::<bFollowTrackConstraint>(), 160, "bFollowTrackConstraint");
        assert_eq!(core::mem::size_of::<bCameraSolverConstraint>(), 16, "bCameraSolverConstraint");
        assert_eq!(core::mem::size_of::<bObjectSolverConstraint>(), 152, "bObjectSolverConstraint");
        assert_eq!(core::mem::size_of::<bTransformCacheConstraint>(), 2064, "bTransformCacheConstraint");
        assert_eq!(core::mem::size_of::<bGeometryAttributeConstraint>(), 32, "bGeometryAttributeConstraint");
    }
    #[test] fn struct_defaults() {
        assert_eq!(bConstraint::default().ui_expand_flag, 0);
        assert_eq!(bConstraintTarget::default().rotOrder, 0);
        assert_eq!(bKinematicConstraint::default().iterations, 0);
        assert_eq!(bSplineIKConstraint::default().numpoints, 0);
        assert_eq!(bLocateLikeConstraint::default().reserved1, 0);
        assert_eq!(bMinMaxConstraint::default().minmaxflag, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for bConstraint {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data, r#type: self.r#type.clone(), flag: self.flag.clone(), ownspace: self.ownspace.clone(), tarspace: self.tarspace.clone(), ui_expand_flag: self.ui_expand_flag.clone(), space_object: self.space_object.clone(), space_subtarget: self.space_subtarget.clone(), name: self.name.clone(), enforce: self.enforce.clone(), headtail: self.headtail.clone(), lin_error: self.lin_error.clone(), rot_error: self.rot_error.clone() }
    }
}
impl PartialEq for bConstraint {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data && self.r#type == other.r#type && self.flag == other.flag && self.ownspace == other.ownspace && self.tarspace == other.tarspace && self.ui_expand_flag == other.ui_expand_flag && self.space_object == other.space_object && self.space_subtarget == other.space_subtarget && self.name == other.name && self.enforce == other.enforce && self.headtail == other.headtail && self.lin_error == other.lin_error && self.rot_error == other.rot_error
    }
}
