//! Shared `gpu` Python enum tables and the init guard.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied. Naming: `bpygpu_` local, `BPyGPU` public.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_is_init)";

/// `bpygpu_primtype_items`, terminated by `{0, nullptr}` upstream.
pub const PRIMTYPE_ITEMS: &[(i32, &str)] = &[
    (0, "POINTS"), (1, "LINES"), (2, "TRIS"), (3, "LINE_STRIP"),
    (4, "LINE_LOOP"), (5, "TRI_STRIP"), (6, "TRI_FAN"), (7, "LINES_ADJ"),
    (8, "TRIS_ADJ"), (9, "LINE_STRIP_ADJ"),
];
/// `bpygpu_dataformat_items`. Note the gaps: HALF_FLOAT (1) and
/// 2_10_10_10_REV (7) are not exposed.
pub const DATAFORMAT_ITEMS: &[(i32, &str)] = &[
    (0, "FLOAT"), (2, "INT"), (3, "UINT"), (4, "UBYTE"),
    (5, "UINT_24_8"), (6, "10_11_11_REV"),
];
pub fn find_id_from_value(items: &[(i32, &str)], value: i32) -> Option<&'static str> {
    items.iter().find(|(v, _)| *v == value).map(|(_, n)| *n)
}
pub fn find_value_from_id(items: &[(i32, &str)], id: &str) -> Option<i32> {
    items.iter().find(|(_, n)| *n == id).map(|(v, _)| *v)
}
pub const NOT_INIT_ERROR: &str = "GPU functions for drawing requires the gpu \
    module to be initialized. See gpu.init.";
/// Raises `SystemError` upstream when the GPU is not initialized.
pub fn is_init_or_error(gpu_is_init: bool) -> Result<(), &'static str> {
    if gpu_is_init { Ok(()) } else { Err(NOT_INIT_ERROR) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tables() {
        assert_eq!(find_id_from_value(PRIMTYPE_ITEMS, 9), Some("LINE_STRIP_ADJ"));
        assert_eq!(find_value_from_id(DATAFORMAT_ITEMS, "UINT_24_8"), Some(5));
        assert_eq!(find_id_from_value(DATAFORMAT_ITEMS, 1), None);
        assert!(is_init_or_error(false).is_err());
    }
}
