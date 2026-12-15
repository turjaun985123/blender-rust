//! Rust conversion of upstream Blender file `intern/cycles/util/version.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/version.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const CYCLES_VERSION_MAJOR:u32=5;
pub const CYCLES_VERSION_MINOR:u32=3;
pub const CYCLES_VERSION_PATCH:u32=0;
pub const CYCLES_VERSION_STRING:&str="5.3.0";
pub fn cycles_version()->(u32,u32,u32){(CYCLES_VERSION_MAJOR,CYCLES_VERSION_MINOR,CYCLES_VERSION_PATCH)}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert_eq!(CYCLES_VERSION_STRING,format!("{}.{}.{}",CYCLES_VERSION_MAJOR,CYCLES_VERSION_MINOR,CYCLES_VERSION_PATCH));}}
