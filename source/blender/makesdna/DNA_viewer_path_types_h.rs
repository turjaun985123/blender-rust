// Rust port of upstream Blender file `source/blender/makesdna/DNA_viewer_path_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_viewer_path_types.h";
pub const ORIGINAL_LINES: u32 = 100;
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

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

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
pub struct bNodeTree { pub _opaque: [u8; 0] }
impl bNodeTree { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type ViewerPathElemType = i32;
pub const VIEWER_PATH_ELEM_TYPE_ID: ViewerPathElemType = (0) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_MODIFIER: ViewerPathElemType = (1) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_GROUP_NODE: ViewerPathElemType = (2) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE: ViewerPathElemType = (3) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_VIEWER_NODE: ViewerPathElemType = (4) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE: ViewerPathElemType = (5) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE: ViewerPathElemType = (6) as ViewerPathElemType;
pub const VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE: ViewerPathElemType = (7) as ViewerPathElemType;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewerPathElem {
    pub next: *mut ViewerPathElem,
    pub prev: *mut ViewerPathElem,
    pub type_: ViewerPathElemType,
    pub _pad: [u8; 4],
    pub ui_name: *mut u8,
}
impl ViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        type_: VIEWER_PATH_ELEM_TYPE_ID,
        _pad: [0; 4],
        ui_name: core::ptr::null_mut(),
    };
}
impl Default for ViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IDViewerPathElem {
    pub base: ViewerPathElem,
    pub id: *mut ID,
}
impl IDViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        id: core::ptr::null_mut(),
    };
}
impl Default for IDViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModifierViewerPathElem {
    pub base: ViewerPathElem,
    pub modifier_uid: i32,
    pub _pad: [u8; 4],
}
impl ModifierViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        modifier_uid: 0,
        _pad: [0; 4],
    };
}
impl Default for ModifierViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupNodeViewerPathElem {
    pub base: ViewerPathElem,
    pub node_id: i32,
    pub _pad1: [u8; 4],
}
impl GroupNodeViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        node_id: 0,
        _pad1: [0; 4],
    };
}
impl Default for GroupNodeViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimulationZoneViewerPathElem {
    pub base: ViewerPathElem,
    pub sim_output_node_id: i32,
    pub _pad1: [u8; 4],
}
impl SimulationZoneViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        sim_output_node_id: 0,
        _pad1: [0; 4],
    };
}
impl Default for SimulationZoneViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepeatZoneViewerPathElem {
    pub base: ViewerPathElem,
    pub repeat_output_node_id: i32,
    pub iteration: i32,
}
impl RepeatZoneViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        repeat_output_node_id: 0,
        iteration: 0,
    };
}
impl Default for RepeatZoneViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForeachGeometryElementZoneViewerPathElem {
    pub base: ViewerPathElem,
    pub zone_output_node_id: i32,
    pub index: i32,
}
impl ForeachGeometryElementZoneViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        zone_output_node_id: 0,
        index: 0,
    };
}
impl Default for ForeachGeometryElementZoneViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewerNodeViewerPathElem {
    pub base: ViewerPathElem,
    pub node_id: i32,
    pub _pad1: [u8; 4],
}
impl ViewerNodeViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        node_id: 0,
        _pad1: [0; 4],
    };
}
impl Default for ViewerNodeViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvaluateClosureNodeViewerPathElem {
    pub base: ViewerPathElem,
    pub evaluate_node_id: i32,
    pub source_output_node_id: i32,
    pub source_node_tree: *mut bNodeTree,
}
impl EvaluateClosureNodeViewerPathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: ViewerPathElem::DEFAULT_CONST,
        evaluate_node_id: 0,
        source_output_node_id: 0,
        source_node_tree: core::ptr::null_mut(),
    };
}
impl Default for EvaluateClosureNodeViewerPathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewerPath {
    pub path: ListBase,
}
impl ViewerPath {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        path: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for ViewerPath {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(VIEWER_PATH_ELEM_TYPE_ID, (0) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_MODIFIER, (1) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_GROUP_NODE, (2) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE, (3) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_VIEWER_NODE, (4) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE, (5) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE, (6) as ViewerPathElemType);
        assert_eq!(VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE, (7) as ViewerPathElemType);
        let _: ViewerPathElemType = Default::default();
        let v = ViewerPathElem::default(); let _ = v.next;
        assert!(core::mem::size_of::<ViewerPathElem>() >= core::mem::align_of::<ViewerPathElem>());
        let v = IDViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<IDViewerPathElem>() >= core::mem::align_of::<IDViewerPathElem>());
        let v = ModifierViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<ModifierViewerPathElem>() >= core::mem::align_of::<ModifierViewerPathElem>());
        let v = GroupNodeViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<GroupNodeViewerPathElem>() >= core::mem::align_of::<GroupNodeViewerPathElem>());
        let v = SimulationZoneViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<SimulationZoneViewerPathElem>() >= core::mem::align_of::<SimulationZoneViewerPathElem>());
        let v = RepeatZoneViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<RepeatZoneViewerPathElem>() >= core::mem::align_of::<RepeatZoneViewerPathElem>());
        let v = ForeachGeometryElementZoneViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<ForeachGeometryElementZoneViewerPathElem>() >= core::mem::align_of::<ForeachGeometryElementZoneViewerPathElem>());
        let v = ViewerNodeViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<ViewerNodeViewerPathElem>() >= core::mem::align_of::<ViewerNodeViewerPathElem>());
        let v = EvaluateClosureNodeViewerPathElem::default(); let _ = v.base;
        assert!(core::mem::size_of::<EvaluateClosureNodeViewerPathElem>() >= core::mem::align_of::<EvaluateClosureNodeViewerPathElem>());
        let v = ViewerPath::default(); let _ = v.path;
        assert!(core::mem::size_of::<ViewerPath>() >= core::mem::align_of::<ViewerPath>());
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
