//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerWin32.hh`.
//!
//! Windows NDOF manager declaration. RawInput is built into Windows,
//! so availability is unconditional; device events arrive through the
//! Win32 system instead of a manager-owned capture path.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 13;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `GHOST_NDOFManagerWin32` stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NdofManagerWin32 {
    pub system_id: u64,
}
impl NdofManagerWin32 {
    pub fn new(system_id: u64) -> Self {
        Self { system_id }
    }
    /// Always available: RawInput is part of Windows. This does not
    /// imply a device is plugged in or in use.
    pub fn available(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn always_available() {
        assert!(NdofManagerWin32::new(1).available());
    }
}
