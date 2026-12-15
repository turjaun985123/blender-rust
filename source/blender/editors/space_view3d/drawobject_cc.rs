//! Placeholder translation unit. The original only declares two
//! globals behind the (never enabled in-tree) camera-border hack
//! preprocessor guard; with the guard off it contributes nothing.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/drawobject.cc";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

/// Whether the camera-border hack globals exist in this build.
pub const VIEW3D_CAMERA_BORDER_HACK: bool = false;

/// State of the hack when enabled: border colour and its test flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraBorderHack {
    pub col: [u8; 3],
    pub test: bool,
}

impl CameraBorderHack {
    /// The globals as declared: zeroed colour, test flag cleared.
    pub const fn declared() -> Self {
        Self { col: [0; 3], test: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hack_is_off_and_zeroed() {
        assert!(!VIEW3D_CAMERA_BORDER_HACK);
        assert_eq!(CameraBorderHack::declared(), CameraBorderHack::default());
    }
}
