//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_sdl.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_sdl.cc";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); linked SDL version query";

pub const STRUCT_NAME: &str = "bpy.app.sdl";
pub const STRUCT_DOC: &str = "This module contains information about SDL blender is linked against";
pub const FIELDS: &[(&str, &str)] = &[
    ("supported", "Boolean, True when Blender is built with SDL support"),
    ("version", "The SDL version as a tuple of 3 numbers"),
    ("version_string", "The SDL version formatted as a string"),
];
/// StructSequence: user instantiation disabled, pointer hash.
pub const N_IN_SEQUENCE: usize = 3;
pub const USER_CREATABLE: bool = false;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info { pub supported: bool, pub version: (i32, i32, i32), pub version_string: String }
/// SDL version number: major/minor/micro extracted by SDL macros
/// (major = v/1_000_000, minor = (v/1000)%1000, patch = v%1000).
pub fn decode_version(v: i32) -> (i32, i32, i32) { (v / 1_000_000, (v / 1000) % 1000, v % 1000) }
pub fn make_info(raw_version: Option<i32>) -> Info {
    match raw_version {
        Some(raw) => { let v = decode_version(raw);
            Info { supported: true, version: v, version_string: format_version(v) } }
        None => Info { supported: false, version: (0, 0, 0),
                        version_string: "Unknown".to_string() },
    }
}
pub fn format_version(v: (i32, i32, i32)) -> String { format!("{}.{}.{}", v.0, v.1, v.2) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fields() { assert_eq!(FIELDS.len(), N_IN_SEQUENCE); assert!(!USER_CREATABLE); }
    #[test] fn unsupported() { let i = make_info(None); assert_eq!(i.version, (0, 0, 0)); }
}
