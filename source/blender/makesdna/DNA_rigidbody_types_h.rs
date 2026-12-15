// Rust port of Blender's `source/blender/makesdna/DNA_rigidbody_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_rigidbody_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 364;

/// Conversion status of this file.
pub const STATUS: &str = "written";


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

/// Opaque neighbour type (defined in DNA_collection_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Collection {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_force_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct EffectorWeights {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Object {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_pointcache_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PointCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct RigidBodyWorld_Runtime {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_rigidbody_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyWorld_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eRigidBodyWorld_Flag {
    pub const RBW_FLAG_MUTED: Self = Self(1);
    pub const RBW_FLAG_USE_SPLIT_IMPULSE: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyWorld_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyWorld_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyWorld_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyWorld_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyWorld_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyWorld_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyWorld_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRigidBodyWorld_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyOb_Type(pub i16);
#[allow(non_upper_case_globals)]
impl eRigidBodyOb_Type {
    pub const RBO_TYPE_ACTIVE: Self = Self(0);
    pub const RBO_TYPE_PASSIVE: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyOb_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyOb_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyOb_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyOb_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyOb_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyOb_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyOb_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRigidBodyOb_Type {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyOb_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eRigidBodyOb_Flag {
    pub const RBO_FLAG_KINEMATIC: Self = Self(1);
    pub const RBO_FLAG_NEEDS_VALIDATE: Self = Self(2);
    pub const RBO_FLAG_NEEDS_RESHAPE: Self = Self(4);
    pub const RBO_FLAG_USE_DEACTIVATION: Self = Self(8);
    pub const RBO_FLAG_START_DEACTIVATED: Self = Self(16);
    pub const RBO_FLAG_DISABLED: Self = Self(32);
    pub const RBO_FLAG_USE_MARGIN: Self = Self(64);
    pub const RBO_FLAG_USE_DEFORM: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyOb_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyOb_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyOb_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyOb_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyOb_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyOb_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyOb_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRigidBodyOb_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBody_Shape(pub i16);
#[allow(non_upper_case_globals)]
impl eRigidBody_Shape {
    pub const RB_SHAPE_BOX: Self = Self(0);
    pub const RB_SHAPE_SPHERE: Self = Self(1);
    pub const RB_SHAPE_CAPSULE: Self = Self(2);
    pub const RB_SHAPE_CYLINDER: Self = Self(3);
    pub const RB_SHAPE_CONE: Self = Self(4);
    pub const RB_SHAPE_CONVEXH: Self = Self(5);
    pub const RB_SHAPE_TRIMESH: Self = Self(6);
    pub const RB_SHAPE_COMPOUND: Self = Self(7);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBody_Shape {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBody_Shape {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBody_Shape {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBody_Shape {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBody_Shape {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBody_Shape {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBody_Shape {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRigidBody_Shape {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBody_MeshSource(pub i16);
#[allow(non_upper_case_globals)]
impl eRigidBody_MeshSource {
    pub const RBO_MESH_BASE: Self = Self(0);
    pub const RBO_MESH_DEFORM: Self = Self(1);
    pub const RBO_MESH_FINAL: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBody_MeshSource {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBody_MeshSource {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBody_MeshSource {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBody_MeshSource {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBody_MeshSource {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBody_MeshSource {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBody_MeshSource {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRigidBody_MeshSource {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyCon_Type(pub i16);
#[allow(non_upper_case_globals)]
impl eRigidBodyCon_Type {
    pub const RBC_TYPE_POINT: Self = Self(0);
    pub const RBC_TYPE_HINGE: Self = Self(1);
    pub const RBC_TYPE_SLIDER: Self = Self(3);
    pub const RBC_TYPE_6DOF: Self = Self(5);
    pub const RBC_TYPE_6DOF_SPRING: Self = Self(6);
    pub const RBC_TYPE_FIXED: Self = Self(8);
    pub const RBC_TYPE_PISTON: Self = Self(9);
    pub const RBC_TYPE_MOTOR: Self = Self(11);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyCon_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyCon_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyCon_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyCon_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyCon_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyCon_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyCon_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRigidBodyCon_Type {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyCon_SpringType(pub i8);
#[allow(non_upper_case_globals)]
impl eRigidBodyCon_SpringType {
    pub const RBC_SPRING_TYPE1: Self = Self(0);
    pub const RBC_SPRING_TYPE2: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyCon_SpringType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyCon_SpringType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyCon_SpringType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyCon_SpringType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyCon_SpringType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyCon_SpringType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyCon_SpringType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eRigidBodyCon_SpringType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRigidBodyCon_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eRigidBodyCon_Flag {
    pub const RBC_FLAG_ENABLED: Self = Self(1);
    pub const RBC_FLAG_NEEDS_VALIDATE: Self = Self(2);
    pub const RBC_FLAG_DISABLE_COLLISIONS: Self = Self(4);
    pub const RBC_FLAG_USE_BREAKING: Self = Self(8);
    pub const RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS: Self = Self(16);
    pub const RBC_FLAG_USE_LIMIT_LIN_X: Self = Self(32);
    pub const RBC_FLAG_USE_LIMIT_LIN_Y: Self = Self(64);
    pub const RBC_FLAG_USE_LIMIT_LIN_Z: Self = Self(128);
    pub const RBC_FLAG_USE_LIMIT_ANG_X: Self = Self(256);
    pub const RBC_FLAG_USE_LIMIT_ANG_Y: Self = Self(512);
    pub const RBC_FLAG_USE_LIMIT_ANG_Z: Self = Self(1024);
    pub const RBC_FLAG_USE_SPRING_X: Self = Self(2048);
    pub const RBC_FLAG_USE_SPRING_Y: Self = Self(4096);
    pub const RBC_FLAG_USE_SPRING_Z: Self = Self(8192);
    pub const RBC_FLAG_USE_MOTOR_LIN: Self = Self(16384);
    pub const RBC_FLAG_USE_MOTOR_ANG: Self = Self(32768);
    pub const RBC_FLAG_USE_SPRING_ANG_X: Self = Self(65536);
    pub const RBC_FLAG_USE_SPRING_ANG_Y: Self = Self(131072);
    pub const RBC_FLAG_USE_SPRING_ANG_Z: Self = Self(262144);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRigidBodyCon_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRigidBodyCon_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRigidBodyCon_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRigidBodyCon_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRigidBodyCon_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRigidBodyCon_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRigidBodyCon_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRigidBodyCon_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RigidBodyWorld_Shared {
    pub pointcache: *mut PointCache,
    pub ptcaches: ListBaseT<PointCache>,
    pub runtime: *mut RigidBodyWorld_Runtime,
}
impl Default for RigidBodyWorld_Shared {
    fn default() -> Self {
        Self {
            pointcache: core::ptr::null_mut(),
            ptcaches: ListBaseT::EMPTY,
            runtime: core::ptr::null_mut(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RigidBodyWorld {
    pub effector_weights: *mut EffectorWeights,
    pub group: *mut Collection,
    pub objects: *mut *mut Object,
    pub constraints: *mut Collection,
    pub _pad: [i8; 4],
    pub ltime: f32,
    pub shared: *mut RigidBodyWorld_Shared,
    pub pointcache: *mut PointCache,
    pub ptcaches: ListBaseT<PointCache>,
    pub numbodies: i32,
    pub substeps_per_frame: i16,
    pub num_solver_iterations: i16,
    pub flag: eRigidBodyWorld_Flag,
    pub time_scale: f32,
}
impl RigidBodyWorld {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for RigidBodyWorld {
    fn default() -> Self {
        Self {
            effector_weights: core::ptr::null_mut(),
            group: core::ptr::null_mut(),
            objects: core::ptr::null_mut(),
            constraints: core::ptr::null_mut(),
            _pad: Default::default(),
            ltime: 0.0,
            shared: core::ptr::null_mut(),
            pointcache: core::ptr::null_mut(),
            ptcaches: ListBaseT::EMPTY,
            numbodies: 0,
            substeps_per_frame: 0,
            num_solver_iterations: 0,
            flag: Default::default(),
            time_scale: 0.0,
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RigidBodyOb_Shared {
    pub physics_object: *mut core::ffi::c_void,
    pub physics_shape: *mut core::ffi::c_void,
}
impl Default for RigidBodyOb_Shared {
    fn default() -> Self {
        Self {
            physics_object: core::ptr::null_mut(),
            physics_shape: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RigidBodyOb {
    pub r#type: eRigidBodyOb_Type,
    pub shape: eRigidBody_Shape,
    pub flag: eRigidBodyOb_Flag,
    pub col_groups: i32,
    pub mesh_source: eRigidBody_MeshSource,
    pub _pad: [i8; 2],
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub margin: f32,
    pub lin_damping: f32,
    pub ang_damping: f32,
    pub lin_sleep_thresh: f32,
    pub ang_sleep_thresh: f32,
    pub orn: [f32; 4],
    pub pos: [f32; 3],
    pub _pad1: [i8; 4],
    pub shared: *mut RigidBodyOb_Shared,
}
impl Default for RigidBodyOb {
    fn default() -> Self {
        Self {
            r#type: eRigidBodyOb_Type::RBO_TYPE_ACTIVE,
            shape: eRigidBody_Shape::RB_SHAPE_BOX,
            flag: Default::default(),
            col_groups: 0,
            mesh_source: eRigidBody_MeshSource::RBO_MESH_BASE,
            _pad: Default::default(),
            mass: 0.0,
            friction: 0.0,
            restitution: 0.0,
            margin: 0.0,
            lin_damping: 0.0,
            ang_damping: 0.0,
            lin_sleep_thresh: 0.0,
            ang_sleep_thresh: 0.0,
            orn: Default::default(),
            pos: Default::default(),
            _pad1: Default::default(),
            shared: core::ptr::null_mut(),
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RigidBodyCon {
    pub ob1: *mut Object,
    pub ob2: *mut Object,
    pub r#type: eRigidBodyCon_Type,
    pub num_solver_iterations: i16,
    pub flag: eRigidBodyCon_Flag,
    pub breaking_threshold: f32,
    pub spring_type: eRigidBodyCon_SpringType,
    pub _pad: [i8; 3],
    pub limit_lin_x_lower: f32,
    pub limit_lin_x_upper: f32,
    pub limit_lin_y_lower: f32,
    pub limit_lin_y_upper: f32,
    pub limit_lin_z_lower: f32,
    pub limit_lin_z_upper: f32,
    pub limit_ang_x_lower: f32,
    pub limit_ang_x_upper: f32,
    pub limit_ang_y_lower: f32,
    pub limit_ang_y_upper: f32,
    pub limit_ang_z_lower: f32,
    pub limit_ang_z_upper: f32,
    pub spring_stiffness_x: f32,
    pub spring_stiffness_y: f32,
    pub spring_stiffness_z: f32,
    pub spring_stiffness_ang_x: f32,
    pub spring_stiffness_ang_y: f32,
    pub spring_stiffness_ang_z: f32,
    pub spring_damping_x: f32,
    pub spring_damping_y: f32,
    pub spring_damping_z: f32,
    pub spring_damping_ang_x: f32,
    pub spring_damping_ang_y: f32,
    pub spring_damping_ang_z: f32,
    pub motor_lin_target_velocity: f32,
    pub motor_ang_target_velocity: f32,
    pub motor_lin_max_impulse: f32,
    pub motor_ang_max_impulse: f32,
    pub physics_constraint: *mut core::ffi::c_void,
}
impl Default for RigidBodyCon {
    fn default() -> Self {
        Self {
            ob1: core::ptr::null_mut(),
            ob2: core::ptr::null_mut(),
            r#type: eRigidBodyCon_Type::RBC_TYPE_POINT,
            num_solver_iterations: 0,
            flag: Default::default(),
            breaking_threshold: 0.0,
            spring_type: eRigidBodyCon_SpringType::RBC_SPRING_TYPE1,
            _pad: Default::default(),
            limit_lin_x_lower: 0.0,
            limit_lin_x_upper: 0.0,
            limit_lin_y_lower: 0.0,
            limit_lin_y_upper: 0.0,
            limit_lin_z_lower: 0.0,
            limit_lin_z_upper: 0.0,
            limit_ang_x_lower: 0.0,
            limit_ang_x_upper: 0.0,
            limit_ang_y_lower: 0.0,
            limit_ang_y_upper: 0.0,
            limit_ang_z_lower: 0.0,
            limit_ang_z_upper: 0.0,
            spring_stiffness_x: 0.0,
            spring_stiffness_y: 0.0,
            spring_stiffness_z: 0.0,
            spring_stiffness_ang_x: 0.0,
            spring_stiffness_ang_y: 0.0,
            spring_stiffness_ang_z: 0.0,
            spring_damping_x: 0.0,
            spring_damping_y: 0.0,
            spring_damping_z: 0.0,
            spring_damping_ang_x: 0.0,
            spring_damping_ang_y: 0.0,
            spring_damping_ang_z: 0.0,
            motor_lin_target_velocity: 0.0,
            motor_ang_target_velocity: 0.0,
            motor_lin_max_impulse: 0.0,
            motor_ang_max_impulse: 0.0,
            physics_constraint: core::ptr::null_mut(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eRigidBodyWorld_Flag::RBW_FLAG_MUTED.0, 1);
        assert_eq!(eRigidBodyWorld_Flag::RBW_FLAG_USE_SPLIT_IMPULSE.0, 4);
        assert_eq!(core::mem::size_of::<eRigidBodyWorld_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eRigidBodyOb_Type::RBO_TYPE_ACTIVE.0, 0);
        assert_eq!(eRigidBodyOb_Type::RBO_TYPE_PASSIVE.0, 1);
        assert_eq!(core::mem::size_of::<eRigidBodyOb_Type>(), core::mem::size_of::<i16>());
        assert_eq!(eRigidBodyOb_Flag::RBO_FLAG_KINEMATIC.0, 1);
        assert_eq!(eRigidBodyOb_Flag::RBO_FLAG_USE_DEFORM.0, 128);
        assert_eq!(core::mem::size_of::<eRigidBodyOb_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eRigidBody_Shape::RB_SHAPE_BOX.0, 0);
        assert_eq!(eRigidBody_Shape::RB_SHAPE_COMPOUND.0, 7);
        assert_eq!(core::mem::size_of::<eRigidBody_Shape>(), core::mem::size_of::<i16>());
        assert_eq!(eRigidBody_MeshSource::RBO_MESH_BASE.0, 0);
        assert_eq!(eRigidBody_MeshSource::RBO_MESH_FINAL.0, 2);
        assert_eq!(core::mem::size_of::<eRigidBody_MeshSource>(), core::mem::size_of::<i16>());
        assert_eq!(eRigidBodyCon_Type::RBC_TYPE_POINT.0, 0);
        assert_eq!(eRigidBodyCon_Type::RBC_TYPE_MOTOR.0, 11);
        assert_eq!(core::mem::size_of::<eRigidBodyCon_Type>(), core::mem::size_of::<i16>());
        assert_eq!(eRigidBodyCon_SpringType::RBC_SPRING_TYPE1.0, 0);
        assert_eq!(eRigidBodyCon_SpringType::RBC_SPRING_TYPE2.0, 1);
        assert_eq!(core::mem::size_of::<eRigidBodyCon_SpringType>(), core::mem::size_of::<i8>());
        assert_eq!(eRigidBodyCon_Flag::RBC_FLAG_ENABLED.0, 1);
        assert_eq!(eRigidBodyCon_Flag::RBC_FLAG_USE_SPRING_ANG_Z.0, 262144);
        assert_eq!(core::mem::size_of::<eRigidBodyCon_Flag>(), core::mem::size_of::<i32>());
        let _ = RigidBodyWorld_Shared::default();
        let _ = RigidBodyWorld::default();
        let _ = RigidBodyOb_Shared::default();
        let _ = RigidBodyOb::default();
        assert_eq!(RigidBodyOb::default().r#type, eRigidBodyOb_Type::RBO_TYPE_ACTIVE);
        assert_eq!(RigidBodyOb::default().shape, eRigidBody_Shape::RB_SHAPE_BOX);
        let _ = RigidBodyCon::default();
        assert_eq!(RigidBodyCon::default().r#type, eRigidBodyCon_Type::RBC_TYPE_POINT);
        assert_eq!(RigidBodyCon::default().spring_type, eRigidBodyCon_SpringType::RBC_SPRING_TYPE1);
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());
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
impl Clone for RigidBodyOb_Shared {
    fn clone(&self) -> Self {
        Self { physics_object: self.physics_object, physics_shape: self.physics_shape }
    }
}
impl PartialEq for RigidBodyOb_Shared {
    fn eq(&self, other: &Self) -> bool {
        self.physics_object == other.physics_object && self.physics_shape == other.physics_shape
    }
}
impl Clone for RigidBodyCon {
    fn clone(&self) -> Self {
        Self { ob1: self.ob1.clone(), ob2: self.ob2.clone(), r#type: self.r#type.clone(), num_solver_iterations: self.num_solver_iterations.clone(), flag: self.flag.clone(), breaking_threshold: self.breaking_threshold.clone(), spring_type: self.spring_type.clone(), _pad: self._pad.clone(), limit_lin_x_lower: self.limit_lin_x_lower.clone(), limit_lin_x_upper: self.limit_lin_x_upper.clone(), limit_lin_y_lower: self.limit_lin_y_lower.clone(), limit_lin_y_upper: self.limit_lin_y_upper.clone(), limit_lin_z_lower: self.limit_lin_z_lower.clone(), limit_lin_z_upper: self.limit_lin_z_upper.clone(), limit_ang_x_lower: self.limit_ang_x_lower.clone(), limit_ang_x_upper: self.limit_ang_x_upper.clone(), limit_ang_y_lower: self.limit_ang_y_lower.clone(), limit_ang_y_upper: self.limit_ang_y_upper.clone(), limit_ang_z_lower: self.limit_ang_z_lower.clone(), limit_ang_z_upper: self.limit_ang_z_upper.clone(), spring_stiffness_x: self.spring_stiffness_x.clone(), spring_stiffness_y: self.spring_stiffness_y.clone(), spring_stiffness_z: self.spring_stiffness_z.clone(), spring_stiffness_ang_x: self.spring_stiffness_ang_x.clone(), spring_stiffness_ang_y: self.spring_stiffness_ang_y.clone(), spring_stiffness_ang_z: self.spring_stiffness_ang_z.clone(), spring_damping_x: self.spring_damping_x.clone(), spring_damping_y: self.spring_damping_y.clone(), spring_damping_z: self.spring_damping_z.clone(), spring_damping_ang_x: self.spring_damping_ang_x.clone(), spring_damping_ang_y: self.spring_damping_ang_y.clone(), spring_damping_ang_z: self.spring_damping_ang_z.clone(), motor_lin_target_velocity: self.motor_lin_target_velocity.clone(), motor_ang_target_velocity: self.motor_ang_target_velocity.clone(), motor_lin_max_impulse: self.motor_lin_max_impulse.clone(), motor_ang_max_impulse: self.motor_ang_max_impulse.clone(), physics_constraint: self.physics_constraint }
    }
}
impl PartialEq for RigidBodyCon {
    fn eq(&self, other: &Self) -> bool {
        self.ob1 == other.ob1 && self.ob2 == other.ob2 && self.r#type == other.r#type && self.num_solver_iterations == other.num_solver_iterations && self.flag == other.flag && self.breaking_threshold == other.breaking_threshold && self.spring_type == other.spring_type && self._pad == other._pad && self.limit_lin_x_lower == other.limit_lin_x_lower && self.limit_lin_x_upper == other.limit_lin_x_upper && self.limit_lin_y_lower == other.limit_lin_y_lower && self.limit_lin_y_upper == other.limit_lin_y_upper && self.limit_lin_z_lower == other.limit_lin_z_lower && self.limit_lin_z_upper == other.limit_lin_z_upper && self.limit_ang_x_lower == other.limit_ang_x_lower && self.limit_ang_x_upper == other.limit_ang_x_upper && self.limit_ang_y_lower == other.limit_ang_y_lower && self.limit_ang_y_upper == other.limit_ang_y_upper && self.limit_ang_z_lower == other.limit_ang_z_lower && self.limit_ang_z_upper == other.limit_ang_z_upper && self.spring_stiffness_x == other.spring_stiffness_x && self.spring_stiffness_y == other.spring_stiffness_y && self.spring_stiffness_z == other.spring_stiffness_z && self.spring_stiffness_ang_x == other.spring_stiffness_ang_x && self.spring_stiffness_ang_y == other.spring_stiffness_ang_y && self.spring_stiffness_ang_z == other.spring_stiffness_ang_z && self.spring_damping_x == other.spring_damping_x && self.spring_damping_y == other.spring_damping_y && self.spring_damping_z == other.spring_damping_z && self.spring_damping_ang_x == other.spring_damping_ang_x && self.spring_damping_ang_y == other.spring_damping_ang_y && self.spring_damping_ang_z == other.spring_damping_ang_z && self.motor_lin_target_velocity == other.motor_lin_target_velocity && self.motor_ang_target_velocity == other.motor_ang_target_velocity && self.motor_lin_max_impulse == other.motor_lin_max_impulse && self.motor_ang_max_impulse == other.motor_ang_max_impulse && self.physics_constraint == other.physics_constraint
    }
}
