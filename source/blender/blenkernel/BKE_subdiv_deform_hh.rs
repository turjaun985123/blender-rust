//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_deform.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Push coarse vertices to the subdivision limit surface.
//! Omissions: OpenSubdiv limit evaluation; the deform operation is
//! modelled with a caller-supplied limit-position evaluator.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_deform.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
/// deform_coarse_vertices: replace each coarse position with its limit
/// position. `limit` stands in for the OpenSubdiv evaluator.
pub fn deform_coarse_vertices<F: Fn(usize, Vec3) -> Vec3>(vert_positions: &mut [Vec3], limit: F) {
    for (i, p) in vert_positions.iter_mut().enumerate() { *p = limit(i, *p); }
}
/// Blend factor variant used when only partially applying the deform.
pub fn deform_coarse_vertices_blended<F: Fn(usize, Vec3) -> Vec3>(
    vert_positions: &mut [Vec3], factor: f32, limit: F) {
    for (i, p) in vert_positions.iter_mut().enumerate() {
        let l = limit(i, *p);
        for a in 0..3 { p[a] += (l[a] - p[a]) * factor; }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn deform_applies_limit() {
        let mut v = vec![[0.0; 3], [1.0, 0.0, 0.0]];
        deform_coarse_vertices(&mut v, |_, p| [p[0], p[1] + 1.0, p[2]]);
        assert_eq!(v[1], [1.0, 1.0, 0.0]);
    }
}
