// Rust port of upstream Blender file `source/blender/makesdna/DNA_speaker_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_speaker_types.h";
pub const ORIGINAL_LINES: u32 = 63;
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

/// ID type code (duplicated subset from DNA_ID_enums.h; MAKE_ID2(c,d) = d<<8|c).
pub type ID_Type = i32;

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimData { pub _opaque: [u8; 0] }
impl AnimData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct bSound { pub _opaque: [u8; 0] }
impl bSound { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_SPK: i32 = 19283;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpeaker_Flag = i16;
pub const SPK_DS_EXPAND: eSpeaker_Flag = (1 << 0) as eSpeaker_Flag;
pub const SPK_MUTED: eSpeaker_Flag = (1 << 1) as eSpeaker_Flag;

pub const SPEAKER_ID_TYPE: ID_Type = ID_SPK;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speaker {
    pub id: ID,
    pub adt: *mut AnimData,
    pub sound: *mut bSound,
    pub volume_max: f32,
    pub volume_min: f32,
    pub distance_max: f32,
    pub distance_reference: f32,
    pub attenuation: f32,
    pub cone_angle_outer: f32,
    pub cone_angle_inner: f32,
    pub cone_volume_outer: f32,
    pub volume: f32,
    pub pitch: f32,
    pub flag: eSpeaker_Flag,
    pub _pad1: [u8; 6],
}
impl Speaker {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        adt: core::ptr::null_mut(),
        sound: core::ptr::null_mut(),
        volume_max: 1.0,
        volume_min: 0.0,
        distance_max: f32::MAX,
        distance_reference: 1.0,
        attenuation: 1.0,
        cone_angle_outer: 360.0,
        cone_angle_inner: 360.0,
        cone_volume_outer: 1.0,
        volume: 1.0,
        pitch: 1.0,
        flag: 0,
        _pad1: [0; 6],
    };
}
impl Default for Speaker {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(SPK_DS_EXPAND, (1 << 0) as eSpeaker_Flag);
        assert_eq!(SPK_MUTED, (1 << 1) as eSpeaker_Flag);
        let _: eSpeaker_Flag = Default::default();
        let v = Speaker::default(); let _ = v.id;
        assert!(core::mem::size_of::<Speaker>() >= core::mem::align_of::<Speaker>());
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
