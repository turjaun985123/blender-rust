//! Rust port of `source/blender/freestyle/intern/system/Cast.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Cast.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";
pub fn cast<T,U:From<T>>(v:T)->U{U::from(v)}
pub fn try_cast<T,U:TryFrom<T>>(v:T)->Result<U,U::Error>{U::try_from(v)}
#[cfg(test)] mod tests{use super::*;#[test] fn c(){assert_eq!(cast::<i32,i64>(3),3);}}
