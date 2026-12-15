//! Rust port of `source/blender/freestyle/intern/view_map/AutoPtrHelper.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/AutoPtrHelper.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";
pub type AutoPtr<T>=Box<T>;
pub fn make_auto_ptr<T>(v:T)->AutoPtr<T>{Box::new(v)}
#[cfg(test)] mod tests{use super::*;#[test] fn ap(){assert_eq!(*make_auto_ptr(3),3);}}
