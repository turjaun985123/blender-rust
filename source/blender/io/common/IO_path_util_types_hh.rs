//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_path_util_types.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_path_util_types.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// Method used to reference paths; equivalent of the Python
/// `bpy_extras.io_utils.path_reference_mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PathReferenceMode {
    /// Relative paths with subdirectories only.
    Auto = 0,
    /// Always write absolute paths.
    Absolute = 1,
    /// Write relative paths where possible.
    Relative = 2,
    /// Match absolute/relative setting with the input path.
    Match = 3,
    /// Filename only.
    Strip = 4,
    /// Copy the file to the destination path.
    Copy = 5,
}
impl PathReferenceMode {
    pub fn from_int(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Auto, 1 => Self::Absolute, 2 => Self::Relative,
            3 => Self::Match, 4 => Self::Strip, 5 => Self::Copy,
            _ => return None,
        })
    }
}
