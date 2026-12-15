//! Script space operator registration; the deprecated space has no keymap.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_script/script_ops.cc";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Operator types registered for the script space, in registration order.
pub const REGISTERED_OPERATORS: &[&str] = &["SCRIPT_OT_python_file_run", "SCRIPT_OT_reload"];
pub fn script_operatortypes() -> &'static [&'static str] { REGISTERED_OPERATORS }
/// The script space is deprecated and needs no keymap: always empty.
pub fn script_keymap() -> &'static [&'static str] { &[] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn registration(){ assert_eq!(script_operatortypes().len(),2); assert!(script_keymap().is_empty()); }
}
