//! Brush entry-point declarations (header): CursorSampleResult plus every do_* brush.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/brushes.hh";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length_squared(a: Vec3) -> f32 { dot(a, a) }
pub fn length(a: Vec3) -> f32 { length_squared(a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a); if l > 0.0 { scale(a, 1.0/l) } else { [0.0; 3] }
}
pub fn is_zero(a: Vec3) -> bool { a == [0.0; 3] }
/// Rotate `v` around unit `axis` by `angle` radians (Rodrigues).
pub fn rotate_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhKind { Mesh, Grids, BMesh }
#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub translations: Vec<Vec3>,
}
/// Apply translations scaled per-vertex by factors (clip/lock upstream).
pub fn apply_translations(positions: &mut [Vec3], translations: &[Vec3], factors: &[f32]) {
    for i in 0..positions.len().min(translations.len()) {
        let f = factors.get(i).copied().unwrap_or(1.0);
        positions[i] = add(positions[i], scale(translations[i], f));
    }
}
pub fn scale_factors(factors: &mut [f32], s: f32) { for f in factors { *f *= s; } }

/// Stand-ins for the forward-declared upstream types.
#[derive(Clone, Copy, Debug, Default)] pub struct Brush;
#[derive(Clone, Copy, Debug, Default)] pub struct Depsgraph;
#[derive(Clone, Copy, Debug, Default)] pub struct Paint;
#[derive(Clone, Copy, Debug, Default)] pub struct Scene;
#[derive(Clone, Copy, Debug, Default)] pub struct Sculpt;
#[derive(Clone, Copy, Debug, Default)] pub struct StrokeCache;
#[derive(Clone, Copy, Debug, Default)] pub struct SculptSession;
#[derive(Clone, Copy, Debug, Default)] pub struct Object;
pub type NodeMask = Vec<usize>;
pub type Mat4 = [[f32; 4]; 4];
/// Result of BVH queries for a brush's affected nodes; planar brushes also
/// carry the plane center/normal from the original cursor position.
#[derive(Clone, Debug, Default)]
pub struct CursorSampleResult {
    pub node_mask: NodeMask,
    pub plane_center: Option<Vec3>,
    pub plane_normal: Option<Vec3>,
}
impl CursorSampleResult {
    pub fn nodes_only(node_mask: NodeMask) -> Self {
        Self { node_mask, plane_center: None, plane_normal: None } }
    pub fn planar(node_mask: NodeMask, center: Vec3, normal: Vec3) -> Self {
        Self { node_mask, plane_center: Some(center), plane_normal: Some(normal) } }
    pub fn is_empty(&self) -> bool { self.node_mask.is_empty() }
}
/// Every brush entry point declared upstream. Implementations live in the
/// sibling modules; plane brushes take the sampled plane explicitly, smooth
/// brushes take an explicit strength, topology rake an explicit strength.
pub trait Brushes {
    fn do_clay_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_clay_strips_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object,
        m: &NodeMask, plane_normal: Vec3, plane_center: Vec3);
    fn do_clay_thumb_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_crease_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_blob_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_bmesh_topology_rake_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object,
        m: &NodeMask, strength: f32);
    fn do_displacement_eraser_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_displacement_smear_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_draw_face_sets_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    /// A simple normal-direction displacement.
    fn do_draw_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    /// Normal displacement from image texture RGB/XYZ values.
    fn do_draw_vector_displacement_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_draw_sharp_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_elastic_deform_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_enhance_details_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_plane_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask,
        plane_normal: Vec3, plane_center: Vec3);
    fn do_grab_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_gravity_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_inflate_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_layer_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    /// Modifies mask values instead of position.
    fn do_mask_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_multiplane_scrape_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn multiplane_scrape_preview_draw(&mut self, gpuattr: u32, brush: &Brush,
        ss: &SculptSession, outline_col: [f32; 3], outline_alpha: f32);
    fn do_pinch_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_nudge_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_relax_face_sets_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_rotate_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_scene_project_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    /// Smooth positions with neighboring vertices.
    fn do_smooth_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask,
        brush_strength: f32);
    /// Smooth mask values with neighboring vertices.
    fn do_smooth_mask_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask,
        brush_strength: f32);
    fn do_snake_hook_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_surface_smooth_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_thumb_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_topology_slide_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
    fn do_topology_relax_brush(&mut self, d: &Depsgraph, sd: &Sculpt, ob: &mut Object, m: &NodeMask);
}
pub mod clay_strips {
    use super::*;
    pub trait ClayStrips {
        fn calc_local_matrix(&self, brush: &Brush, cache: &StrokeCache,
            plane_normal: Vec3, plane_center: Vec3, flip: bool) -> Mat4;
        fn calc_node_mask(&self, d: &Depsgraph, ob: &Object, brush: &Brush)
            -> CursorSampleResult;
    }
}
pub mod plane {
    use super::*;
    pub trait Plane {
        fn calc_node_mask(&self, d: &Depsgraph, ob: &Object, brush: &Brush)
            -> CursorSampleResult;
    }
}
/// Free function declared beside the clay thumb brush.
pub trait ClayThumbPressure {
    fn clay_thumb_get_stabilized_pressure(&self, cache: &StrokeCache) -> f32;
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn planar_result() {
        let r = CursorSampleResult::planar(vec![1,2],[0.0;3],[0.0,0.0,1.0]);
        assert!(!r.is_empty() && r.plane_normal == Some([0.0,0.0,1.0])); }
}
