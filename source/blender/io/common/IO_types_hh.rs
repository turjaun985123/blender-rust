//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_types.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_types.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// Opaque handle used to hide an Alembic archive reader or USD stage
/// reader behind a C-facing pointer. The payload is never inspected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheArchiveHandle {
    pub unused: i32,
}

/// Opaque handle used to hide an Alembic object reader or USD prim
/// reader (or a subclass) behind a C-facing pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheReader {
    pub unused: i32,
}
