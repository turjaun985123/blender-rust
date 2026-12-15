//! Rust port of `source/blender/freestyle/intern/system/Precision.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Precision.h";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";
pub type Real=f64;
pub const M_EPSILON:Real=0.00000001;
#[cfg(test)] mod tests{use super::*;#[test] fn eps(){assert_eq!(M_EPSILON,1e-8);}}
