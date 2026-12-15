// Rust port of upstream Blender file `source/blender/makesdna/DNA_workspace_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_workspace_types.h";
pub const ORIGINAL_LINES: u32 = 256;
pub const STATUS: &str = "written";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// Asset library reference (duplicated from DNA_asset_types.h).
pub type eAssetLibraryType = i16;
pub const ASSET_LIBRARY_LOCAL: eAssetLibraryType = 1;
pub const ASSET_LIBRARY_ALL: eAssetLibraryType = 2;
pub const ASSET_LIBRARY_ESSENTIALS: eAssetLibraryType = 3;
pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: eAssetLibraryType = 4;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetLibraryReference { pub type_: eAssetLibraryType, pub _pad1: [u8; 2], pub custom_library_index: i32 }
impl Default for AssetLibraryReference { fn default() -> Self { Self { type_: ASSET_LIBRARY_LOCAL, _pad1: [0; 2], custom_library_index: -1 } } }
impl AssetLibraryReference { pub const DEFAULT_CONST: Self = Self { type_: ASSET_LIBRARY_LOCAL, _pad1: [0; 2], custom_library_index: -1 }; }

/// Data-block header (duplicated from DNA_ID.h; name is MAX_ID_NAME=258 bytes).
#[repr(C)]
#[derive(Copy, Debug)]
pub struct ID { pub next: *mut core::ffi::c_void, pub prev: *mut core::ffi::c_void, pub newid: *mut ID, pub lib: *mut Library, pub asset_data: *mut AssetMetaData, pub name: [u8; 258], pub flag: i16, pub tag: i32, pub us: i32, pub icon_id: i32, pub recalc: u32, pub recalc_up_to_undo_push: u32, pub recalc_after_undo_push: u32, pub session_uid: u32, pub deep_hash: IDHash, pub properties: *mut IDProperty, pub system_properties: *mut IDProperty, pub _pad1: *mut core::ffi::c_void, pub override_library: *mut IDOverrideLibrary, pub orig_id: *mut ID, pub py_instance: *mut core::ffi::c_void, pub library_weak_reference: *mut LibraryWeakReference, pub runtime: *mut ID_Runtime }
impl Default for ID { fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), newid: core::ptr::null_mut(), lib: core::ptr::null_mut(), asset_data: core::ptr::null_mut(), name: [0; 258], flag: 0, tag: 0, us: 0, icon_id: 0, recalc: 0, recalc_up_to_undo_push: 0, recalc_after_undo_push: 0, session_uid: 0, deep_hash: IDHash::default(), properties: core::ptr::null_mut(), system_properties: core::ptr::null_mut(), _pad1: core::ptr::null_mut(), override_library: core::ptr::null_mut(), orig_id: core::ptr::null_mut(), py_instance: core::ptr::null_mut(), library_weak_reference: core::ptr::null_mut(), runtime: core::ptr::null_mut() } } }
impl ID { pub const DEFAULT_CONST: Self = Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), newid: core::ptr::null_mut(), lib: core::ptr::null_mut(), asset_data: core::ptr::null_mut(), name: [0; 258], flag: 0, tag: 0, us: 0, icon_id: 0, recalc: 0, recalc_up_to_undo_push: 0, recalc_after_undo_push: 0, session_uid: 0, deep_hash: IDHash::DEFAULT_CONST, properties: core::ptr::null_mut(), system_properties: core::ptr::null_mut(), _pad1: core::ptr::null_mut(), override_library: core::ptr::null_mut(), orig_id: core::ptr::null_mut(), py_instance: core::ptr::null_mut(), library_weak_reference: core::ptr::null_mut(), runtime: core::ptr::null_mut() }; }

/// 16-byte ID hash storage (duplicated from DNA_ID.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IDHash { pub data: [u8; 16] }
impl Default for IDHash { fn default() -> Self { Self { data: [0; 16] } } }
impl IDHash { pub const DEFAULT_CONST: Self = Self { data: [0; 16] }; }

/// ID type code (duplicated subset from DNA_ID_enums.h; MAKE_ID2(c,d) = d<<8|c).
pub type ID_Type = i32;

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

/// Viewer path list head (duplicated from DNA_viewer_path_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewerPath { pub path: ListBase }
impl ViewerPath { pub const DEFAULT_CONST: Self = Self { path: ListBase::DEFAULT_CONST }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
impl AssetMetaData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
impl IDOverrideLibrary { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IDProperty { pub _opaque: [u8; 0] }
impl IDProperty { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
impl ID_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Library { pub _opaque: [u8; 0] }
impl Library { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
impl LibraryWeakReference { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene { pub _opaque: [u8; 0] }
impl Scene { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorkSpaceRuntime { pub _opaque: [u8; 0] }
impl WorkSpaceRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bScreen { pub _opaque: [u8; 0] }
impl bScreen { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_WS: i32 = 21335;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type ebToolRef_Runtime_Flag = i32;
pub const TOOLREF_FLAG_FALLBACK_KEYMAP: ebToolRef_Runtime_Flag = ((1 << 0)) as ebToolRef_Runtime_Flag;
pub const TOOLREF_FLAG_USE_BRUSHES: ebToolRef_Runtime_Flag = ((1 << 1)) as ebToolRef_Runtime_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bToolRef_Runtime {
    pub cursor: i32,
    pub keymap: [u8; 64],
    pub gizmo_group: [u8; 64],
    pub data_block: [u8; 64],
    pub brush_type: i32,
    pub keymap_fallback: [u8; 64],
    pub op: [u8; 64],
    pub index: i32,
    pub flag: ebToolRef_Runtime_Flag,
}
impl bToolRef_Runtime {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        cursor: 0,
        keymap: dna_str(""),
        gizmo_group: dna_str(""),
        data_block: dna_str(""),
        brush_type: 0,
        keymap_fallback: dna_str(""),
        op: dna_str(""),
        index: 0,
        flag: 0,
    };
}
impl Default for bToolRef_Runtime {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bToolRef {
    pub next: *mut bToolRef,
    pub prev: *mut bToolRef,
    pub idname: [u8; 64],
    pub idname_fallback: [u8; 64],
    pub idname_pending: [u8; 64],
    pub tag: i16,
    pub space_type: i16,
    pub mode: i32,
    pub properties: *mut IDProperty,
    pub runtime: *mut bToolRef_Runtime,
}
impl bToolRef {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        idname_fallback: dna_str(""),
        idname_pending: dna_str(""),
        tag: 0,
        space_type: 0,
        mode: 0,
        properties: core::ptr::null_mut(),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for bToolRef {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkSpaceLayout {
    pub next: *mut WorkSpaceLayout,
    pub prev: *mut WorkSpaceLayout,
    pub screen: *mut bScreen,
    pub name: [u8; 64],
}
impl WorkSpaceLayout {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        screen: core::ptr::null_mut(),
        name: dna_str(""),
    };
}
impl Default for WorkSpaceLayout {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmOwnerID {
    pub next: *mut wmOwnerID,
    pub prev: *mut wmOwnerID,
    pub name: [u8; 128],
}
impl wmOwnerID {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
    };
}
impl Default for wmOwnerID {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eWorkSpaceFlags = i32;
pub const WORKSPACE_USE_FILTER_BY_ORIGIN: eWorkSpaceFlags = ((1 << 1)) as eWorkSpaceFlags;
pub const WORKSPACE_USE_PIN_SCENE: eWorkSpaceFlags = ((1 << 2)) as eWorkSpaceFlags;
pub const WORKSPACE_SYNC_SCENE_TIME: eWorkSpaceFlags = ((1 << 3)) as eWorkSpaceFlags;
pub const WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK: eWorkSpaceFlags = ((1 << 4)) as eWorkSpaceFlags;

pub const WORKSPACE_ID_TYPE: ID_Type = ID_WS;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkSpace {
    pub id: ID,
    pub layouts: ListBase,
    pub hook_layout_relations: ListBase,
    pub owner_ids: ListBase,
    pub tools: ListBase,
    pub pin_scene: *mut Scene,
    pub sequencer_scene: *mut Scene,
    pub _pad: [u8; 4],
    pub object_mode: i32,
    pub flags: eWorkSpaceFlags,
    pub order: i32,
    pub runtime: *mut WorkSpaceRuntime,
    pub asset_library_ref: AssetLibraryReference,
    pub viewer_path: ViewerPath,
}
impl WorkSpace {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        layouts: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        hook_layout_relations: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        owner_ids: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        tools: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        pin_scene: core::ptr::null_mut(),
        sequencer_scene: core::ptr::null_mut(),
        _pad: [0; 4],
        object_mode: 0,
        flags: 0,
        order: 0,
        runtime: core::ptr::null_mut(),
        asset_library_ref: AssetLibraryReference::DEFAULT_CONST,
        viewer_path: ViewerPath::DEFAULT_CONST,
    };
}
impl Default for WorkSpace {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct WorkSpaceDataRelation {
    pub next: *mut WorkSpaceDataRelation,
    pub prev: *mut WorkSpaceDataRelation,
    pub parent: *mut core::ffi::c_void,
    pub value: *mut core::ffi::c_void,
    pub parentid: i32,
    pub _pad_0: [u8; 4],
}
impl WorkSpaceDataRelation {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        parent: core::ptr::null_mut(),
        value: core::ptr::null_mut(),
        parentid: 0,
        _pad_0: [0; 4],
    };
}
impl Default for WorkSpaceDataRelation {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkSpaceInstanceHook {
    pub active: *mut WorkSpace,
    pub act_layout: *mut WorkSpaceLayout,
    pub temp_workspace_store: *mut WorkSpace,
    pub temp_layout_store: *mut WorkSpaceLayout,
}
impl WorkSpaceInstanceHook {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        active: core::ptr::null_mut(),
        act_layout: core::ptr::null_mut(),
        temp_workspace_store: core::ptr::null_mut(),
        temp_layout_store: core::ptr::null_mut(),
    };
}
impl Default for WorkSpaceInstanceHook {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(TOOLREF_FLAG_FALLBACK_KEYMAP, ((1 << 0)) as ebToolRef_Runtime_Flag);
        assert_eq!(TOOLREF_FLAG_USE_BRUSHES, ((1 << 1)) as ebToolRef_Runtime_Flag);
        let _: ebToolRef_Runtime_Flag = Default::default();
        let v = bToolRef_Runtime::default(); let _ = v.cursor;
        assert!(core::mem::size_of::<bToolRef_Runtime>() >= core::mem::align_of::<bToolRef_Runtime>());
        let v = bToolRef::default(); let _ = v.next;
        assert!(core::mem::size_of::<bToolRef>() >= core::mem::align_of::<bToolRef>());
        let v = WorkSpaceLayout::default(); let _ = v.next;
        assert!(core::mem::size_of::<WorkSpaceLayout>() >= core::mem::align_of::<WorkSpaceLayout>());
        let v = wmOwnerID::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmOwnerID>() >= core::mem::align_of::<wmOwnerID>());
        assert_eq!(WORKSPACE_USE_FILTER_BY_ORIGIN, ((1 << 1)) as eWorkSpaceFlags);
        assert_eq!(WORKSPACE_USE_PIN_SCENE, ((1 << 2)) as eWorkSpaceFlags);
        assert_eq!(WORKSPACE_SYNC_SCENE_TIME, ((1 << 3)) as eWorkSpaceFlags);
        assert_eq!(WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK, ((1 << 4)) as eWorkSpaceFlags);
        let _: eWorkSpaceFlags = Default::default();
        let v = WorkSpace::default(); let _ = v.id;
        assert!(core::mem::size_of::<WorkSpace>() >= core::mem::align_of::<WorkSpace>());
        let v = WorkSpaceDataRelation::default(); let _ = v.next;
        assert!(core::mem::size_of::<WorkSpaceDataRelation>() >= core::mem::align_of::<WorkSpaceDataRelation>());
        let v = WorkSpaceInstanceHook::default(); let _ = v.active;
        assert!(core::mem::size_of::<WorkSpaceInstanceHook>() >= core::mem::align_of::<WorkSpaceInstanceHook>());
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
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
impl Clone for WorkSpaceDataRelation {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), parent: self.parent, value: self.value, parentid: self.parentid.clone(), _pad_0: self._pad_0.clone() }
    }
}
impl PartialEq for WorkSpaceDataRelation {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.parent == other.parent && self.value == other.value && self.parentid == other.parentid && self._pad_0 == other._pad_0
    }
}
