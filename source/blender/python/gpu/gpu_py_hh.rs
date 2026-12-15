//! Shared `gpu` Python declarations: enum tables and init guard.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// Primitive type identifiers, in `bpygpu_primtype_items` order. Values
/// are the `GPUPrimType` discriminants (POINTS=0 .. LINE_STRIP_ADJ=9,
/// NONE=10).
pub const PRIMTYPE_ITEMS: &[(i32, &str)] = &[
    (0, "POINTS"), (1, "LINES"), (2, "TRIS"), (3, "LINE_STRIP"),
    (4, "LINE_LOOP"), (5, "TRI_STRIP"), (6, "TRI_FAN"), (7, "LINES_ADJ"),
    (8, "TRIS_ADJ"), (9, "LINE_STRIP_ADJ"),
];
pub const PRIM_NONE: i32 = 10;
/// Data format identifiers. Values are `eGPUDataFormat` discriminants:
/// FLOAT=0, INT=2, UINT=3, UBYTE=4, UINT_24_8_DEPRECATED=5,
/// 10_11_11_REV=6 (HALF_FLOAT=1 is not exposed to Python).
pub const DATAFORMAT_ITEMS: &[(i32, &str)] = &[
    (0, "FLOAT"), (2, "INT"), (3, "UINT"), (4, "UBYTE"),
    (5, "UINT_24_8"), (6, "10_11_11_REV"),
];
pub const PYDOC_PRIMTYPE_LITERAL: &str = "Literal['POINTS', 'LINES', 'TRIS', \
    'LINE_STRIP', 'LINE_LOOP', 'TRI_STRIP', 'TRI_FAN', 'LINES_ADJ', \
    'TRIS_ADJ', 'LINE_STRIP_ADJ']";
pub const PYDOC_DATAFORMAT_LITERAL: &str = "Literal['FLOAT', 'INT', 'UINT', \
    'UBYTE', 'UINT_24_8', '10_11_11_REV']";
pub const NOT_INIT_ERROR: &str = "GPU functions for drawing requires the gpu \
    module to be initialized. See gpu.init.";

/// `bpygpu_is_init_or_error()` plus its OBJ/INT macro forms: object
/// returning callers fail with null, int returning callers with -1.
pub fn is_init_or_error(gpu_is_init: bool) -> Result<(), &'static str> {
    if gpu_is_init { Ok(()) } else { Err(NOT_INIT_ERROR) }
}
pub fn is_init_or_error_int(gpu_is_init: bool) -> i32 {
    if gpu_is_init { 0 } else { -1 }
}
pub fn primtype_value(id: &str) -> Option<i32> {
    PRIMTYPE_ITEMS.iter().find(|(_, n)| *n == id).map(|(v, _)| *v)
}
pub fn dataformat_value(id: &str) -> Option<i32> {
    DATAFORMAT_ITEMS.iter().find(|(_, n)| *n == id).map(|(v, _)| *v)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn enums() {
        assert_eq!(primtype_value("TRIS"), Some(2));
        assert_eq!(primtype_value("NONE"), None);
        assert_eq!(dataformat_value("UBYTE"), Some(4));
        assert_eq!(dataformat_value("10_11_11_REV"), Some(6));
        assert!(is_init_or_error(true).is_ok());
        assert_eq!(is_init_or_error_int(false), -1);
    }
}
