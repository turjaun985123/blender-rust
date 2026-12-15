// Rust port of `source/blender/makesdna/DNA_collection_types.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_collection_types.h";
pub const ORIGINAL_LINES: usize = 219;
pub const STATUS: &str = "written";


pub const COLLECTION_FLAG_ALL_RUNTIME: i32 = 80;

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
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CollectionImportRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CollectionRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LayoutPanelState { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PreviewImage { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ViewLayer { pub _opaque: [u8; 0] }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct IOHandlerPanelFlag(pub i32);
impl IOHandlerPanelFlag {
    pub const IO_HANDLER_PANEL_OPEN: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for IOHandlerPanelFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for IOHandlerPanelFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for IOHandlerPanelFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for IOHandlerPanelFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for IOHandlerPanelFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for IOHandlerPanelFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum eCollectionLightLinkingState {
    COLLECTION_LIGHT_LINKING_STATE_INCLUDE = 0,
    COLLECTION_LIGHT_LINKING_STATE_EXCLUDE = 1,
}
impl Default for eCollectionLightLinkingState { fn default() -> Self { Self::COLLECTION_LIGHT_LINKING_STATE_INCLUDE } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCollectionLineArt_Usage(pub u8);
impl eCollectionLineArt_Usage {
    pub const COLLECTION_LRT_INCLUDE: Self = Self(0);
    pub const COLLECTION_LRT_OCCLUSION_ONLY: Self = Self(1);
    pub const COLLECTION_LRT_EXCLUDE: Self = Self(2);
    pub const COLLECTION_LRT_INTERSECTION_ONLY: Self = Self(4);
    pub const COLLECTION_LRT_NO_INTERSECTION: Self = Self(8);
    pub const COLLECTION_LRT_FORCE_INTERSECTION: Self = Self(16);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCollectionLineArt_Usage { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCollectionLineArt_Usage { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCollectionLineArt_Usage { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCollectionLineArt_Usage { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCollectionLineArt_Usage { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCollectionLineArt_Usage { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCollectionLineArt_Flags(pub u8);
impl eCollectionLineArt_Flags {
    pub const COLLECTION_LRT_USE_INTERSECTION_MASK: Self = Self(1);
    pub const COLLECTION_LRT_USE_INTERSECTION_PRIORITY: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCollectionLineArt_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCollectionLineArt_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCollectionLineArt_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCollectionLineArt_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCollectionLineArt_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCollectionLineArt_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCollection_Flag(pub u8);
impl eCollection_Flag {
    pub const COLLECTION_HIDE_VIEWPORT: Self = Self(1);
    pub const COLLECTION_HIDE_SELECT: Self = Self(2);
    pub const COLLECTION_HIDE_RENDER: Self = Self(8);
    pub const COLLECTION_HAS_OBJECT_CACHE: Self = Self(16);
    pub const COLLECTION_IS_MASTER: Self = Self(32);
    pub const COLLECTION_HAS_OBJECT_CACHE_INSTANCED: Self = Self(64);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCollection_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCollection_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCollection_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCollection_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCollection_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCollection_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CollectionColorTag {
    COLLECTION_COLOR_NONE = -1,
    COLLECTION_COLOR_01 = 0,
    COLLECTION_COLOR_02 = 1,
    COLLECTION_COLOR_03 = 2,
    COLLECTION_COLOR_04 = 3,
    COLLECTION_COLOR_05 = 4,
    COLLECTION_COLOR_06 = 5,
    COLLECTION_COLOR_07 = 6,
    COLLECTION_COLOR_08 = 7,
    COLLECTION_COLOR_TOT = 8,
}
impl Default for CollectionColorTag { fn default() -> Self { Self::COLLECTION_COLOR_01 } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollectionLightLinking {
    pub link_state: eCollectionLightLinkingState,
    pub _pad: [u8; 3],
}
impl Default for CollectionLightLinking {
    fn default() -> Self {
        Self {
            link_state: eCollectionLightLinkingState::COLLECTION_LIGHT_LINKING_STATE_INCLUDE,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollectionObject {
    pub next: Option<Box<CollectionObject>>,
    pub prev: Option<Box<CollectionObject>>,
    pub ob: Option<Box<Object>>,
    pub light_linking: CollectionLightLinking,
    pub sort_index: i32,
    pub parented_sort_index: i32,
    pub _pad: [u8; 4],
}
impl Default for CollectionObject {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            ob: None,
            light_linking: Default::default(),
            sort_index: -1,
            parented_sort_index: -1,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollectionChild {
    pub next: Option<Box<CollectionChild>>,
    pub prev: Option<Box<CollectionChild>>,
    pub collection: Option<Box<Collection>>,
    pub light_linking: CollectionLightLinking,
    pub sort_index: i32,
}
impl Default for CollectionChild {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            collection: None,
            light_linking: Default::default(),
            sort_index: -1,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollectionImport {
    pub fh_idname: [u8; 64],
    pub import_properties: Option<Box<IDProperty>>,
    pub flag: u32,
    pub _pad0: u32,
    pub runtime: Option<Box<CollectionImportRuntime>>,
}
impl Default for CollectionImport {
    fn default() -> Self {
        Self {
            fh_idname: core::array::from_fn(|_| Default::default()),
            import_properties: None,
            flag: 0,
            _pad0: 0,
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CollectionExport {
    pub next: Option<Box<CollectionExport>>,
    pub prev: Option<Box<CollectionExport>>,
    pub fh_idname: [u8; 64],
    pub name: [u8; 64],
    pub export_properties: Option<Box<IDProperty>>,
    pub flag: u32,
    pub _pad0: u32,
    pub layout_panel_states: ListBaseT<LayoutPanelState>,
}
impl Default for CollectionExport {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            fh_idname: core::array::from_fn(|_| Default::default()),
            name: Default::default(),
            export_properties: None,
            flag: 0,
            _pad0: 0,
            layout_panel_states: ListBaseT::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Collection {
    pub id: ID,
    pub owner_id: Option<Box<ID>>,
    pub gobject: ListBaseT<CollectionObject>,
    pub children: ListBaseT<CollectionChild>,
    pub _pad0: [u8; 4],
    pub active_exporter_index: i32,
    pub exporters: ListBaseT<CollectionExport>,
    pub importer: Option<Box<CollectionImport>>,
    pub preview: Option<Box<PreviewImage>>,
    pub layer: u32,
    pub instance_offset: [f32; 3],
    pub flag: eCollection_Flag,
    pub color_tag: CollectionColorTag,
    pub _pad1: [u8; 2],
    pub lineart_usage: eCollectionLineArt_Usage,
    pub lineart_flags: eCollectionLineArt_Flags,
    pub lineart_intersection_mask: u8,
    pub lineart_intersection_priority: u8,
    pub view_layer: Option<Box<ViewLayer>>,
    pub runtime: Option<Box<CollectionRuntime>>,
}
impl Default for Collection {
    fn default() -> Self {
        Self {
            id: Default::default(),
            owner_id: None,
            gobject: ListBaseT::default(),
            children: ListBaseT::default(),
            _pad0: core::array::from_fn(|_| 0),
            active_exporter_index: 0,
            exporters: ListBaseT::default(),
            importer: None,
            preview: None,
            layer: 0,
            instance_offset: core::array::from_fn(|_| 0.0),
            flag: eCollection_Flag(0),
            color_tag: CollectionColorTag::COLLECTION_COLOR_NONE,
            _pad1: core::array::from_fn(|_| 0),
            lineart_usage: eCollectionLineArt_Usage::COLLECTION_LRT_INCLUDE,
            lineart_flags: eCollectionLineArt_Flags(0),
            lineart_intersection_mask: 0,
            lineart_intersection_priority: 0,
            view_layer: None,
            runtime: None,
        }
    }
}
impl Collection { pub const ID_TYPE: ID_Type = ID_Type::ID_GR; }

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
    #[test] fn enum_iohandlerpanelflag_values() {
        assert_eq!(IOHandlerPanelFlag::IO_HANDLER_PANEL_OPEN.bits(), 1);
    }
    #[test] fn enum_ecollectionlightlinkingstate_values() {
        assert_eq!(eCollectionLightLinkingState::COLLECTION_LIGHT_LINKING_STATE_INCLUDE as i64, 0);
        assert_eq!(eCollectionLightLinkingState::COLLECTION_LIGHT_LINKING_STATE_EXCLUDE as i64, 1);
    }
    #[test] fn enum_ecollectionlineart_usage_values() {
        assert_eq!(eCollectionLineArt_Usage::COLLECTION_LRT_INCLUDE.bits(), 0);
        assert_eq!(eCollectionLineArt_Usage::COLLECTION_LRT_OCCLUSION_ONLY.bits(), 1);
        assert_eq!(eCollectionLineArt_Usage::COLLECTION_LRT_EXCLUDE.bits(), 2);
    }
    #[test] fn enum_ecollectionlineart_flags_values() {
        assert_eq!(eCollectionLineArt_Flags::COLLECTION_LRT_USE_INTERSECTION_MASK.bits(), 1);
        assert_eq!(eCollectionLineArt_Flags::COLLECTION_LRT_USE_INTERSECTION_PRIORITY.bits(), 2);
    }
    #[test] fn enum_ecollection_flag_values() {
        assert_eq!(eCollection_Flag::COLLECTION_HIDE_VIEWPORT.bits(), 1);
        assert_eq!(eCollection_Flag::COLLECTION_HIDE_SELECT.bits(), 2);
        assert_eq!(eCollection_Flag::COLLECTION_HIDE_RENDER.bits(), 8);
    }
    #[test] fn enum_collectioncolortag_values() {
        assert_eq!(CollectionColorTag::COLLECTION_COLOR_NONE as i64, -1);
        assert_eq!(CollectionColorTag::COLLECTION_COLOR_01 as i64, 0);
        assert_eq!(CollectionColorTag::COLLECTION_COLOR_02 as i64, 1);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<CollectionLightLinking>(), 4, "CollectionLightLinking");
        assert_eq!(core::mem::size_of::<CollectionObject>(), 40, "CollectionObject");
        assert_eq!(core::mem::size_of::<CollectionChild>(), 32, "CollectionChild");
        assert_eq!(core::mem::size_of::<CollectionImport>(), 88, "CollectionImport");
        assert_eq!(core::mem::size_of::<CollectionExport>(), 176, "CollectionExport");
        assert_eq!(core::mem::size_of::<Collection>(), 528, "Collection");
    }
    #[test] fn struct_defaults() {
        assert_eq!(CollectionObject::default().sort_index, -1);
        assert_eq!(CollectionChild::default().sort_index, -1);
        assert_eq!(CollectionImport::default().flag, 0);
        assert_eq!(CollectionExport::default().flag, 0);
        assert_eq!(Collection::default().active_exporter_index, 0);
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
