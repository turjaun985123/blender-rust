//! Empty package marker (license header only in original).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/grease_pencil/__init__.py";
pub const ORIGINAL_LINES: u32 = 3;
pub const STATUS: &str = "written";

/// No symbols are defined by the original module.
pub const IS_EMPTY_PACKAGE: bool = true;
#[cfg(test)] mod tests{use super::*;#[test] fn empty(){assert!(IS_EMPTY_PACKAGE);}}
