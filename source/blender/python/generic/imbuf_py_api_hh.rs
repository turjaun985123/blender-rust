//! `imbuf` module entry points.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/imbuf_py_api.hh";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const MODULE_NAME: &str = "imbuf";
pub const TYPES_MODULE_NAME: &str = "imbuf.types";
pub const TYPE_NAME: &str = "ImBuf";

/// Stand-in image record referenced by the wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImBufRecord { pub x: i32, pub y: i32, pub freed: bool }

/// Wrapper holding the (possibly freed) image.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PyImBuf { pub ibuf: Option<ImBufRecord>, pub buffer_users: i32 }
impl PyImBuf {
    /// `BPy_ImBuf_FromPyObject`: the image, or an error when freed.
    pub fn from_py_object(&self) -> Result<&ImBufRecord, String> {
        self.ibuf.as_ref().filter(|b| !b.freed)
            .ok_or_else(|| format!("ImBuf data of type {TYPE_NAME} has been freed"))
    }
    pub fn is_valid(&self) -> bool { self.from_py_object().is_ok() }
}
/// `BPyInit_imbuf()` registers the module and its `types` submodule.
pub fn init_imbuf() -> [&'static str; 2] { [MODULE_NAME, TYPES_MODULE_NAME] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn freed_errors() {
        let mut p = PyImBuf::default();
        assert!(p.from_py_object().is_err());
        p.ibuf = Some(ImBufRecord { x: 4, y: 2, freed: false });
        assert_eq!(p.from_py_object().unwrap().x, 4);
        assert_eq!(init_imbuf(), ["imbuf", "imbuf.types"]);
    }
}
