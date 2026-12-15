//! Rust port of upstream Blender file `source/blender/blenlib/BLI_winstuff.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_winstuff.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 158;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Windows compatibility declarations. Types/constants are portable;
//! the functions are declared with Rust signatures and implemented in
//! the `intern/winstuff` port (real Win32 calls under
//! `cfg(target_os = "windows")`, honest `false` elsewhere).
//! Omissions: `opendir`/`readdir`/`closedir`/`dirname` C shim (use
//! `std::fs::read_dir` / `Path::parent`); the `dirent` layout is kept.

pub const R_OK: i32 = 4;
pub const W_OK: i32 = 2;
pub const F_OK: i32 = 0;
pub type ModeT = u32;

/// `S_ISREG` / `S_ISDIR` against `_S_IFREG`/`_S_IFDIR` mode bits.
pub const S_IFREG: u32 = 0o100_000;
pub const S_IFDIR: u32 = 0o040_000;
pub const fn s_isreg(mode: u32) -> bool { mode & S_IFREG == S_IFREG }
pub const fn s_isdir(mode: u32) -> bool { mode & S_IFDIR == S_IFDIR }

/// Directory entry shim layout (upstream `struct dirent`).
#[derive(Debug)]
pub struct Dirent {
    pub d_ino: i32,
    pub d_off: i32,
    pub d_reclen: u16,
    pub d_name: *mut core::ffi::c_char,
}

/// Quality-of-Service modes (Windows process QoS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(i32)]
pub enum QoSMode {
    #[default]
    Default = 0,
    High = 1,
    Eco = 2,
}
/// QoS precedence: higher wins (command line over job system).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum QoSPrecedence {
    Job = 0,
    CmdlineArg = 1,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants() {
        assert!(s_isreg(S_IFREG | 0o644));
        assert!(s_isdir(S_IFDIR | 0o755));
        assert!(QoSPrecedence::CmdlineArg > QoSPrecedence::Job);
        assert_eq!(QoSMode::Eco as i32, 2);
    }
}
