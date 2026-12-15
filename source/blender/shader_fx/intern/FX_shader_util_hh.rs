//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_util.hh` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_util.hh";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";


// Upstream header is intentionally empty beyond the include guard
// (`#pragma once`); no symbols are declared.
pub const DECLARED_SYMBOLS: [&str; 0] = [];

#[cfg(test)]
mod tests { use super::*; #[test] fn empty() { assert!(DECLARED_SYMBOLS.is_empty()); } }
