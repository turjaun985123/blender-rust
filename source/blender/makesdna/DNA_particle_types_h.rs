// Rust port of Blender's `source/blender/makesdna/DNA_particle_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_particle_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 793;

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

/// Neighbour type duplicated from `DNA_boid_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBoidMode(pub i16);
#[allow(non_upper_case_globals)]
impl eBoidMode {
    pub const eBoidMode_InAir: Self = Self(0);
    pub const eBoidMode_OnLand: Self = Self(1);
    pub const eBoidMode_Climbing: Self = Self(2);
    pub const eBoidMode_Falling: Self = Self(3);
    pub const eBoidMode_Liftoff: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBoidMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBoidMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBoidMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBoidMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBoidMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBoidMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBoidMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eBoidMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_boid_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BoidData {
    pub health: f32,
    pub acc: [f32; 3],
    pub state_id: i16,
    pub mode: eBoidMode,
}
impl Default for BoidData {
    fn default() -> Self {
        Self {
            health: 0.0,
            acc: Default::default(),
            state_id: 0,
            mode: eBoidMode::eBoidMode_InAir,
        }
    }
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

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct BVHTree {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_boid_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct BoidSettings {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_modifier_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ClothModifierData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_collection_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Collection {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_color_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CurveMapping {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct EffectorCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_force_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct EffectorWeights {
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

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LatticeDeformData {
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

/// Opaque neighbour type (defined in DNA_listBase.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LinkData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_texture_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct MTex {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_mesh_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Mesh {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Object {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PTCacheEdit {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_force_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PartDeflect {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ParticleBatchCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ParticleCacheKey {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ParticleDrawData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ParticleKDTree {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_pointcache_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PointCache {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_particle_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSPH_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSPH_Flag {
    pub const SPH_VISCOELASTIC_SPRINGS: Self = Self(1);
    pub const SPH_CURRENT_REST_LENGTH: Self = Self(2);
    pub const SPH_FAC_REPULSION: Self = Self(4);
    pub const SPH_FAC_DENSITY: Self = Self(8);
    pub const SPH_FAC_RADIUS: Self = Self(16);
    pub const SPH_FAC_VISCOSITY: Self = Self(32);
    pub const SPH_FAC_REST_LENGTH: Self = Self(64);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSPH_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSPH_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSPH_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSPH_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSPH_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSPH_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSPH_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSPH_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSPH_Solver(pub i16);
#[allow(non_upper_case_globals)]
impl eSPH_Solver {
    pub const SPH_SOLVER_DDR: Self = Self(0);
    pub const SPH_SOLVER_CLASSICAL: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSPH_Solver {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSPH_Solver {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSPH_Solver {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSPH_Solver {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSPH_Solver {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSPH_Solver {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSPH_Solver {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSPH_Solver {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleDrawFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleDrawFlag {
    pub const PART_DRAW_VEL: Self = Self(1);
    pub const PART_DRAW_GLOBAL_OB: Self = Self(2);
    pub const PART_DRAW_SIZE: Self = Self(4);
    pub const PART_DRAW_EMITTER: Self = Self(8);
    pub const PART_DRAW_HEALTH: Self = Self(16);
    pub const PART_ABS_PATH_TIME: Self = Self(32);
    pub const PART_DRAW_COUNT_GR: Self = Self(64);
    pub const PART_DRAW_ROTATE_OB: Self = Self(128);
    pub const PART_DRAW_PARENT: Self = Self(256);
    pub const PART_DRAW_NUM: Self = Self(512);
    pub const PART_DRAW_RAND_GR: Self = Self(1024);
    pub const PART_DRAW_REN_ADAPT: Self = Self(2048);
    pub const PART_DRAW_VEL_LENGTH: Self = Self(4096);
    pub const PART_DRAW_MAT_COL: Self = Self(8192);
    pub const PART_DRAW_WHOLE_GR: Self = Self(16384);
    pub const PART_DRAW_REN_STRAND: Self = Self(32768);
    pub const PART_DRAW_NO_SCALE_OB: Self = Self(65536);
    pub const PART_DRAW_GUIDE_HAIRS: Self = Self(131072);
    pub const PART_DRAW_HAIR_GRID: Self = Self(262144);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleDrawFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleDrawFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleDrawFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleDrawFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleDrawFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleDrawFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleDrawFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleDrawFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleType(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleType {
    pub const PART_EMITTER: Self = Self(0);
    pub const PART_HAIR: Self = Self(2);
    pub const PART_FLUID: Self = Self(3);
    pub const PART_FLUID_FLIP: Self = Self(4);
    pub const PART_FLUID_SPRAY: Self = Self(5);
    pub const PART_FLUID_BUBBLE: Self = Self(6);
    pub const PART_FLUID_FOAM: Self = Self(7);
    pub const PART_FLUID_TRACER: Self = Self(8);
    pub const PART_FLUID_SPRAYFOAM: Self = Self(9);
    pub const PART_FLUID_SPRAYBUBBLE: Self = Self(10);
    pub const PART_FLUID_FOAMBUBBLE: Self = Self(11);
    pub const PART_FLUID_SPRAYFOAMBUBBLE: Self = Self(12);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMantaflowParticleType(pub i32);
#[allow(non_upper_case_globals)]
impl eMantaflowParticleType {
    pub const PARTICLE_TYPE_SPRAY: Self = Self(2);
    pub const PARTICLE_TYPE_BUBBLE: Self = Self(4);
    pub const PARTICLE_TYPE_FOAM: Self = Self(8);
    pub const PARTICLE_TYPE_TRACER: Self = Self(16);
    pub const PARTICLE_TYPE_DELETE: Self = Self(1024);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMantaflowParticleType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMantaflowParticleType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMantaflowParticleType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMantaflowParticleType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMantaflowParticleType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMantaflowParticleType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMantaflowParticleType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eMantaflowParticleType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleFlag {
    pub const PART_REACT_STA_END: Self = Self(1);
    pub const PART_REACT_MULTIPLE: Self = Self(2);
    pub const PART_DS_EXPAND: Self = Self(8);
    pub const PART_HAIR_REGROW: Self = Self(16);
    pub const PART_UNBORN: Self = Self(32);
    pub const PART_DIED: Self = Self(64);
    pub const PART_TRAND: Self = Self(128);
    pub const PART_EDISTR: Self = Self(256);
    pub const PART_ROTATIONS: Self = Self(512);
    pub const PART_HAIR_BSPLINE: Self = Self(1024);
    pub const PART_DIE_ON_COL: Self = Self(4096);
    pub const PART_SIZE_DEFL: Self = Self(8192);
    pub const PART_ROT_DYN: Self = Self(16384);
    pub const PART_HIDE_ADVANCED_HAIR: Self = Self(32768);
    pub const PART_SIZEMASS: Self = Self(65536);
    pub const PART_BOIDS_2D: Self = Self(524288);
    pub const PART_SELF_EFFECT: Self = Self(4194304);
    pub const PART_GRID_HEXAGONAL: Self = Self(16777216);
    pub const PART_GRID_INVERT: Self = Self(67108864);
    pub const PART_CHILD_EFFECT: Self = Self(134217728);
    pub const PART_CHILD_LONG_HAIR: Self = Self(268435456);
    pub const PART_CHILD_GUIDE: Self = Self(1073741824);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleFrom(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleFrom {
    pub const PART_FROM_VERT: Self = Self(0);
    pub const PART_FROM_FACE: Self = Self(1);
    pub const PART_FROM_VOLUME: Self = Self(2);
    pub const PART_FROM_CHILD: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleFrom {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleFrom {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleFrom {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleFrom {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleFrom {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleFrom {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleFrom {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleFrom {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleDistribution(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleDistribution {
    pub const PART_DISTR_JIT: Self = Self(0);
    pub const PART_DISTR_RAND: Self = Self(1);
    pub const PART_DISTR_GRID: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleDistribution {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleDistribution {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleDistribution {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleDistribution {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleDistribution {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleDistribution {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleDistribution {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleDistribution {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticlePhysicsType(pub i16);
#[allow(non_upper_case_globals)]
impl eParticlePhysicsType {
    pub const PART_PHYS_NO: Self = Self(0);
    pub const PART_PHYS_NEWTON: Self = Self(1);
    pub const PART_PHYS_KEYED: Self = Self(2);
    pub const PART_PHYS_BOIDS: Self = Self(3);
    pub const PART_PHYS_FLUID: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticlePhysicsType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticlePhysicsType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticlePhysicsType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticlePhysicsType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticlePhysicsType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticlePhysicsType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticlePhysicsType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticlePhysicsType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleKink(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleKink {
    pub const PART_KINK_NO: Self = Self(0);
    pub const PART_KINK_CURL: Self = Self(1);
    pub const PART_KINK_RADIAL: Self = Self(2);
    pub const PART_KINK_WAVE: Self = Self(3);
    pub const PART_KINK_BRAID: Self = Self(4);
    pub const PART_KINK_SPIRAL: Self = Self(5);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleKink {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleKink {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleKink {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleKink {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleKink {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleKink {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleKink {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleKink {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleChildFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleChildFlag {
    pub const PART_CHILD_USE_CLUMP_NOISE: Self = Self(1);
    pub const PART_CHILD_USE_CLUMP_CURVE: Self = Self(2);
    pub const PART_CHILD_USE_ROUGH_CURVE: Self = Self(4);
    pub const PART_CHILD_USE_TWIST_CURVE: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleChildFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleChildFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleChildFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleChildFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleChildFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleChildFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleChildFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleChildFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleShapeFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleShapeFlag {
    pub const PART_SHAPE_CLOSE_TIP: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleShapeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleShapeFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleShapeFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleShapeFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleShapeFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleShapeFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleShapeFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleShapeFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleDrawCol(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleDrawCol {
    pub const PART_DRAW_COL_NONE: Self = Self(0);
    pub const PART_DRAW_COL_MAT: Self = Self(1);
    pub const PART_DRAW_COL_VEL: Self = Self(2);
    pub const PART_DRAW_COL_ACC: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleDrawCol {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleDrawCol {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleDrawCol {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleDrawCol {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleDrawCol {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleDrawCol {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleDrawCol {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleDrawCol {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleTimeFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleTimeFlag {
    pub const PART_TIME_AUTOSF: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleTimeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleTimeFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleTimeFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleTimeFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleTimeFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleTimeFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleTimeFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleTimeFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleDrawAs(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleDrawAs {
    pub const PART_DRAW_NOT: Self = Self(0);
    pub const PART_DRAW_DOT: Self = Self(1);
    pub const PART_DRAW_HALO: Self = Self(1);
    pub const PART_DRAW_CIRC: Self = Self(2);
    pub const PART_DRAW_CROSS: Self = Self(3);
    pub const PART_DRAW_AXIS: Self = Self(4);
    pub const PART_DRAW_LINE: Self = Self(5);
    pub const PART_DRAW_PATH: Self = Self(6);
    pub const PART_DRAW_OB: Self = Self(7);
    pub const PART_DRAW_GR: Self = Self(8);
    pub const PART_DRAW_BB: Self = Self(9);
    pub const PART_DRAW_REND: Self = Self(10);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleDrawAs {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleDrawAs {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleDrawAs {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleDrawAs {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleDrawAs {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleDrawAs {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleDrawAs {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleDrawAs {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleIntegrator(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleIntegrator {
    pub const PART_INT_EULER: Self = Self(0);
    pub const PART_INT_MIDPOINT: Self = Self(1);
    pub const PART_INT_RK4: Self = Self(2);
    pub const PART_INT_VERLET: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleIntegrator {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleIntegrator {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleIntegrator {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleIntegrator {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleIntegrator {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleIntegrator {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleIntegrator {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleIntegrator {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleRotationMode(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleRotationMode {
    pub const PART_ROT_NOR: Self = Self(1);
    pub const PART_ROT_VEL: Self = Self(2);
    pub const PART_ROT_GLOB_X: Self = Self(3);
    pub const PART_ROT_GLOB_Y: Self = Self(4);
    pub const PART_ROT_GLOB_Z: Self = Self(5);
    pub const PART_ROT_OB_X: Self = Self(6);
    pub const PART_ROT_OB_Y: Self = Self(7);
    pub const PART_ROT_OB_Z: Self = Self(8);
    pub const PART_ROT_NOR_TAN: Self = Self(9);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleRotationMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleRotationMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleRotationMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleRotationMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleRotationMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleRotationMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleRotationMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleRotationMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleAngularVelocityMode(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleAngularVelocityMode {
    pub const PART_AVE_VELOCITY: Self = Self(1);
    pub const PART_AVE_RAND: Self = Self(2);
    pub const PART_AVE_HORIZONTAL: Self = Self(3);
    pub const PART_AVE_VERTICAL: Self = Self(4);
    pub const PART_AVE_GLOBAL_X: Self = Self(5);
    pub const PART_AVE_GLOBAL_Y: Self = Self(6);
    pub const PART_AVE_GLOBAL_Z: Self = Self(7);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleAngularVelocityMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleAngularVelocityMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleAngularVelocityMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleAngularVelocityMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleAngularVelocityMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleAngularVelocityMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleAngularVelocityMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleAngularVelocityMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleReactEvent(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleReactEvent {
    pub const PART_EVENT_DEATH: Self = Self(0);
    pub const PART_EVENT_COLLIDE: Self = Self(1);
    pub const PART_EVENT_NEAR: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleReactEvent {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleReactEvent {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleReactEvent {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleReactEvent {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleReactEvent {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleReactEvent {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleReactEvent {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleReactEvent {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleChildType(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleChildType {
    pub const PART_CHILD_PARTICLES: Self = Self(1);
    pub const PART_CHILD_FACES: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleChildType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleChildType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleChildType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleChildType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleChildType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleChildType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleChildType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleChildType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleSystem_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleSystem_Flag {
    pub const PSYS_CURRENT: Self = Self(1);
    pub const PSYS_GLOBAL_HAIR: Self = Self(2);
    pub const PSYS_HAIR_DYNAMICS: Self = Self(4);
    pub const PSYS_KEYED_TIMING: Self = Self(8);
    pub const PSYS_HAIR_UPDATED: Self = Self(32);
    pub const PSYS_DELETE: Self = Self(256);
    pub const PSYS_HAIR_DONE: Self = Self(512);
    pub const PSYS_KEYED: Self = Self(1024);
    pub const PSYS_EDITED: Self = Self(2048);
    pub const PSYS_DISABLED: Self = Self(8192);
    pub const PSYS_OB_ANIM_RESTORE: Self = Self(16384);
    pub const PSYS_SHARED_CACHES: Self = Self(32768);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleSystem_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleSystem_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleSystem_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleSystem_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleSystem_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleSystem_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleSystem_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleSystem_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticle_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticle_Flag {
    pub const PARS_UNEXIST: Self = Self(1);
    pub const PARS_NO_DISP: Self = Self(2);
    pub const PARS_REKEY: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticle_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticle_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticle_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticle_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticle_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticle_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticle_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticle_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticle_AliveState(pub i16);
#[allow(non_upper_case_globals)]
impl eParticle_AliveState {
    pub const PARS_KILLED: Self = Self(0);
    pub const PARS_DEAD: Self = Self(1);
    pub const PARS_UNBORN: Self = Self(2);
    pub const PARS_ALIVE: Self = Self(3);
    pub const PARS_DYING: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticle_AliveState {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticle_AliveState {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticle_AliveState {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticle_AliveState {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticle_AliveState {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticle_AliveState {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticle_AliveState {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticle_AliveState {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleDupliWeight_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleDupliWeight_Flag {
    pub const PART_DUPLIW_CURRENT: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleDupliWeight_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleDupliWeight_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleDupliWeight_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleDupliWeight_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleDupliWeight_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleDupliWeight_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleDupliWeight_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleDupliWeight_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleSystem_Vgroup(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleSystem_Vgroup {
    pub const PSYS_VG_DENSITY: Self = Self(0);
    pub const PSYS_VG_VEL: Self = Self(1);
    pub const PSYS_VG_LENGTH: Self = Self(2);
    pub const PSYS_VG_CLUMP: Self = Self(3);
    pub const PSYS_VG_KINK: Self = Self(4);
    pub const PSYS_VG_ROUGH1: Self = Self(5);
    pub const PSYS_VG_ROUGH2: Self = Self(6);
    pub const PSYS_VG_ROUGHE: Self = Self(7);
    pub const PSYS_VG_SIZE: Self = Self(8);
    pub const PSYS_VG_TAN: Self = Self(9);
    pub const PSYS_VG_ROT: Self = Self(10);
    pub const PSYS_VG_EFFECTOR: Self = Self(11);
    pub const PSYS_VG_TWIST: Self = Self(12);
    pub const PSYS_TOT_VG: Self = Self(13);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleSystem_Vgroup {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleSystem_Vgroup {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleSystem_Vgroup {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleSystem_Vgroup {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleSystem_Vgroup {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleSystem_Vgroup {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleSystem_Vgroup {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleSystem_Vgroup {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleTarget_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleTarget_Flag {
    pub const PTARGET_CURRENT: Self = Self(1);
    pub const PTARGET_VALID: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleTarget_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleTarget_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleTarget_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleTarget_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleTarget_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleTarget_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleTarget_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleTarget_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleTarget_Mode(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleTarget_Mode {
    pub const PTARGET_MODE_NEUTRAL: Self = Self(0);
    pub const PTARGET_MODE_FRIEND: Self = Self(1);
    pub const PTARGET_MODE_ENEMY: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleTarget_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleTarget_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleTarget_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleTarget_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleTarget_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleTarget_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleTarget_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleTarget_Mode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleTextureInfluence(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleTextureInfluence {
    pub const PAMAP_TIME: Self = Self(1);
    pub const PAMAP_LIFE: Self = Self(2);
    pub const PAMAP_DENS: Self = Self(4);
    pub const PAMAP_SIZE: Self = Self(8);
    pub const PAMAP_INIT: Self = Self(15);
    pub const PAMAP_IVEL: Self = Self(32);
    pub const PAMAP_FIELD: Self = Self(64);
    pub const PAMAP_GRAVITY: Self = Self(1024);
    pub const PAMAP_DAMP: Self = Self(2048);
    pub const PAMAP_PHYSICS: Self = Self(3136);
    pub const PAMAP_CLUMP: Self = Self(128);
    pub const PAMAP_KINK_FREQ: Self = Self(256);
    pub const PAMAP_KINK_AMP: Self = Self(4096);
    pub const PAMAP_ROUGH: Self = Self(512);
    pub const PAMAP_LENGTH: Self = Self(16);
    pub const PAMAP_TWIST: Self = Self(8192);
    pub const PAMAP_CHILD: Self = Self(13200);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleTextureInfluence {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleTextureInfluence {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleTextureInfluence {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleTextureInfluence {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleTextureInfluence {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleTextureInfluence {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleTextureInfluence {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleTextureInfluence {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct HairKey {
    pub co: [f32; 3],
    pub time: f32,
    pub weight: f32,
    pub editflag: i16,
    pub _pad: [i8; 2],
    pub world_co: [f32; 3],
}
impl Default for HairKey {
    fn default() -> Self {
        Self {
            co: Default::default(),
            time: Default::default(),
            weight: Default::default(),
            editflag: Default::default(),
            _pad: Default::default(),
            world_co: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleKey {
    pub co: [f32; 3],
    pub vel: [f32; 3],
    pub rot: [f32; 4],
    pub ave: [f32; 3],
    pub time: f32,
}
impl Default for ParticleKey {
    fn default() -> Self {
        Self {
            co: Default::default(),
            vel: Default::default(),
            rot: Default::default(),
            ave: Default::default(),
            time: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BoidParticle {
    pub ground: *mut Object,
    pub data: BoidData,
    pub gravity: [f32; 3],
    pub wander: [f32; 3],
    pub _pad0: [i8; 4],
}
impl Default for BoidParticle {
    fn default() -> Self {
        Self {
            ground: core::ptr::null_mut(),
            data: Default::default(),
            gravity: Default::default(),
            wander: Default::default(),
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleSpring {
    pub rest_length: f32,
    pub particle_index: [u32; 2],
    pub delete_flag: u32,
}
impl Default for ParticleSpring {
    fn default() -> Self {
        Self {
            rest_length: Default::default(),
            particle_index: Default::default(),
            delete_flag: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ChildParticle {
    pub num: i32,
    pub parent: i32,
    pub pa: [i32; 4],
    pub w: [f32; 4],
    pub fuv: [f32; 4],
    pub foffset: f32,
    pub _pad0: [i8; 4],
}
impl Default for ChildParticle {
    fn default() -> Self {
        Self {
            num: Default::default(),
            parent: Default::default(),
            pa: Default::default(),
            w: Default::default(),
            fuv: Default::default(),
            foffset: Default::default(),
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleTarget {
    pub next: *mut ParticleTarget,
    pub prev: *mut ParticleTarget,
    pub ob: *mut Object,
    pub psys: i32,
    pub flag: eParticleTarget_Flag,
    pub mode: eParticleTarget_Mode,
    pub time: f32,
    pub duration: f32,
}
impl Default for ParticleTarget {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            ob: core::ptr::null_mut(),
            psys: 0,
            flag: Default::default(),
            mode: Default::default(),
            time: 0.0,
            duration: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleDupliWeight {
    pub next: *mut ParticleDupliWeight,
    pub prev: *mut ParticleDupliWeight,
    pub ob: *mut Object,
    pub count: i16,
    pub flag: eParticleDupliWeight_Flag,
    pub index: i16,
    pub _pad0: [i8; 2],
}
impl Default for ParticleDupliWeight {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            ob: core::ptr::null_mut(),
            count: 0,
            flag: Default::default(),
            index: 0,
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleData {
    pub state: ParticleKey,
    pub prev_state: ParticleKey,
    pub hair: *mut HairKey,
    pub keys: *mut ParticleKey,
    pub boid: *mut BoidParticle,
    pub totkey: i32,
    pub time: f32,
    pub lifetime: f32,
    pub dietime: f32,
    pub num: i32,
    pub num_dmcache: i32,
    pub fuv: [f32; 4],
    pub foffset: f32,
    pub size: f32,
    pub sphdensity: f32,
    pub _pad: [i8; 4],
    pub hair_index: i32,
    pub flag: eParticle_Flag,
    pub alive: eParticle_AliveState,
}
impl Default for ParticleData {
    fn default() -> Self {
        Self {
            state: Default::default(),
            prev_state: Default::default(),
            hair: core::ptr::null_mut(),
            keys: core::ptr::null_mut(),
            boid: core::ptr::null_mut(),
            totkey: 0,
            time: 0.0,
            lifetime: 0.0,
            dietime: 0.0,
            num: 0,
            num_dmcache: 0,
            fuv: Default::default(),
            foffset: 0.0,
            size: 0.0,
            sphdensity: 0.0,
            _pad: Default::default(),
            hair_index: 0,
            flag: Default::default(),
            alive: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SPHFluidSettings {
    pub radius: f32,
    pub spring_k: f32,
    pub rest_length: f32,
    pub plasticity_constant: f32,
    pub yield_ratio: f32,
    pub plasticity_balance: f32,
    pub yield_balance: f32,
    pub viscosity_omega: f32,
    pub viscosity_beta: f32,
    pub stiffness_k: f32,
    pub stiffness_knear: f32,
    pub rest_density: f32,
    pub buoyancy: f32,
    pub flag: eSPH_Flag,
    pub spring_frames: i32,
    pub solver: eSPH_Solver,
    pub _pad: [i8; 6],
}
impl Default for SPHFluidSettings {
    fn default() -> Self {
        Self {
            radius: 0.0,
            spring_k: 0.0,
            rest_length: 0.0,
            plasticity_constant: 0.0,
            yield_ratio: 0.0,
            plasticity_balance: 0.0,
            yield_balance: 0.0,
            viscosity_omega: 0.0,
            viscosity_beta: 0.0,
            stiffness_k: 0.0,
            stiffness_knear: 0.0,
            rest_density: 0.0,
            buoyancy: 0.0,
            flag: Default::default(),
            spring_frames: 0,
            solver: Default::default(),
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleSettings {
    pub id: ID,
    pub adt: *mut AnimData,
    pub boids: *mut BoidSettings,
    pub fluid: *mut SPHFluidSettings,
    pub effector_weights: *mut EffectorWeights,
    pub collision_group: *mut Collection,
    pub flag: eParticleFlag,
    pub _pad1: [i8; 4],
    pub r#type: eParticleType,
    pub from: eParticleFrom,
    pub distr: eParticleDistribution,
    pub texact: i16,
    pub phystype: eParticlePhysicsType,
    pub rotmode: eParticleRotationMode,
    pub avemode: eParticleAngularVelocityMode,
    pub reactevent: eParticleReactEvent,
    pub draw: eParticleDrawFlag,
    pub draw_size: f32,
    pub draw_as: eParticleDrawAs,
    pub childtype: eParticleChildType,
    pub _pad2: [i8; 4],
    pub ren_as: eParticleDrawAs,
    pub subframes: i16,
    pub draw_col: eParticleDrawCol,
    pub draw_step: i16,
    pub ren_step: i16,
    pub hair_step: i16,
    pub keys_step: i16,
    pub adapt_angle: i16,
    pub adapt_pix: i16,
    pub disp: i16,
    pub omat: i16,
    pub interpolation: i16,
    pub integrator: eParticleIntegrator,
    pub rotfrom: i16,
    pub kink: eParticleKink,
    pub kink_axis: i16,
    pub bb_align: i16,
    pub bb_uv_split: i16,
    pub bb_anim: i16,
    pub bb_split_offset: i16,
    pub bb_tilt: f32,
    pub bb_rand_tilt: f32,
    pub bb_offset: [f32; 2],
    pub bb_size: [f32; 2],
    pub bb_vel_head: f32,
    pub bb_vel_tail: f32,
    pub color_vec_max: f32,
    pub sta: f32,
    pub end: f32,
    pub lifetime: f32,
    pub randlife: f32,
    pub timetweak: f32,
    pub courant_target: f32,
    pub jitfac: f32,
    pub eff_hair: f32,
    pub grid_rand: f32,
    pub ps_offset: [f32; 1],
    pub totpart: i32,
    pub userjit: i32,
    pub grid_res: i32,
    pub effector_amount: i32,
    pub time_flag: eParticleTimeFlag,
    pub _pad0: [i8; 6],
    pub normfac: f32,
    pub obfac: f32,
    pub randfac: f32,
    pub partfac: f32,
    pub tanfac: f32,
    pub tanphase: f32,
    pub reactfac: f32,
    pub ob_vel: [f32; 3],
    pub avefac: f32,
    pub phasefac: f32,
    pub randrotfac: f32,
    pub randphasefac: f32,
    pub mass: f32,
    pub size: f32,
    pub randsize: f32,
    pub acc: [f32; 3],
    pub dragfac: f32,
    pub brownfac: f32,
    pub dampfac: f32,
    pub randlength: f32,
    pub child_flag: eParticleChildFlag,
    pub _pad3: [i8; 4],
    pub child_percent: i32,
    pub child_render_percent: i32,
    pub parents: f32,
    pub childsize: f32,
    pub childrandsize: f32,
    pub childrad: f32,
    pub childflat: f32,
    pub clumpfac: f32,
    pub clumppow: f32,
    pub kink_amp: f32,
    pub kink_freq: f32,
    pub kink_shape: f32,
    pub kink_flat: f32,
    pub kink_amp_clump: f32,
    pub kink_extra_steps: i32,
    pub _pad4: [i8; 4],
    pub kink_axis_random: f32,
    pub kink_amp_random: f32,
    pub rough1: f32,
    pub rough1_size: f32,
    pub rough2: f32,
    pub rough2_size: f32,
    pub rough2_thres: f32,
    pub rough_end: f32,
    pub rough_end_shape: f32,
    pub clength: f32,
    pub clength_thres: f32,
    pub parting_fac: f32,
    pub parting_min: f32,
    pub parting_max: f32,
    pub branch_thres: f32,
    pub draw_line: [f32; 2],
    pub path_start: f32,
    pub path_end: f32,
    pub trail_count: i32,
    pub keyed_loops: i32,
    pub clumpcurve: *mut CurveMapping,
    pub roughcurve: *mut CurveMapping,
    pub clump_noise_size: f32,
    pub bending_random: f32,
    pub mtex: [*mut MTex; 18],
    pub instance_collection: *mut Collection,
    pub instance_weights: ListBaseT<ParticleDupliWeight>,
    pub force_group: *mut Collection,
    pub instance_object: *mut Object,
    pub bb_ob: *mut Object,
    pub pd: *mut PartDeflect,
    pub pd2: *mut PartDeflect,
    pub use_modifier_stack: i16,
    pub _pad5: [i8; 2],
    pub shape_flag: eParticleShapeFlag,
    pub _pad6: [i8; 2],
    pub twist: f32,
    pub _pad8: [i8; 4],
    pub shape: f32,
    pub rad_root: f32,
    pub rad_tip: f32,
    pub rad_scale: f32,
    pub twistcurve: *mut CurveMapping,
}
impl ParticleSettings {
    pub const id_type: ID_Type = ID_Type::ID_PA;
}
impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            boids: core::ptr::null_mut(),
            fluid: core::ptr::null_mut(),
            effector_weights: core::ptr::null_mut(),
            collision_group: core::ptr::null_mut(),
            flag: eParticleFlag::PART_EDISTR | eParticleFlag::PART_TRAND | eParticleFlag::PART_HIDE_ADVANCED_HAIR,
            _pad1: Default::default(),
            r#type: eParticleType::PART_EMITTER,
            from: eParticleFrom::PART_FROM_FACE,
            distr: eParticleDistribution::PART_DISTR_JIT,
            texact: 0,
            phystype: eParticlePhysicsType::PART_PHYS_NEWTON,
            rotmode: eParticleRotationMode::PART_ROT_VEL,
            avemode: eParticleAngularVelocityMode::PART_AVE_VELOCITY,
            reactevent: eParticleReactEvent::PART_EVENT_DEATH,
            draw: Default::default(),
            draw_size: 0.1,
            draw_as: eParticleDrawAs::PART_DRAW_REND,
            childtype: Default::default(),
            _pad2: Default::default(),
            ren_as: eParticleDrawAs::PART_DRAW_HALO,
            subframes: 0,
            draw_col: eParticleDrawCol::PART_DRAW_COL_MAT,
            draw_step: 2,
            ren_step: 3,
            hair_step: 5,
            keys_step: 5,
            adapt_angle: 5,
            adapt_pix: 3,
            disp: 100,
            omat: 1,
            interpolation: 0,
            integrator: eParticleIntegrator::PART_INT_MIDPOINT,
            rotfrom: 0,
            kink: eParticleKink::PART_KINK_NO,
            kink_axis: 2,
            bb_align: 0,
            bb_uv_split: 1,
            bb_anim: 0,
            bb_split_offset: 0,
            bb_tilt: 0.0,
            bb_rand_tilt: 0.0,
            bb_offset: Default::default(),
            bb_size: [1.0, 1.0],
            bb_vel_head: 0.0,
            bb_vel_tail: 0.0,
            color_vec_max: 1.0,
            sta: 1.0,
            end: 200.0,
            lifetime: 50.0,
            randlife: 0.0,
            timetweak: 1.0,
            courant_target: 0.2,
            jitfac: 1.0,
            eff_hair: 0.0,
            grid_rand: 0.0,
            ps_offset: Default::default(),
            totpart: 1000,
            userjit: 0,
            grid_res: 10,
            effector_amount: 0,
            time_flag: Default::default(),
            _pad0: Default::default(),
            normfac: 1.0,
            obfac: 0.0,
            randfac: 0.0,
            partfac: 0.0,
            tanfac: 0.0,
            tanphase: 0.0,
            reactfac: 0.0,
            ob_vel: Default::default(),
            avefac: 0.0,
            phasefac: 0.0,
            randrotfac: 0.0,
            randphasefac: 0.0,
            mass: 1.0,
            size: 0.05,
            randsize: 0.0,
            acc: Default::default(),
            dragfac: 0.0,
            brownfac: 0.0,
            dampfac: 0.0,
            randlength: 0.0,
            child_flag: Default::default(),
            _pad3: Default::default(),
            child_percent: 10,
            child_render_percent: 100,
            parents: 0.0,
            childsize: 1.0,
            childrandsize: 0.0,
            childrad: 0.2,
            childflat: 0.0,
            clumpfac: 0.0,
            clumppow: 0.0,
            kink_amp: 0.2,
            kink_freq: 2.0,
            kink_shape: 0.0,
            kink_flat: 0.0,
            kink_amp_clump: 1.0,
            kink_extra_steps: 4,
            _pad4: Default::default(),
            kink_axis_random: 0.0,
            kink_amp_random: 0.0,
            rough1: 0.0,
            rough1_size: 1.0,
            rough2: 0.0,
            rough2_size: 1.0,
            rough2_thres: 0.0,
            rough_end: 0.0,
            rough_end_shape: 1.0,
            clength: 1.0,
            clength_thres: 0.0,
            parting_fac: 0.0,
            parting_min: 0.0,
            parting_max: 0.0,
            branch_thres: 0.0,
            draw_line: [0.5, 0.0],
            path_start: 0.0,
            path_end: 1.0,
            trail_count: 0,
            keyed_loops: 1,
            clumpcurve: core::ptr::null_mut(),
            roughcurve: core::ptr::null_mut(),
            clump_noise_size: 1.0,
            bending_random: 0.0,
            mtex: Default::default(),
            instance_collection: core::ptr::null_mut(),
            instance_weights: ListBaseT::EMPTY,
            force_group: core::ptr::null_mut(),
            instance_object: core::ptr::null_mut(),
            bb_ob: core::ptr::null_mut(),
            pd: core::ptr::null_mut(),
            pd2: core::ptr::null_mut(),
            use_modifier_stack: 0,
            _pad5: Default::default(),
            shape_flag: eParticleShapeFlag::PART_SHAPE_CLOSE_TIP,
            _pad6: Default::default(),
            twist: 0.0,
            _pad8: Default::default(),
            shape: 0.0,
            rad_root: 1.0,
            rad_tip: 0.0,
            rad_scale: 0.01,
            twistcurve: core::ptr::null_mut(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleSystem {
    pub next: *mut ParticleSystem,
    pub prev: *mut ParticleSystem,
    pub part: *mut ParticleSettings,
    pub particles: *mut ParticleData,
    pub child: *mut ChildParticle,
    pub edit: *mut PTCacheEdit,
    pub free_edit: Option<extern "C" fn(*mut PTCacheEdit) -> ()>,
    pub pathcache: *mut *mut ParticleCacheKey,
    pub childcache: *mut *mut ParticleCacheKey,
    pub pathcachebufs: ListBaseT<LinkData>,
    pub childcachebufs: ListBaseT<LinkData>,
    pub clmd: *mut ClothModifierData,
    pub hair_in_mesh: *mut Mesh,
    pub hair_out_mesh: *mut Mesh,
    pub target_ob: *mut Object,
    pub lattice_deform_data: *mut LatticeDeformData,
    pub parent: *mut Object,
    pub targets: ListBaseT<ParticleTarget>,
    pub name: [i8; 64],
    pub imat: [[f32; 4]; 4],
    pub cfra: f32,
    pub tree_frame: f32,
    pub bvhtree_frame: f32,
    pub seed: i32,
    pub child_seed: i32,
    pub flag: eParticleSystem_Flag,
    pub totpart: i32,
    pub totunexist: i32,
    pub totchild: i32,
    pub totcached: i32,
    pub totchildcache: i32,
    pub recalc: i32,
    pub target_psys: i16,
    pub totkeyed: i16,
    pub bakespace: i16,
    pub _pad1: [i8; 6],
    pub bb_uvname: [[i8; 68]; 3],
    pub _pad2: [i8; 4],
    pub vgroup: [i16; 13],
    pub vg_neg: i16,
    pub rt3: i16,
    pub _pad3: [i8; 6],
    pub pointcache: *mut PointCache,
    pub ptcaches: ListBaseT<PointCache>,
    pub effectors: *mut ListBaseT<EffectorCache>,
    pub fluid_springs: *mut ParticleSpring,
    pub tot_fluidsprings: i32,
    pub alloc_fluidsprings: i32,
    pub tree: *mut ParticleKDTree,
    pub bvhtree: *mut BVHTree,
    pub pdd: *mut ParticleDrawData,
    pub dt_frac: f32,
    pub lattice_strength: f32,
    pub batch_cache: *mut ParticleBatchCache,
    pub orig_psys: *mut ParticleSystem,
}
impl ParticleSystem {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for ParticleSystem {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            part: core::ptr::null_mut(),
            particles: core::ptr::null_mut(),
            child: core::ptr::null_mut(),
            edit: core::ptr::null_mut(),
            free_edit: core::ptr::null_mut(),
            pathcache: core::ptr::null_mut(),
            childcache: core::ptr::null_mut(),
            pathcachebufs: Default::default(),
            childcachebufs: Default::default(),
            clmd: core::ptr::null_mut(),
            hair_in_mesh: core::ptr::null_mut(),
            hair_out_mesh: core::ptr::null_mut(),
            target_ob: core::ptr::null_mut(),
            lattice_deform_data: core::ptr::null_mut(),
            parent: core::ptr::null_mut(),
            targets: ListBaseT::EMPTY,
            name: [0; 64],
            imat: Default::default(),
            cfra: 0.0,
            tree_frame: 0.0,
            bvhtree_frame: 0.0,
            seed: 0,
            child_seed: 0,
            flag: Default::default(),
            totpart: 0,
            totunexist: 0,
            totchild: 0,
            totcached: 0,
            totchildcache: 0,
            recalc: 0,
            target_psys: 0,
            totkeyed: 0,
            bakespace: 0,
            _pad1: Default::default(),
            bb_uvname: core::array::from_fn(|_| Default::default()),
            _pad2: Default::default(),
            vgroup: Default::default(),
            vg_neg: 0,
            rt3: 0,
            _pad3: Default::default(),
            pointcache: core::ptr::null_mut(),
            ptcaches: ListBaseT::EMPTY,
            effectors: core::ptr::null_mut(),
            fluid_springs: core::ptr::null_mut(),
            tot_fluidsprings: 0,
            alloc_fluidsprings: 0,
            tree: core::ptr::null_mut(),
            bvhtree: core::ptr::null_mut(),
            pdd: core::ptr::null_mut(),
            dt_frac: 0.0,
            lattice_strength: 0.0,
            batch_cache: core::ptr::null_mut(),
            orig_psys: core::ptr::null_mut(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eSPH_Flag::SPH_VISCOELASTIC_SPRINGS.0, 1);
        assert_eq!(eSPH_Flag::SPH_FAC_REST_LENGTH.0, 64);
        assert_eq!(core::mem::size_of::<eSPH_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSPH_Solver::SPH_SOLVER_DDR.0, 0);
        assert_eq!(eSPH_Solver::SPH_SOLVER_CLASSICAL.0, 1);
        assert_eq!(core::mem::size_of::<eSPH_Solver>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleDrawFlag::PART_DRAW_VEL.0, 1);
        assert_eq!(eParticleDrawFlag::PART_DRAW_HAIR_GRID.0, 262144);
        assert_eq!(core::mem::size_of::<eParticleDrawFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleType::PART_EMITTER.0, 0);
        assert_eq!(eParticleType::PART_FLUID_SPRAYFOAMBUBBLE.0, 12);
        assert_eq!(core::mem::size_of::<eParticleType>(), core::mem::size_of::<i16>());
        assert_eq!(eMantaflowParticleType::PARTICLE_TYPE_SPRAY.0, 2);
        assert_eq!(eMantaflowParticleType::PARTICLE_TYPE_DELETE.0, 1024);
        assert_eq!(core::mem::size_of::<eMantaflowParticleType>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleFlag::PART_REACT_STA_END.0, 1);
        assert_eq!(eParticleFlag::PART_CHILD_GUIDE.0, 1073741824);
        assert_eq!(core::mem::size_of::<eParticleFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleFrom::PART_FROM_VERT.0, 0);
        assert_eq!(eParticleFrom::PART_FROM_CHILD.0, 4);
        assert_eq!(core::mem::size_of::<eParticleFrom>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleDistribution::PART_DISTR_JIT.0, 0);
        assert_eq!(eParticleDistribution::PART_DISTR_GRID.0, 2);
        assert_eq!(core::mem::size_of::<eParticleDistribution>(), core::mem::size_of::<i16>());
        assert_eq!(eParticlePhysicsType::PART_PHYS_NO.0, 0);
        assert_eq!(eParticlePhysicsType::PART_PHYS_FLUID.0, 4);
        assert_eq!(core::mem::size_of::<eParticlePhysicsType>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleKink::PART_KINK_NO.0, 0);
        assert_eq!(eParticleKink::PART_KINK_SPIRAL.0, 5);
        assert_eq!(core::mem::size_of::<eParticleKink>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleChildFlag::PART_CHILD_USE_CLUMP_NOISE.0, 1);
        assert_eq!(eParticleChildFlag::PART_CHILD_USE_TWIST_CURVE.0, 8);
        assert_eq!(core::mem::size_of::<eParticleChildFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleShapeFlag::PART_SHAPE_CLOSE_TIP.0, 1);
        assert_eq!(core::mem::size_of::<eParticleShapeFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleDrawCol::PART_DRAW_COL_NONE.0, 0);
        assert_eq!(eParticleDrawCol::PART_DRAW_COL_ACC.0, 3);
        assert_eq!(core::mem::size_of::<eParticleDrawCol>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleTimeFlag::PART_TIME_AUTOSF.0, 1);
        assert_eq!(core::mem::size_of::<eParticleTimeFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleDrawAs::PART_DRAW_NOT.0, 0);
        assert_eq!(eParticleDrawAs::PART_DRAW_REND.0, 10);
        assert_eq!(core::mem::size_of::<eParticleDrawAs>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleIntegrator::PART_INT_EULER.0, 0);
        assert_eq!(eParticleIntegrator::PART_INT_VERLET.0, 3);
        assert_eq!(core::mem::size_of::<eParticleIntegrator>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleRotationMode::PART_ROT_NOR.0, 1);
        assert_eq!(eParticleRotationMode::PART_ROT_NOR_TAN.0, 9);
        assert_eq!(core::mem::size_of::<eParticleRotationMode>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleAngularVelocityMode::PART_AVE_VELOCITY.0, 1);
        assert_eq!(eParticleAngularVelocityMode::PART_AVE_GLOBAL_Z.0, 7);
        assert_eq!(core::mem::size_of::<eParticleAngularVelocityMode>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleReactEvent::PART_EVENT_DEATH.0, 0);
        assert_eq!(eParticleReactEvent::PART_EVENT_NEAR.0, 2);
        assert_eq!(core::mem::size_of::<eParticleReactEvent>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleChildType::PART_CHILD_PARTICLES.0, 1);
        assert_eq!(eParticleChildType::PART_CHILD_FACES.0, 2);
        assert_eq!(core::mem::size_of::<eParticleChildType>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleSystem_Flag::PSYS_CURRENT.0, 1);
        assert_eq!(eParticleSystem_Flag::PSYS_SHARED_CACHES.0, 32768);
        assert_eq!(core::mem::size_of::<eParticleSystem_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eParticle_Flag::PARS_UNEXIST.0, 1);
        assert_eq!(eParticle_Flag::PARS_REKEY.0, 8);
        assert_eq!(core::mem::size_of::<eParticle_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticle_AliveState::PARS_KILLED.0, 0);
        assert_eq!(eParticle_AliveState::PARS_DYING.0, 4);
        assert_eq!(core::mem::size_of::<eParticle_AliveState>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleDupliWeight_Flag::PART_DUPLIW_CURRENT.0, 1);
        assert_eq!(core::mem::size_of::<eParticleDupliWeight_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleSystem_Vgroup::PSYS_VG_DENSITY.0, 0);
        assert_eq!(eParticleSystem_Vgroup::PSYS_TOT_VG.0, 13);
        assert_eq!(core::mem::size_of::<eParticleSystem_Vgroup>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleTarget_Flag::PTARGET_CURRENT.0, 1);
        assert_eq!(eParticleTarget_Flag::PTARGET_VALID.0, 2);
        assert_eq!(core::mem::size_of::<eParticleTarget_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleTarget_Mode::PTARGET_MODE_NEUTRAL.0, 0);
        assert_eq!(eParticleTarget_Mode::PTARGET_MODE_ENEMY.0, 2);
        assert_eq!(core::mem::size_of::<eParticleTarget_Mode>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleTextureInfluence::PAMAP_TIME.0, 1);
        assert_eq!(eParticleTextureInfluence::PAMAP_CHILD.0, 13200);
        assert_eq!(core::mem::size_of::<eParticleTextureInfluence>(), core::mem::size_of::<i32>());
        let _ = HairKey::default();
        let _ = ParticleKey::default();
        let _ = BoidParticle::default();
        let _ = ParticleSpring::default();
        let _ = ChildParticle::default();
        let _ = ParticleTarget::default();
        let _ = ParticleDupliWeight::default();
        let _ = ParticleData::default();
        let _ = SPHFluidSettings::default();
        let _ = ParticleSettings::default();
        assert_eq!(ParticleSettings::default().flag, eParticleFlag::PART_EDISTR | eParticleFlag::PART_TRAND | eParticleFlag::PART_HIDE_ADVANCED_HAIR);
        assert_eq!(ParticleSettings::default().r#type, eParticleType::PART_EMITTER);
        let _ = ParticleSystem::default();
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
