//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_opensubdiv.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_opensubdiv.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); linked OpenSubdiv version query";

pub const STRUCT_NAME: &str = "bpy.app.opensubdiv";
pub const STRUCT_DOC: &str = "This module contains information about OpenSubdiv blender is linked against";
pub const FIELDS: &[(&str, &str)] = &[
    ("supported", "Boolean, True when Blender is built with OpenSubdiv support"),
    ("version", "The OpenSubdiv version as a tuple of 3 numbers"),
    ("version_string", "The OpenSubdiv version formatted as a string"),
];
/// StructSequence: user instantiation disabled, pointer hash.
pub const N_IN_SEQUENCE: usize = 3;
pub const USER_CREATABLE: bool = false;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info { pub supported: bool, pub version: (i32, i32, i32), pub version_string: String }
/// Decimal-packed version: major = v/10000, minor = (v/100)%100, patch = v%100.
pub fn decode_version(v: i32) -> (i32, i32, i32) { (v / 10000, (v / 100) % 100, v % 100) }
pub fn make_info(raw_version: Option<i32>) -> Info {
    match raw_version {
        Some(raw) => { let v = decode_version(raw);
            Info { supported: true, version: v, version_string: format_version(v) } }
        None => Info { supported: false, version: (0, 0, 0),
                        version_string: "Unknown".to_string() },
    }
}
pub fn format_version(v: (i32, i32, i32)) -> String { format!("{:2}, {:2}, {:2}", v.0, v.1, v.2) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fields() { assert_eq!(FIELDS.len(), N_IN_SEQUENCE); assert!(!USER_CREATABLE); }
    #[test] fn unsupported() { let i = make_info(None); assert_eq!(i.version, (0, 0, 0)); }
}
