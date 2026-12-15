//! Rust port of `source/blender/freestyle/intern/system/FreestyleConfig.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/FreestyleConfig.h";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";
pub type Uint=u32; pub type Ushort=u16; pub type Ulong=u64; pub type Uchar=u8;
#[cfg(windows)] pub const DIR_SEP:&str="\\"; #[cfg(not(windows))] pub const DIR_SEP:&str="/";
#[cfg(windows)] pub const PATH_SEP:&str=";"; #[cfg(not(windows))] pub const PATH_SEP:&str=":";
#[cfg(test)] mod tests{use super::*;#[test] fn sep(){assert!(!DIR_SEP.is_empty());}}
