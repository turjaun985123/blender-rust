//! C-API logging declarations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/logging.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/logging.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicBool,AtomicI32,Ordering};
pub static LOGGING_INITIALISED:AtomicBool=AtomicBool::new(false);
pub static LOGGING_VERBOSITY:AtomicI32=AtomicI32::new(0);
pub fn verbosity()->i32{LOGGING_VERBOSITY.load(Ordering::SeqCst)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn decl(){let _=verbosity();}}
