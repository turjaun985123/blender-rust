// Rust port of `source/blender/makesdna/DNA_asset_types.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_asset_types.h";
pub const ORIGINAL_LINES: usize = 240;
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
pub struct AssetTypeInfo { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eAssetLibraryType {
    ASSET_LIBRARY_LOCAL = 1,
    ASSET_LIBRARY_ALL = 2,
    ASSET_LIBRARY_ESSENTIALS = 3,
    ASSET_LIBRARY_ONLINE_ESSENTIALS = 4,
    ASSET_LIBRARY_CUSTOM = 100,
}
impl Default for eAssetLibraryType { fn default() -> Self { Self::ASSET_LIBRARY_LOCAL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eAssetImportMethod {
    ASSET_IMPORT_LINK = 0,
    ASSET_IMPORT_APPEND = 1,
    ASSET_IMPORT_APPEND_REUSE = 2,
    ASSET_IMPORT_PACK = 3,
}
impl Default for eAssetImportMethod { fn default() -> Self { Self::ASSET_IMPORT_LINK } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eAssetLibrary_Flag {
    ASSET_LIBRARY_RELATIVE_PATH = 1,
    ASSET_LIBRARY_DISABLED = 2,
    ASSET_LIBRARY_USE_REMOTE_URL = 4,
    ASSET_LIBRARY_USE_AUTH_TOKEN = 8,
    ASSET_LIBRARY_PROJECT_DEFINED = 16,
}
impl Default for eAssetLibrary_Flag { fn default() -> Self { Self::ASSET_LIBRARY_RELATIVE_PATH } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AssetAccess {
    OnlineAndOffline = 0,
    OnlyOnline = 1,
    OnlyOffline = 2,
}
impl Default for AssetAccess { fn default() -> Self { Self::OnlineAndOffline } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetTag {
    pub next: Option<Box<AssetTag>>,
    pub prev: Option<Box<AssetTag>>,
    pub name: [u8; 64],
}
impl Default for AssetTag {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            name: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct AssetMetaDataFlag(pub i32);
impl AssetMetaDataFlag {
    pub const ASSETDATA_USE_OWN_IMPORT_METHOD: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for AssetMetaDataFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for AssetMetaDataFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for AssetMetaDataFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for AssetMetaDataFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for AssetMetaDataFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for AssetMetaDataFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetMetaData {
    pub local_type_info: Option<Box<AssetTypeInfo>>,
    pub properties: Option<Box<IDProperty>>,
    pub catalog_id: bUUID,
    pub catalog_simple_name: [u8; 64],
    pub author: *mut core::ffi::c_char,
    pub description: *mut core::ffi::c_char,
    pub copyright: *mut core::ffi::c_char,
    pub license: *mut core::ffi::c_char,
    pub tags: ListBaseT<AssetTag>,
    pub active_tag: i16,
    pub tot_tags: i16,
    pub flag: AssetMetaDataFlag,
    pub preferred_import_method: eAssetImportMethod,
    pub _pad: [u8; 4],
}
impl Default for AssetMetaData {
    fn default() -> Self {
        Self {
            local_type_info: None,
            properties: None,
            catalog_id: Default::default(),
            catalog_simple_name: core::array::from_fn(|_| Default::default()),
            author: core::ptr::null_mut(),
            description: core::ptr::null_mut(),
            copyright: core::ptr::null_mut(),
            license: core::ptr::null_mut(),
            tags: ListBaseT::default(),
            active_tag: 0,
            tot_tags: 0,
            flag: AssetMetaDataFlag(0),
            preferred_import_method: eAssetImportMethod::ASSET_IMPORT_APPEND,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetImportSettings {
    pub method: eAssetImportMethod,
    pub use_instance_collections: bool,
}
impl Default for AssetImportSettings {
    fn default() -> Self {
        Self {
            method: eAssetImportMethod::ASSET_IMPORT_LINK,
            use_instance_collections: false,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetLibraryReference {
    pub r#type: eAssetLibraryType,
    pub _pad1: [u8; 2],
    pub custom_library_index: i32,
}
impl Default for AssetLibraryReference {
    fn default() -> Self {
        Self {
            r#type: eAssetLibraryType::ASSET_LIBRARY_LOCAL,
            _pad1: core::array::from_fn(|_| 0),
            custom_library_index: -1,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetWeakReference {
    pub _pad: [u8; 6],
    pub asset_library_type: eAssetLibraryType,
    pub asset_library_identifier: *mut core::ffi::c_char,
    pub relative_asset_identifier: *mut core::ffi::c_char,
}
impl Default for AssetWeakReference {
    fn default() -> Self {
        Self {
            _pad: core::array::from_fn(|_| 0),
            asset_library_type: eAssetLibraryType::ASSET_LIBRARY_LOCAL,
            asset_library_identifier: core::ptr::null_mut(),
            relative_asset_identifier: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AssetCatalogPathLink {
    pub next: Option<Box<AssetCatalogPathLink>>,
    pub prev: Option<Box<AssetCatalogPathLink>>,
    pub path: *mut core::ffi::c_char,
}
impl Default for AssetCatalogPathLink {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            path: core::ptr::null_mut(),
        }
    }
}

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_uuid_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct bUUID {
    pub time_low: u32,
    pub time_mid: u16,
    pub time_hi_and_version: u16,
    pub clock_seq_hi_and_reserved: u8,
    pub clock_seq_low: u8,
    pub node: [u8; 6],
}
impl Default for bUUID {
    fn default() -> Self {
        Self {
            time_low: 0,
            time_mid: 0,
            time_hi_and_version: 0,
            clock_seq_hi_and_reserved: 0,
            clock_seq_low: 0,
            node: core::array::from_fn(|_| 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_eassetlibrarytype_values() {
        assert_eq!(eAssetLibraryType::ASSET_LIBRARY_LOCAL as i64, 1);
        assert_eq!(eAssetLibraryType::ASSET_LIBRARY_ALL as i64, 2);
        assert_eq!(eAssetLibraryType::ASSET_LIBRARY_ESSENTIALS as i64, 3);
    }
    #[test] fn enum_eassetimportmethod_values() {
        assert_eq!(eAssetImportMethod::ASSET_IMPORT_LINK as i64, 0);
        assert_eq!(eAssetImportMethod::ASSET_IMPORT_APPEND as i64, 1);
        assert_eq!(eAssetImportMethod::ASSET_IMPORT_APPEND_REUSE as i64, 2);
    }
    #[test] fn enum_eassetlibrary_flag_values() {
        assert_eq!(eAssetLibrary_Flag::ASSET_LIBRARY_RELATIVE_PATH as i64, 1);
        assert_eq!(eAssetLibrary_Flag::ASSET_LIBRARY_DISABLED as i64, 2);
        assert_eq!(eAssetLibrary_Flag::ASSET_LIBRARY_USE_REMOTE_URL as i64, 4);
    }
    #[test] fn enum_assetaccess_values() {
        assert_eq!(AssetAccess::OnlineAndOffline as i64, 0);
        assert_eq!(AssetAccess::OnlyOnline as i64, 1);
        assert_eq!(AssetAccess::OnlyOffline as i64, 2);
    }
    #[test] fn enum_assetmetadataflag_values() {
        assert_eq!(AssetMetaDataFlag::ASSETDATA_USE_OWN_IMPORT_METHOD.bits(), 1);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<AssetTag>(), 80, "AssetTag");
        assert_eq!(core::mem::size_of::<AssetMetaData>(), 160, "AssetMetaData");
        assert_eq!(core::mem::size_of::<AssetImportSettings>(), 8, "AssetImportSettings");
        assert_eq!(core::mem::size_of::<AssetLibraryReference>(), 8, "AssetLibraryReference");
        assert_eq!(core::mem::size_of::<AssetWeakReference>(), 24, "AssetWeakReference");
        assert_eq!(core::mem::size_of::<AssetCatalogPathLink>(), 24, "AssetCatalogPathLink");
    }
    #[test] fn struct_defaults() {
        assert_eq!(AssetMetaData::default().active_tag, 0);
        assert_eq!(AssetLibraryReference::default().custom_library_index, -1);
    }
}
