//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/intern/BLI_colorspace.cc` (upstream commit
//! 7d892b4e): definitions and default values of the
//! `blender::colorspace` globals declared in `BLI_colorspace.hh`.
//!
//! Upstream these are plain mutable globals, initialized later by color
//! management from the OpenColorIO config; until then scene linear
//! defaults to Rec.709 (identity Rec.709 matrices,
//! `scene_linear_is_rec709 = true`, all other matrices zero, Rec.709
//! luma coefficients). Here the same state lives behind a [`Mutex`] so
//! the defaults and the later re-initialization are both expressible
//! without `unsafe`. The [`Colorspace`] struct mirrors the one in the
//! `BLI_colorspace.hh` conversion; the two should merge when the tree
//! is wired into modules.

use std::sync::{Mutex, MutexGuard};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_colorspace.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `float3`.
pub type Float3 = [f32; 3];

/// Upstream `float3x3`: three column vectors.
pub type Float3x3 = [Float3; 3];

const IDENTITY: Float3x3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const ZERO: Float3x3 = [[0.0; 3]; 3];

/// The `blender::colorspace` globals, one field per upstream variable.
/// See `BLI_colorspace.hh` for the per-field documentation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colorspace {
    pub luma_coefficients: Float3,
    pub scene_linear_to_xyz: Float3x3,
    pub xyz_to_scene_linear: Float3x3,
    pub scene_linear_to_aces: Float3x3,
    pub aces_to_scene_linear: Float3x3,
    pub scene_linear_to_acescg: Float3x3,
    pub acescg_to_scene_linear: Float3x3,
    pub scene_linear_to_rec709: Float3x3,
    pub rec709_to_scene_linear: Float3x3,
    pub scene_linear_to_rec2020: Float3x3,
    pub rec2020_to_scene_linear: Float3x3,
    pub scene_linear_is_rec709: bool,
}

impl Colorspace {
    /// The upstream static-initialization values: Rec.709 scene linear
    /// until color management installs the OpenColorIO-derived values.
    pub const fn defaults() -> Self {
        Colorspace {
            // Rec.709 luma coefficients.
            luma_coefficients: [0.2126, 0.7152, 0.0722],
            scene_linear_to_xyz: ZERO,
            xyz_to_scene_linear: ZERO,
            scene_linear_to_aces: ZERO,
            aces_to_scene_linear: ZERO,
            scene_linear_to_acescg: ZERO,
            acescg_to_scene_linear: ZERO,
            scene_linear_to_rec709: IDENTITY,
            rec709_to_scene_linear: IDENTITY,
            scene_linear_to_rec2020: ZERO,
            rec2020_to_scene_linear: ZERO,
            scene_linear_is_rec709: true,
        }
    }
}

impl Default for Colorspace {
    fn default() -> Self {
        Self::defaults()
    }
}

/// The process-wide colorspace state (the upstream globals).
static COLORSPACE: Mutex<Colorspace> = Mutex::new(Colorspace::defaults());

/// Lock the colorspace state for reading or for the color-management
/// re-initialization that upstream performs by assigning the globals.
pub fn colorspace() -> MutexGuard<'static, Colorspace> {
    COLORSPACE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Snapshot of the current colorspace state.
pub fn colorspace_snapshot() -> Colorspace {
    *colorspace()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_upstream_statics() {
        let cs = Colorspace::defaults();
        assert_eq!(cs.luma_coefficients, [0.2126, 0.7152, 0.0722]);
        assert_eq!(cs.scene_linear_to_rec709, IDENTITY);
        assert_eq!(cs.rec709_to_scene_linear, IDENTITY);
        assert!(cs.scene_linear_is_rec709);
        assert_eq!(cs.scene_linear_to_xyz, ZERO);
        assert_eq!(cs.xyz_to_scene_linear, ZERO);
        assert_eq!(cs.scene_linear_to_rec2020, ZERO);
        assert_eq!(cs.rec2020_to_scene_linear, ZERO);
        assert_eq!(cs.scene_linear_to_aces, ZERO);
        assert_eq!(cs.aces_to_scene_linear, ZERO);
        assert_eq!(cs.scene_linear_to_acescg, ZERO);
        assert_eq!(cs.acescg_to_scene_linear, ZERO);
    }

    #[test]
    fn global_state_is_mutable_through_lock() {
        // Exercise the lock without depending on test execution order:
        // restore whatever was there before.
        let before = colorspace_snapshot();
        colorspace().scene_linear_is_rec709 = !before.scene_linear_is_rec709;
        assert_eq!(
            colorspace_snapshot().scene_linear_is_rec709,
            !before.scene_linear_is_rec709
        );
        *colorspace() = before;
        assert_eq!(colorspace_snapshot(), before);
    }
}
