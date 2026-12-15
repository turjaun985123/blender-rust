//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_ocio.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_ocio.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); linked OpenColorIO version query";

pub const STRUCT_NAME: &str = "bpy.app.ocio";
pub const STRUCT_DOC: &str = "This module contains information about OpenColorIO blender is linked against";
pub const FIELDS: &[(&str, &str)] = &[
    ("supported", "Boolean, True when Blender is built with OpenColorIO support"),
    ("version", "The OpenColorIO version as a tuple of 3 numbers"),
    ("version_string", "The OpenColorIO version formatted as a string"),
];
/// StructSequence: user instantiation disabled, pointer hash.
pub const N_IN_SEQUENCE: usize = 3;
pub const USER_CREATABLE: bool = false;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info { pub supported: bool, pub version: (i32, i32, i32), pub version_string: String }
/// OCIO reports major/minor/patch directly; packed here for one shape.
/// Decimal-packed version: major = v/10000, minor = (v/100)%100, patch = v%100.
pub fn decode_version(v: i32) -> (i32, i32, i32) { (v / 10000, (v / 100) % 100, v % 100) }
/// Always supported upstream (no unsupported branch); `None` never occurs.
pub fn make_info(raw_version: Option<i32>) -> Info {
    match raw_version {
        Some(raw) => { let v = decode_version(raw);
            Info { supported: true, version: v, version_string: format_version(v) } }
        None => Info { supported: true, version: (0, 0, 0),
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
