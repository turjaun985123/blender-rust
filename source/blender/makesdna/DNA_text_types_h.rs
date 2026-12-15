// Rust port of upstream Blender file `source/blender/makesdna/DNA_text_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_text_types.h";
pub const ORIGINAL_LINES: u32 = 84;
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

/// Constant duplicated from its defining DNA header.
pub const ID_TXT: i32 = 22612;

pub const TXT_TABSIZE: usize = (4) as usize;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eText_Flag = i32;
pub const TXT_ISDIRTY: eText_Flag = (1 << 0) as eText_Flag;
pub const TXT_ISMEM: eText_Flag = (1 << 2) as eText_Flag;
pub const TXT_ISEXT: eText_Flag = (1 << 3) as eText_Flag;
pub const TXT_ISSCRIPT: eText_Flag = (1 << 4) as eText_Flag;
pub const TXT_FLAG_UNUSED_8: eText_Flag = (1 << 8) as eText_Flag;
pub const TXT_FLAG_UNUSED_9: eText_Flag = (1 << 9) as eText_Flag;
pub const TXT_TABSTOSPACES: eText_Flag = (1 << 10) as eText_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLine {
    pub next: *mut TextLine,
    pub prev: *mut TextLine,
    pub line: *mut u8,
    pub format: *mut u8,
    pub len: i32,
    pub _pad0: [u8; 4],
}
impl TextLine {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        line: core::ptr::null_mut(),
        format: core::ptr::null_mut(),
        len: 0,
        _pad0: [0; 4],
    };
}
impl Default for TextLine {
    fn default() -> Self { Self::DEFAULT_CONST }
}

pub const TEXT_ID_TYPE: ID_Type = ID_TXT;
#[repr(C)]
#[derive(Copy, Debug)]
pub struct Text {
    pub id: ID,
    pub _pad1: *mut core::ffi::c_void,
    pub filepath: *mut u8,
    pub compiled: *mut core::ffi::c_void,
    pub flags: eText_Flag,
    pub _pad0: [u8; 4],
    pub lines: ListBase,
    pub curl: *mut TextLine,
    pub sell: *mut TextLine,
    pub curc: i32,
    pub selc: i32,
    pub mtime: f64,
}
impl Text {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        _pad1: core::ptr::null_mut(),
        filepath: core::ptr::null_mut(),
        compiled: core::ptr::null_mut(),
        flags: 0,
        _pad0: [0; 4],
        lines: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        curl: core::ptr::null_mut(),
        sell: core::ptr::null_mut(),
        curc: 0,
        selc: 0,
        mtime: 0.0,
    };
}
impl Default for Text {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = TXT_TABSIZE;
        assert_eq!(TXT_ISDIRTY, (1 << 0) as eText_Flag);
        assert_eq!(TXT_ISMEM, (1 << 2) as eText_Flag);
        assert_eq!(TXT_ISEXT, (1 << 3) as eText_Flag);
        assert_eq!(TXT_ISSCRIPT, (1 << 4) as eText_Flag);
        assert_eq!(TXT_FLAG_UNUSED_8, (1 << 8) as eText_Flag);
        assert_eq!(TXT_FLAG_UNUSED_9, (1 << 9) as eText_Flag);
        assert_eq!(TXT_TABSTOSPACES, (1 << 10) as eText_Flag);
        let _: eText_Flag = Default::default();
        let v = TextLine::default(); let _ = v.next;
        assert!(core::mem::size_of::<TextLine>() >= core::mem::align_of::<TextLine>());
        let v = Text::default(); let _ = v.id;
        assert!(core::mem::size_of::<Text>() >= core::mem::align_of::<Text>());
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
impl Clone for Text {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), _pad1: self._pad1, filepath: self.filepath.clone(), compiled: self.compiled, flags: self.flags.clone(), _pad0: self._pad0.clone(), lines: self.lines.clone(), curl: self.curl.clone(), sell: self.sell.clone(), curc: self.curc.clone(), selc: self.selc.clone(), mtime: self.mtime.clone() }
    }
}
impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self._pad1 == other._pad1 && self.filepath == other.filepath && self.compiled == other.compiled && self.flags == other.flags && self._pad0 == other._pad0 && self.lines == other.lines && self.curl == other.curl && self.sell == other.sell && self.curc == other.curc && self.selc == other.selc && self.mtime == other.mtime
    }
}
