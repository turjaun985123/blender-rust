//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_view3d_runtime.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! RegionView3D runtime state. Omissions: nodes eval-log storage and
//! GPU view render; matrices, tags and lock flags ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_view3d_runtime.hh";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial";


pub const RV3D_TAG_NAVIGATING: u8 = 1 << 0;
pub const RV3D_TAG_GPULIGHT_UPDATE: u8 = 1 << 1;
pub const RV3D_TAG_PAINTING: u8 = 1 << 2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionView3dViewLock(pub i8);
pub const RV3D_LOCK_ROTATION: RegionView3dViewLock = RegionView3dViewLock(1 << 0);
pub const RV3D_BOXVIEW: RegionView3dViewLock = RegionView3dViewLock(1 << 1);
pub const RV3D_BOXCLIP: RegionView3dViewLock = RegionView3dViewLock(1 << 2);
pub const RV3D_LOCK_LOCATION: RegionView3dViewLock = RegionView3dViewLock(1 << 3);
pub const RV3D_LOCK_ZOOM_AND_DOLLY: RegionView3dViewLock = RegionView3dViewLock(1 << 4);
#[derive(Clone, Debug, Default)]
pub struct RegionView3dRuntime {
    pub has_nodes_evaluation_log: bool,
    pub viewcamtexcofac: [f32; 4],
    pub viewmatob: [[f32; 4]; 4], pub persmatob: [[f32; 4]; 4],
    pub clip_local: [[f32; 4]; 6], pub twmat: [[f32; 4]; 4],
    pub tw_axis_min: [f32; 3], pub tw_axis_max: [f32; 3],
    pub tw_axis_matrix: [[f32; 3]; 3], pub twdrawflag: i16,
    pub viewlock: RegionView3dViewLock,
    pub ndof_rot_angle: f32, pub ndof_rot_axis: [f32; 3],
    pub has_view_render: bool, pub has_smooth_store: bool, pub has_smooth_timer: bool,
    pub tags: u8,
}
impl RegionView3dRuntime {
    pub fn new() -> Self { Self::default() }
    pub fn tag(&mut self, tag: u8) { self.tags |= tag; }
    pub fn untag(&mut self, tag: u8) { self.tags &= !tag; }
    pub fn is_navigating(&self) -> bool { self.tags & RV3D_TAG_NAVIGATING != 0 }
    pub fn lock_flags_get(&self) -> RegionView3dViewLock { self.viewlock }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tags() {
        let mut r = RegionView3dRuntime::new();
        r.tag(RV3D_TAG_NAVIGATING);
        assert!(r.is_navigating());
        r.untag(RV3D_TAG_NAVIGATING);
        assert!(!r.is_navigating());
    }
}
