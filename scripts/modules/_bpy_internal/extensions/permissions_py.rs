//! Extension permission names (for translation pickup).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/permissions.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

pub const PERMISSIONS:&[&str]=&["camera","clipboard","files","microphone","network"];
#[cfg(test)] mod tests{use super::*;#[test] fn table(){assert_eq!(PERMISSIONS.len(),5);assert!(PERMISSIONS.contains(&"network"));}}
