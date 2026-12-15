//! Rust port of upstream Blender file `source/blender/blenlib/BLI_timer.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_timer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Timer registry declarations (implementation in `intern/BLI_timer.cc`).
//! A callback returns < 0 to be removed, or >= 0 to run again after that
//! many seconds.

/// Timer callback: `(uuid, user_data) -> next interval in seconds`.
/// In Rust the user data is owned by the registry entry (see the `.cc`
/// port); this alias documents the upstream C signature shape.
pub type BliTimerFunc = fn(uuid: usize, user_data: *mut std::ffi::c_void) -> f64;
/// Frees the user data of a timer being removed.
pub type BliTimerDataFree = fn(uuid: usize, user_data: *mut std::ffi::c_void);

/// One registered timer as seen by callers of the registry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimerInfo {
    pub uuid: usize,
    pub next_time: f64,
    pub persistent: bool,
    pub tag_removal: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn info_fields() {
        let t = TimerInfo { uuid: 7, next_time: 1.5, persistent: true, tag_removal: false };
        assert_eq!(t.uuid, 7);
    }
}
