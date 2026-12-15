//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fileops_types.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fileops_types.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

//! Directory-listing entry types (`direntry`, `dirlink`) and the
//! fixed column widths used when formatting them. The C `struct stat`
//! member becomes [`std::fs::Metadata`] (plus the raw mode bits).

use std::path::PathBuf;

pub const FILELIST_DIRENTRY_SIZE_LEN: usize = 16;
pub const FILELIST_DIRENTRY_MODE_LEN: usize = 4;
pub const FILELIST_DIRENTRY_OWNER_LEN: usize = 16;
pub const FILELIST_DIRENTRY_TIME_LEN: usize = 8;
pub const FILELIST_DIRENTRY_DATE_LEN: usize = 16;

/// POSIX mode bits (`mode_t`; `unsigned int` on Windows upstream).
pub type ModeT = u32;

/// One directory entry (`struct direntry`).
#[derive(Clone, Debug)]
pub struct DirEntry {
    /// `type`: the `st_mode` bits (0 when stat failed).
    pub type_: ModeT,
    /// `relname`: name relative to the listed directory.
    pub relname: String,
    /// `path`: full path.
    pub path: PathBuf,
    /// `s`: stat data, when available.
    pub stat: Option<std::fs::Metadata>,
}

impl DirEntry {
    pub fn is_dir(&self) -> bool {
        self.type_ & 0o170000 == 0o040000
    }
    pub fn is_reg(&self) -> bool {
        self.type_ & 0o170000 == 0o100000
    }
}

/// Name node used while building a listing (`struct dirlink`, a
/// `ListBase` link). Rust ownership replaces next/prev pointers.
#[derive(Clone, Debug, Default)]
pub struct DirLink {
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn widths_and_type_bits() {
        assert_eq!(FILELIST_DIRENTRY_SIZE_LEN, 16);
        let e = DirEntry {
            type_: 0o040755,
            relname: ".".into(),
            path: PathBuf::from("/tmp/."),
            stat: None,
        };
        assert!(e.is_dir() && !e.is_reg());
    }
}
