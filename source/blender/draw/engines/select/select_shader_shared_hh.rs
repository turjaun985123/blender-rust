//! Rust equivalent of upstream `source/blender/draw/engines/select/select_shader_shared.hh` (write-only conversion, commit 7d892b4e).
//! Host/shader shared selection mode + info uniform layout.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Matches eV3DSelectMode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SelectType { SelectAll = 0, SelectPickAll = 1, SelectPickNearest = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SelectInfoData {
    pub cursor: [i32; 2],
    pub mode: u32,
    /// Circular radius around cursor; 0 = no radius check.
    pub radius: i32,
}
pub const SELECT_INFO_DATA_BYTES: usize = 16;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn layout() {
        assert_eq!(std::mem::size_of::<SelectInfoData>(), SELECT_INFO_DATA_BYTES);
        assert_eq!(SelectType::SelectPickNearest as u32, 2);
    }
}
