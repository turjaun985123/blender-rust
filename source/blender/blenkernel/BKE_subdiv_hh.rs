//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Subdivision settings, statistics, displacement hooks and inline
//! ptex/grid math. Omissions: OpenSubdiv topology refiner/evaluator
//! creation; settings, stats timing and all inline formulas ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv.hh";
pub const ORIGINAL_LINES: u32 = 432;
pub const STATUS: &str = "written-partial";


use std::time::Instant;
pub type Vec2 = [f32; 2];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation { #[default] None, EdgeOnly, EdgeAndCorner }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FVarLinearInterpolation { #[default] None, CornersOnly, CornersAndJunctions,
    CornersJunctionsAndConcave, Boundaries, All }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub is_simple: bool, pub is_adaptive: bool, pub level: i32, pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
}
pub fn settings_equal(a: &Settings, b: &Settings) -> bool { a == b }
/// Map DNA subsurf boundary_smooth / uv_smooth values to subdiv enums.
pub fn vtx_boundary_interpolation_from_subsurf(boundary_smooth: i32) -> VtxBoundaryInterpolation {
    match boundary_smooth { 0 => VtxBoundaryInterpolation::None,
        1 => VtxBoundaryInterpolation::EdgeOnly, _ => VtxBoundaryInterpolation::EdgeAndCorner }
}
pub fn fvar_interpolation_from_uv_smooth(uv_smooth: i32) -> FVarLinearInterpolation {
    match uv_smooth { 0 => FVarLinearInterpolation::None,
        1 => FVarLinearInterpolation::CornersOnly,
        2 => FVarLinearInterpolation::CornersAndJunctions,
        3 => FVarLinearInterpolation::CornersJunctionsAndConcave,
        4 => FVarLinearInterpolation::Boundaries, _ => FVarLinearInterpolation::All }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatsValue { TopologyRefinerCreation = 0, SubdivToMesh, SubdivToMeshGeometry,
    EvaluatorCreate, EvaluatorRefine, SubdivToCcg, SubdivToCcgElements, TopologyCompare }
pub const NUM_SUBDIV_STATS_VALUES: usize = 8;
#[derive(Clone, Debug, Default)]
pub struct SubdivStats { pub values: [f64; NUM_SUBDIV_STATS_VALUES],
    begin: [Option<Instant>; NUM_SUBDIV_STATS_VALUES] }
impl SubdivStats {
    pub fn init(&mut self) { *self = Self::default(); }
    pub fn begin(&mut self, v: StatsValue) { self.begin[v as usize] = Some(Instant::now()); }
    pub fn end(&mut self, v: StatsValue) {
        if let Some(t) = self.begin[v as usize].take() {
            self.values[v as usize] += t.elapsed().as_secs_f64();
        }
    }
    pub fn reset(&mut self, v: StatsValue) { self.values[v as usize] = 0.0; }
    pub fn total(&self) -> f64 { self.values.iter().sum() }
    pub fn print(&self) -> String {
        self.values.iter().enumerate().map(|(i, v)| format!("stat[{i}]={v:.6}s"))
            .collect::<Vec<_>>().join("\n")
    }
}
#[derive(Clone, Debug, Default)]
pub struct Displacement { pub has_initialize: bool, pub has_eval: bool, pub has_free: bool }
#[derive(Clone, Debug, Default)]
pub struct Subdiv {
    pub settings: Settings, pub has_topology_refiner: bool, pub has_evaluator: bool,
    pub displacement: Option<Displacement>, pub stats: SubdivStats,
    pub face_ptex_offset: Vec<i32>,
}
impl Subdiv {
    pub fn new_from_mesh(settings: Settings, face_corners: &[i32]) -> Self {
        // Ptex offset: one ptex face per quad, triangles split in three.
        let mut offsets = Vec::with_capacity(face_corners.len() + 1);
        let mut acc = 0;
        for n in face_corners { offsets.push(acc); acc += if *n == 4 { 1 } else { *n }; }
        offsets.push(acc);
        Self { settings, has_topology_refiner: true, face_ptex_offset: offsets, ..Default::default() }
    }
    pub fn update_from_mesh(&mut self, settings: Settings, face_corners: &[i32]) {
        *self = Self::new_from_mesh(settings, face_corners);
    }
    pub fn displacement_detach(&mut self) { self.displacement = None; }
    pub fn face_ptex_offset_get(&self) -> &[i32] { &self.face_ptex_offset }
}
pub fn ptex_face_uv_to_grid_uv(ptex_uv: Vec2) -> Vec2 { [1.0 - ptex_uv[1], 1.0 - ptex_uv[0]] }
pub fn grid_uv_to_ptex_face_uv(grid_uv: Vec2) -> Vec2 { [1.0 - grid_uv[1], 1.0 - grid_uv[0]] }
pub fn grid_size_from_level(level: i32) -> i32 { (1 << (level - 1).max(0)) + 1 }
pub fn rotate_quad_to_corner_index(quad: Vec2) -> i32 {
    if quad[0] <= 0.5 && quad[1] <= 0.5 { 0 }
    else if quad[0] > 0.5 && quad[1] <= 0.5 { 1 }
    else if quad[0] > 0.5 && quad[1] > 0.5 { 2 } else { 3 }
}
pub fn rotate_quad_to_corner(corner: i32, quad: Vec2) -> Vec2 {
    match corner {
        0 => [2.0 * quad[0], 2.0 * quad[1]],
        1 => [2.0 * quad[1], 2.0 * (1.0 - quad[0])],
        2 => [2.0 * (1.0 - quad[0]), 2.0 * (1.0 - quad[1])],
        _ => [2.0 * (1.0 - quad[1]), 2.0 * quad[0]],
    }
}
pub fn crease_to_sharpness(crease: f32) -> f32 { crease * crease * 10.0 }
pub fn sharpness_to_crease(sharpness: f32) -> f32 { (sharpness * 0.1).sqrt() }
pub fn quad_weights_from_uv(u: f32, v: f32) -> [f32; 4] {
    [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v]
}
fn face_corner_next(face_start: usize, face_size: usize, corner: usize) -> usize {
    face_start + (corner - face_start + 1) % face_size
}
fn face_corner_prev(face_start: usize, face_size: usize, corner: usize) -> usize {
    face_start + (corner - face_start + face_size - 1) % face_size
}
/// Corner data for a subdivided irregular face: corner, edge-mid next,
/// face average, edge-mid prev (f32 specialization of the template).
pub fn interpolate_corner_data(face_start: usize, face_size: usize, corner: usize,
                               src: &[f32]) -> [f32; 4] {
    let next = face_corner_next(face_start, face_size, corner);
    let prev = face_corner_prev(face_start, face_size, corner);
    let avg = src[face_start..face_start + face_size].iter().sum::<f32>() / face_size as f32;
    [src[corner], 0.5 * (src[corner] + src[next]), avg, 0.5 * (src[corner] + src[prev])]
}
pub fn interpolate_vert_data(corner_verts: &[i32], face_start: usize, face_size: usize,
                             corner: usize, src: &[f32]) -> [f32; 4] {
    let at = |c: usize| src[corner_verts[c] as usize];
    let next = face_corner_next(face_start, face_size, corner);
    let prev = face_corner_prev(face_start, face_size, corner);
    let avg = (face_start..face_start + face_size).map(at).sum::<f32>() / face_size as f32;
    [at(corner), 0.5 * (at(corner) + at(next)), avg, 0.5 * (at(corner) + at(prev))]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn inline_math() {
        assert_eq!(grid_size_from_level(1), 2);
        assert_eq!(grid_size_from_level(3), 5);
        assert_eq!(ptex_face_uv_to_grid_uv([0.25, 0.75]), [0.25, 0.75]);
        assert!((sharpness_to_crease(crease_to_sharpness(0.5)) - 0.5).abs() < 1e-6);
        assert_eq!(quad_weights_from_uv(0.0, 0.0), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(interpolate_corner_data(0, 4, 0, &[1.0, 2.0, 3.0, 4.0]),
            [1.0, 1.5, 2.5, 2.5]);
    }
}
