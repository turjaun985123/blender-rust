//! `bpy.app.alembic` struct sequence.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_alembic.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing) (PyStructSequence); Alembic library version query";

pub const STRUCT_NAME: &str = "bpy.app.alembic";
pub const STRUCT_DOC: &str =
    "This module contains information about Alembic blender is linked against";
pub const FIELDS: &[(&str, &str)] = &[
    ("supported", "Boolean, True when Blender is built with Alembic support"),
    ("version", "The Alembic version as a tuple of 3 numbers"),
    ("version_string", "The Alembic version formatted as a string"),
];
/// Instances cannot be created by users (`tp_init`/`tp_new` cleared);
/// identity hash is used so `set(sys.modules)` works.
pub const USER_CREATABLE: bool = false;

#[derive(Debug, Clone, PartialEq)]
pub struct AppAlembicInfo {
    pub supported: bool,
    pub version: (i32, i32, i32),
    pub version_string: String,
}
/// `ABC_get_version()` packs major*10000 + minor*100 + patch.
/// Without Alembic: `(False, (0, 0, 0), "Unknown")`.
pub fn make_alembic_info(packed_version: Option<i32>) -> AppAlembicInfo {
    match packed_version {
        Some(v) => {
            let major = v / 10000;
            let minor = (v / 100) - (major * 100);
            let patch = v - ((v / 100) * 100);
            AppAlembicInfo {
                supported: true,
                version: (major, minor, patch),
                version_string: format!("{major:2}, {minor:2}, {patch:2}"),
            }
        }
        None => AppAlembicInfo {
            supported: false, version: (0, 0, 0),
            version_string: "Unknown".to_string(),
        },
    }
}
pub fn bpy_app_alembic_struct(packed_version: Option<i32>) -> AppAlembicInfo {
    make_alembic_info(packed_version)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn version_unpack() {
        let info = make_alembic_info(Some(10805));
        assert!(info.supported);
        assert_eq!(info.version, (1, 8, 5));
        assert_eq!(info.version_string, " 1,  8,  5");
        assert_eq!(make_alembic_info(None).version_string, "Unknown");
        assert_eq!(FIELDS.len(), 3);
    }
}
