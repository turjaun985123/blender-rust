//! Rust equivalent of upstream `source/blender/draw/engines/select/select_defines.hh` (write-only conversion, commit 7d892b4e).
//! Selection shader binding slots.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_defines.hh";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

pub const SELECT_DATA: i32 = 4;
pub const SELECT_ID_IN: i32 = 5;
pub const SELECT_ID_OUT: i32 = 6;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn slots() { assert_eq!([SELECT_DATA,SELECT_ID_IN,SELECT_ID_OUT],[4,5,6]); }
}
