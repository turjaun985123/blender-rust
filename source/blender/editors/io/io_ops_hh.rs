//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_ops.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

pub const DECLARATIONS:&[&str]=&["ED_operatortypes_io"];
pub fn declaration_count()->usize{DECLARATIONS.len()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn one(){assert_eq!(declaration_count(),1);}}
