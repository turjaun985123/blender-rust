//! Rust port of upstream `source/blender/blenkernel/intern/view3d_runtime.cc`.
//! Runtime-only 3D-view region state: the extra view-lock flags OR-ed with
//! the DNA-stored flags when queried.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/view3d_runtime.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// View-lock bits (`eRegionView3D_ViewLock` in DNA_view3d_types.h).
pub const RV3D_LOCK_ROTATION: u8 = 1 << 0;
pub const RV3D_BOXVIEW: u8 = 1 << 1;
pub const RV3D_BOXCLIP: u8 = 1 << 2;
pub const RV3D_LOCK_LOCATION: u8 = 1 << 3;
pub const RV3D_LOCK_ZOOM_AND_DOLLY: u8 = 1 << 4;
pub const RV3D_LOCK_ANY_TRANSFORM: u8 =
    RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION | RV3D_LOCK_ZOOM_AND_DOLLY;
/// Quad-view initialisation marker (`eRegionView3D_ViewLockQuad`).
pub const RV3D_VIEWLOCK_INIT: u8 = 1 << 7;

/// Runtime part of a 3D-view region. Upstream it also owns the node
/// evaluation log; here that is a plain entry count so this file stays
/// self-contained.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionView3DRuntime {
    pub viewlock: u8,
    pub eval_log_entries: usize,
}

impl RegionView3DRuntime {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear_eval_log(&mut self) {
        self.eval_log_entries = 0;
    }
}

/// The `RegionView3D` fields this file reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionView3D {
    pub viewlock: u8,
    pub viewlock_quad: u8,
    pub runtime: RegionView3DRuntime,
}

/// Effective lock flags: DNA flags combined with runtime-imposed flags.
pub fn region_view3d_lock_flags_get(rv3d: &RegionView3D) -> u8 {
    rv3d.viewlock | rv3d.runtime.viewlock
}

impl RegionView3D {
    pub fn lock_flags(&self) -> u8 {
        region_view3d_lock_flags_get(self)
    }
    pub fn is_rotation_locked(&self) -> bool {
        self.lock_flags() & RV3D_LOCK_ROTATION != 0
    }
    pub fn is_location_locked(&self) -> bool {
        self.lock_flags() & RV3D_LOCK_LOCATION != 0
    }
    pub fn is_zoom_locked(&self) -> bool {
        self.lock_flags() & RV3D_LOCK_ZOOM_AND_DOLLY != 0
    }
    pub fn is_any_transform_locked(&self) -> bool {
        self.lock_flags() & RV3D_LOCK_ANY_TRANSFORM != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_flags_are_or_of_dna_and_runtime() {
        let mut rv = RegionView3D::default();
        assert_eq!(region_view3d_lock_flags_get(&rv), 0);
        rv.viewlock = RV3D_LOCK_ROTATION;
        rv.runtime.viewlock = RV3D_LOCK_LOCATION | RV3D_BOXVIEW;
        assert_eq!(
            region_view3d_lock_flags_get(&rv),
            RV3D_LOCK_ROTATION | RV3D_LOCK_LOCATION | RV3D_BOXVIEW
        );
        assert!(rv.is_rotation_locked() && rv.is_location_locked());
        assert!(!rv.is_zoom_locked());
        assert!(rv.is_any_transform_locked());
    }

    #[test]
    fn any_transform_mask_matches_dna() {
        assert_eq!(RV3D_LOCK_ANY_TRANSFORM, 0b1_1001);
    }
}
