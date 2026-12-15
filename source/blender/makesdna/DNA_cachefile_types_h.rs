// Rust port of `source/blender/makesdna/DNA_cachefile_types.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_cachefile_types.h";
pub const ORIGINAL_LINES: usize = 122;
pub const STATUS: &str = "written";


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
pub struct CacheArchiveHandle { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CacheReader { pub _opaque: [u8; 0] }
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

pub type CacheFileHandleReaderSet = std::collections::HashSet<*mut *mut CacheReader>;

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCacheFileType {
    CACHEFILE_TYPE_ALEMBIC = 1,
    CACHEFILE_TYPE_USD = 2,
    CACHE_FILE_TYPE_INVALID = 0,
}
impl Default for eCacheFileType { fn default() -> Self { Self::CACHE_FILE_TYPE_INVALID } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCacheFile_Flag(pub i16);
impl eCacheFile_Flag {
    pub const CACHEFILE_DS_EXPAND: Self = Self(1);
    pub const CACHEFILE_UNUSED_0: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCacheFile_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCacheFile_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCacheFile_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCacheFile_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCacheFile_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCacheFile_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCacheFileLayer_Flag(pub i32);
impl eCacheFileLayer_Flag {
    pub const CACHEFILE_LAYER_HIDDEN: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCacheFileLayer_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCacheFileLayer_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCacheFileLayer_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCacheFileLayer_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCacheFileLayer_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCacheFileLayer_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCacheFile_VelocityUnit {
    CACHEFILE_VELOCITY_UNIT_FRAME = 0,
    CACHEFILE_VELOCITY_UNIT_SECOND = 1,
}
impl Default for eCacheFile_VelocityUnit { fn default() -> Self { Self::CACHEFILE_VELOCITY_UNIT_FRAME } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CacheObjectPath {
    pub next: Option<Box<CacheObjectPath>>,
    pub prev: Option<Box<CacheObjectPath>>,
    pub path: [u8; 4096],
}
impl Default for CacheObjectPath {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            path: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CacheFileLayer {
    pub next: Option<Box<CacheFileLayer>>,
    pub prev: Option<Box<CacheFileLayer>>,
    pub filepath: [u8; 1024],
    pub flag: eCacheFileLayer_Flag,
    pub _pad: i32,
}
impl Default for CacheFileLayer {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            filepath: core::array::from_fn(|_| Default::default()),
            flag: eCacheFileLayer_Flag(0),
            _pad: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CacheFile {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub object_paths: ListBaseT<CacheObjectPath>,
    pub layers: ListBaseT<CacheFileLayer>,
    pub filepath: [u8; 1024],
    pub is_sequence: i8,
    pub forward_axis: i8,
    pub up_axis: i8,
    pub override_frame: i8,
    pub scale: f32,
    pub frame: f32,
    pub frame_offset: f32,
    pub flag: eCacheFile_Flag,
    pub r#type: eCacheFileType,
    pub _pad1: [u8; 1],
    pub active_layer: i32,
    pub _pad2: [u8; 3],
    pub velocity_unit: eCacheFile_VelocityUnit,
    pub velocity_name: [u8; 64],
    pub _pad3: [u8; 4],
    pub handle: Option<Box<CacheArchiveHandle>>,
    pub handle_filepath: [u8; 1024],
    pub handle_readers: Option<Box<CacheFileHandleReaderSet>>,
}
impl Default for CacheFile {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            object_paths: ListBaseT::default(),
            layers: ListBaseT::default(),
            filepath: core::array::from_fn(|_| Default::default()),
            is_sequence: false,
            forward_axis: 0,
            up_axis: 0,
            override_frame: false,
            scale: 1.0,
            frame: 0.0,
            frame_offset: 0.0,
            flag: eCacheFile_Flag(0),
            r#type: eCacheFileType::CACHE_FILE_TYPE_INVALID,
            _pad1: core::array::from_fn(|_| 0),
            active_layer: 0,
            _pad2: core::array::from_fn(|_| 0),
            velocity_unit: eCacheFile_VelocityUnit::CACHEFILE_VELOCITY_UNIT_FRAME,
            velocity_name: core::array::from_fn(|_| Default::default()),
            _pad3: core::array::from_fn(|_| 0),
            handle: None,
            handle_filepath: core::array::from_fn(|_| Default::default()),
            handle_readers: None,
        }
    }
}
impl CacheFile { pub const ID_TYPE: ID_Type = ID_Type::ID_CF; }

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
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
            name: core::array::from_fn(|_| Default::default()),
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

// From DNA_ID_enums.h:
/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_ecachefiletype_values() {
        assert_eq!(eCacheFileType::CACHEFILE_TYPE_ALEMBIC as i64, 1);
        assert_eq!(eCacheFileType::CACHEFILE_TYPE_USD as i64, 2);
        assert_eq!(eCacheFileType::CACHE_FILE_TYPE_INVALID as i64, 0);
    }
    #[test] fn enum_ecachefile_flag_values() {
        assert_eq!(eCacheFile_Flag::CACHEFILE_DS_EXPAND.bits(), 1);
        assert_eq!(eCacheFile_Flag::CACHEFILE_UNUSED_0.bits(), 2);
    }
    #[test] fn enum_ecachefilelayer_flag_values() {
        assert_eq!(eCacheFileLayer_Flag::CACHEFILE_LAYER_HIDDEN.bits(), 1);
    }
    #[test] fn enum_ecachefile_velocityunit_values() {
        assert_eq!(eCacheFile_VelocityUnit::CACHEFILE_VELOCITY_UNIT_FRAME as i64, 0);
        assert_eq!(eCacheFile_VelocityUnit::CACHEFILE_VELOCITY_UNIT_SECOND as i64, 1);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<CacheObjectPath>(), 4112, "CacheObjectPath");
        assert_eq!(core::mem::size_of::<CacheFileLayer>(), 1048, "CacheFileLayer");
        assert_eq!(core::mem::size_of::<CacheFile>(), 2608, "CacheFile");
    }
    #[test] fn struct_defaults() {
        assert_eq!(CacheFile::default().forward_axis, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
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
