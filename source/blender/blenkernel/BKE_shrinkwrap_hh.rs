//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_shrinkwrap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Shrinkwrap boundary data, tree data and parameters. Omissions: BVH
//! queries and modifier deformation internals (intern/shrinkwrap.cc).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_shrinkwrap.hh";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, Debug, Default)]
pub struct ShrinkwrapBoundaryVertData { pub direction: Vec3, pub normal_plane: Vec3 }
#[derive(Clone, Debug, Default)]
pub struct ShrinkwrapBoundaryData {
    pub edge_is_boundary: Vec<bool>, pub tri_has_boundary: Vec<bool>,
    pub vert_boundary_id: Vec<i32>, pub boundary_verts: Vec<ShrinkwrapBoundaryVertData>,
}
impl ShrinkwrapBoundaryData {
    pub fn has_boundary(&self) -> bool { !self.edge_is_boundary.is_empty() }
}
#[derive(Clone, Debug, Default)]
pub struct ShrinkwrapTreeData {
    pub has_mesh: bool, pub has_bvh: bool, pub has_vert_tree: bool,
    pub faces: Vec<i32>, pub edges: Vec<[i32; 2]>, pub corner_edges: Vec<i32>,
    pub face_normals: Vec<Vec3>, pub vert_normals: Vec<Vec3>, pub corner_normals: Vec<Vec3>,
    pub sharp_faces: Vec<bool>, pub boundary: Option<ShrinkwrapBoundaryData>,
}
impl ShrinkwrapTreeData { pub fn free(&mut self) { *self = Self::default(); } }
/// shrinkType/shrinkMode values from DNA modifier types.
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: i16 = 0;
pub const MOD_SHRINKWRAP_PROJECT: i16 = 1;
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: i16 = 2;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: i16 = 3;
pub const MOD_SHRINKWRAP_ON_SURFACE: i8 = 0;
pub const MOD_SHRINKWRAP_INSIDE: i8 = 1;
pub const MOD_SHRINKWRAP_OUTSIDE: i8 = 2;
pub const MOD_SHRINKWRAP_OFFSET: i8 = 3;
/// Normals are needed for projection and for inside/outside/offset modes.
pub fn needs_normals(shrink_type: i32, shrink_mode: i32) -> bool {
    shrink_type == MOD_SHRINKWRAP_PROJECT as i32
        || shrink_mode != MOD_SHRINKWRAP_ON_SURFACE as i32
}
#[derive(Clone, Debug)]
pub struct ShrinkwrapParams {
    pub has_target: bool, pub has_aux_target: bool, pub invert_vertex_weights: bool,
    pub keep_distance: f32, pub shrink_type: i16, pub shrink_options: i8,
    pub shrink_mode: i8, pub projection_limit: f32, pub projection_axis: i8,
    pub subsurf_levels: i8,
}
impl Default for ShrinkwrapParams {
    fn default() -> Self { Self { has_target: false, has_aux_target: false,
        invert_vertex_weights: false, keep_distance: 0.05, shrink_type: 0,
        shrink_options: 0, shrink_mode: 0, projection_limit: 0.0,
        projection_axis: 0, subsurf_levels: 0 } }
}
/// Blend a vertex toward its shrinkwrap goal by vertex-group weight.
pub fn apply_weight(pos: Vec3, goal: Vec3, weight: f32, invert: bool) -> Vec3 {
    let w = if invert { 1.0 - weight } else { weight }.clamp(0.0, 1.0);
    [pos[0] + (goal[0] - pos[0]) * w, pos[1] + (goal[1] - pos[1]) * w,
     pos[2] + (goal[2] - pos[2]) * w]
}
/// Offset a surface point along its normal per shrink mode/distance.
pub fn snap_point_to_surface(mode: i32, hit_co: Vec3, hit_no: Vec3, goal_dist: f32) -> Vec3 {
    let sign = match mode { 1 => -1.0, _ => 1.0 }; // inside flips
    [hit_co[0] + hit_no[0] * goal_dist * sign, hit_co[1] + hit_no[1] * goal_dist * sign,
     hit_co[2] + hit_no[2] * goal_dist * sign]
}
/// Smooth normal: average of corner normals of a triangle, normalized.
pub fn compute_smooth_normal(corner_normals: &[Vec3; 3], fallback: Vec3) -> Vec3 {
    let mut n = [0.0f32; 3];
    for c in corner_normals { for i in 0..3 { n[i] += c[i]; } }
    let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
    if len <= f32::EPSILON { fallback } else { [n[0]/len, n[1]/len, n[2]/len] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn params_and_snap() {
        assert_eq!(ShrinkwrapParams::default().keep_distance, 0.05);
        assert!(needs_normals(1, 0) && !needs_normals(0, 0));
        assert_eq!(snap_point_to_surface(2, [0.0;3], [0.0,0.0,1.0], 0.5), [0.0,0.0,0.5]);
        assert_eq!(apply_weight([0.0;3], [2.0,0.0,0.0], 0.5, false), [1.0,0.0,0.0]);
    }
}
