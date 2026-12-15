// Rust port of the DNA definitions in `source/blender/makesdna/DNA_fileglobal_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_fileglobal_types.h";
pub const ORIGINAL_LINES: usize = 52;
pub const STATUS: &str = "written";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Scene { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ViewLayer { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bScreen { pub _opaque: [usize; 0] }

/// DNA struct `FileGlobal`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct FileGlobal {
    pub subvstr: [i8; 4],
    pub subversion: i16,
    pub minversion: i16,
    pub minsubversion: i16,
    pub _pad: [i8; 6],
    pub curscreen: *mut bScreen,
    pub curscene: *mut Scene,
    pub cur_view_layer: *mut ViewLayer,
    pub _pad1: *mut core::ffi::c_void,
    pub fileflags: i32,
    pub globalf: i32,
    pub build_commit_timestamp: u64,
    pub build_hash: [i8; 16],
    pub filepath: [i8; 1024],
    pub colorspace_scene_linear_name: [i8; 64],
    pub colorspace_scene_linear_to_xyz: [[f32; 3]; 3],
    pub _pad2: [i32; 3],
}
impl Default for FileGlobal {
    fn default() -> Self {
        Self {
            subvstr: [0; 4],
            subversion: 0,
            minversion: 0,
            minsubversion: 0,
            _pad: [0; 6],
            curscreen: core::ptr::null_mut(),
            curscene: core::ptr::null_mut(),
            cur_view_layer: core::ptr::null_mut(),
            _pad1: core::ptr::null_mut(),
            fileflags: 0,
            globalf: 0,
            build_commit_timestamp: 0,
            build_hash: [0; 16],
            filepath: [0; 1024],
            colorspace_scene_linear_name: [0; 64],
            colorspace_scene_linear_to_xyz: [[0.0; 3]; 3],
            _pad2: [0; 3],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = FileGlobal::default();
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for FileGlobal {
    fn clone(&self) -> Self {
        Self { subvstr: self.subvstr.clone(), subversion: self.subversion.clone(), minversion: self.minversion.clone(), minsubversion: self.minsubversion.clone(), _pad: self._pad.clone(), curscreen: self.curscreen.clone(), curscene: self.curscene.clone(), cur_view_layer: self.cur_view_layer.clone(), _pad1: self._pad1, fileflags: self.fileflags.clone(), globalf: self.globalf.clone(), build_commit_timestamp: self.build_commit_timestamp.clone(), build_hash: self.build_hash.clone(), filepath: self.filepath.clone(), colorspace_scene_linear_name: self.colorspace_scene_linear_name.clone(), colorspace_scene_linear_to_xyz: self.colorspace_scene_linear_to_xyz.clone(), _pad2: self._pad2.clone() }
    }
}
impl PartialEq for FileGlobal {
    fn eq(&self, other: &Self) -> bool {
        self.subvstr == other.subvstr && self.subversion == other.subversion && self.minversion == other.minversion && self.minsubversion == other.minsubversion && self._pad == other._pad && self.curscreen == other.curscreen && self.curscene == other.curscene && self.cur_view_layer == other.cur_view_layer && self._pad1 == other._pad1 && self.fileflags == other.fileflags && self.globalf == other.globalf && self.build_commit_timestamp == other.build_commit_timestamp && self.build_hash == other.build_hash && self.filepath == other.filepath && self.colorspace_scene_linear_name == other.colorspace_scene_linear_name && self.colorspace_scene_linear_to_xyz == other.colorspace_scene_linear_to_xyz && self._pad2 == other._pad2
    }
}
