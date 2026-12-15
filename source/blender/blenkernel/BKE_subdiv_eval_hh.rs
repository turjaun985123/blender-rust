//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_eval.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Subdivision limit-surface evaluation API (ptex coordinates).
//! Omissions: OpenSubdiv evaluator; batch evaluation plumbing over a
//! caller-supplied point evaluator is ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_eval.hh";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial";


pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PtexCoord { pub ptex_face_index: i32, pub uv: Vec2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubdivEvaluatorType { #[default] Cpu, Gpu }
#[derive(Clone, Debug, Default)]
pub struct EvalSession {
    pub evaluator_type: SubdivEvaluatorType, pub begun: bool,
    pub displacement_initialized: bool, pub coarse_vert_positions: Vec<Vec3>,
}
impl EvalSession {
    pub fn eval_begin(&mut self, kind: SubdivEvaluatorType) -> bool {
        self.evaluator_type = kind; self.begun = true; true
    }
    pub fn eval_begin_from_mesh(&mut self, kind: SubdivEvaluatorType, coarse: Vec<Vec3>) -> bool {
        self.coarse_vert_positions = coarse; self.eval_begin(kind)
    }
    pub fn eval_refine_from_mesh(&mut self, coarse: Vec<Vec3>) -> bool {
        if !self.begun { return false; }
        self.coarse_vert_positions = coarse; true
    }
    pub fn eval_init_displacement(&mut self) { self.displacement_initialized = true; }
}
/// Batch limit/final point evaluation over ptex coords.
pub fn eval_limit_points<F: Fn(&PtexCoord) -> Vec3>(coords: &[PtexCoord], eval: F) -> Vec<Vec3> {
    coords.iter().map(&eval).collect()
}
pub fn eval_final_points<F: Fn(&PtexCoord) -> Vec3>(coords: &[PtexCoord], eval: F) -> Vec<Vec3> {
    eval_limit_points(coords, eval)
}
/// Derivatives by central differences in ptex uv.
pub fn eval_limit_point_and_derivatives<F: Fn(&PtexCoord) -> Vec3>(
    coord: &PtexCoord, eps: f32, eval: &F) -> (Vec3, Vec3, Vec3) {
    let p = eval(coord);
    let mut cu = *coord; cu.uv[0] += eps;
    let mut cv = *coord; cv.uv[1] += eps;
    let pu = eval(&cu); let pv = eval(&cv);
    let du = [(pu[0]-p[0])/eps, (pu[1]-p[1])/eps, (pu[2]-p[2])/eps];
    let dv = [(pv[0]-p[0])/eps, (pv[1]-p[1])/eps, (pv[2]-p[2])/eps];
    (p, du, dv)
}
pub fn normal_from_derivatives(du: Vec3, dv: Vec3) -> Vec3 {
    let n = [du[1]*dv[2]-du[2]*dv[1], du[2]*dv[0]-du[0]*dv[2], du[0]*dv[1]-du[1]*dv[0]];
    let len = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
    if len <= f32::EPSILON { [0.0, 0.0, 1.0] } else { [n[0]/len, n[1]/len, n[2]/len] }
}
/// Average displacement over groups (OffsetIndices-style ranges).
pub fn eval_displacement_averaged(displacements: &[Vec3], group_offsets: &[i32]) -> Vec<Vec3> {
    group_offsets.windows(2).map(|w| {
        let (s, e) = (w[0].max(0) as usize, w[1].max(0) as usize);
        if e <= s || s >= displacements.len() { return [0.0; 3]; }
        let slice = &displacements[s..e.min(displacements.len())];
        let mut sum = [0.0f32; 3];
        for d in slice { for i in 0..3 { sum[i] += d[i]; } }
        [sum[0]/slice.len() as f32, sum[1]/slice.len() as f32, sum[2]/slice.len() as f32]
    }).collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn batch_and_derivatives() {
        let coords = vec![PtexCoord { ptex_face_index: 0, uv: [0.5, 0.5] }];
        let pts = eval_limit_points(&coords, |c| [c.uv[0], c.uv[1], 0.0]);
        assert_eq!(pts[0], [0.5, 0.5, 0.0]);
        let (_, du, dv) = eval_limit_point_and_derivatives(&coords[0], 0.01,
            &|c: &PtexCoord| [c.uv[0], c.uv[1], 0.0]);
        assert_eq!(normal_from_derivatives(du, dv), [0.0, 0.0, 1.0]);
    }
}
