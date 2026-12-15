//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerWin32.cc`.
//!
//! Windows NDOF manager: construction is a pass-through to the base
//! manager and `available()` is unconditionally true because RawInput
//! is built into Windows (device presence is a separate question).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerWin32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Base-manager state the constructor forwards to (subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NdofManagerBase {
    pub system_id: u64,
    pub device_known: bool,
    pub motion_event_pending: bool,
}

/// `GHOST_NDOFManagerWin32`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NdofManagerWin32 {
    pub base: NdofManagerBase,
}
impl NdofManagerWin32 {
    /// Constructor: base initialisation only, no platform setup.
    pub fn new(system_id: u64) -> Self {
        Self {
            base: NdofManagerBase { system_id, ..NdofManagerBase::default() },
        }
    }
    /// Whether multi-axis functionality is available via the OS/driver;
    /// does not imply a device is plugged in. Always true on Win32.
    pub fn available(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn construct_and_available() {
        let m = NdofManagerWin32::new(9);
        assert_eq!(m.base.system_id, 9);
        assert!(m.available());
    }
}
