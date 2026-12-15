//! Header-only Python version compatibility defines.
//!
//! Logic modelled over stand-in records. The CPython C-API runtime is a
//! named omission in `STATUS`; no upstream C++ is copied. This header is
//! intentionally outside the `blender` namespace upstream, since it
//! replaces Python functions in the global namespace.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/python_compat.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// Python 3.14 renamed these; older versions alias the new names to the
/// private spellings. `0x030e0000` is 3.14.0 in `PY_VERSION_HEX` form.
pub const PY_3_14_HEX: u32 = 0x030e_0000;
pub fn hash_pointer_name(py_version_hex: u32) -> &'static str {
    if py_version_hex < PY_3_14_HEX { "_Py_HashPointer" } else { "Py_HashPointer" }
}
pub fn thread_state_get_unchecked_name(py_version_hex: u32) -> &'static str {
    if py_version_hex < PY_3_14_HEX { "_PyThreadState_UncheckedGet" }
    else { "PyThreadState_GetUnchecked" }
}
/// `_PyArg_CheckPositional` was removed in Python 3.13 and is provided
/// locally; see the `.cc` companion for the implementation.
pub const CHECK_POSITIONAL_REMOVED_IN: (u32, u32) = (3, 13);
pub fn check_positional_is_local() -> bool { true }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn aliases() {
        assert_eq!(hash_pointer_name(0x030d_0000), "_Py_HashPointer");
        assert_eq!(hash_pointer_name(PY_3_14_HEX), "Py_HashPointer");
        assert_eq!(thread_state_get_unchecked_name(0x030c_0000),
                   "_PyThreadState_UncheckedGet");
        assert_eq!(thread_state_get_unchecked_name(0x030f_0000),
                   "PyThreadState_GetUnchecked");
    }
}
