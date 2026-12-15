//! External `writefile.cc` API: write a `Main` to a `.blend` file or memfile.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_writefile.hh";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";

/// How stored paths are adjusted when saving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BloWritePathRemap {
    #[default]
    None = 0,
    /// Remap existing relative paths (default behaviour upstream).
    Relative = 1,
    /// Make all paths relative to the new location.
    RelativeAll = 2,
    /// Make all paths absolute.
    Absolute = 3,
}
impl BloWritePathRemap {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::None, 1 => Self::Relative, 2 => Self::RelativeAll, 3 => Self::Absolute, _ => return None })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlendThumbnail { pub width: i32, pub height: i32 }
impl BlendThumbnail {
    /// Bytes of the stored thumbnail block: two ints plus RGBA pixels.
    pub fn memsize(&self) -> usize {
        4 * (2 + (self.width.max(0) as usize) * (self.height.max(0) as usize))
    }
}

#[derive(Clone, Debug, Default)]
pub struct BlendFileWriteParams {
    pub remap_mode: BloWritePathRemap,
    /// Save `.blend1`, `.blend2`, ... backups.
    pub use_save_versions: bool,
    /// Restore paths after editing them (save-as-copy).
    pub use_save_as_copy: bool,
    pub use_userdef: bool,
    /// Writing a copy/paste buffer, not a regular blend file.
    pub is_copypaste_buffer: bool,
    pub thumb: Option<BlendThumbnail>,
}
impl BlendFileWriteParams {
    /// Paths are only rewritten in-place when not saving a copy.
    pub fn paths_kept(&self) -> bool { !self.use_save_as_copy }
}

/// Stand-ins implemented by the writefile conversion.
pub trait MainLike {}
pub trait ReportListLike { fn error(&mut self, msg: &str); }
pub trait MemFileLike { fn size(&self) -> usize; }

/// Backend seam for `BLO_write_file` / `BLO_write_file_mem`.
pub trait BlendFileWriter {
    type Main: MainLike;
    type Reports: ReportListLike;
    type MemFile: MemFileLike;
    fn blo_write_file(&mut self, main: &Self::Main, filepath: &str, write_flags: i32,
                      params: &BlendFileWriteParams, reports: &mut Self::Reports) -> bool;
    fn blo_write_file_mem(&mut self, main: &Self::Main, compare: Option<&Self::MemFile>,
                          current: &mut Self::MemFile, write_flags: i32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remap_round_trip_and_thumb_size() {
        assert_eq!(BloWritePathRemap::from_i32(2), Some(BloWritePathRemap::RelativeAll));
        assert_eq!(BloWritePathRemap::from_i32(9), None);
        assert_eq!(BlendThumbnail { width: 2, height: 3 }.memsize(), 4 * 8);
    }
}
