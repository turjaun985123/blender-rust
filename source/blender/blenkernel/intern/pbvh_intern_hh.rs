//! Internal declarations shared between paint-BVH units.
//! Upstream this header only declares ray/face helpers (defined in
//! pbvh.cc) and BMesh helpers (pbvh_bmesh.cc); here that surface is a
//! trait plus the small value types its signatures need.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_intern.hh";
pub const ORIGINAL_LINES: usize = 58;
pub const STATUS: &str = "written";

pub type Float3 = [f32; 3];

/// Precomputed ray data for the watertight ray/triangle test.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsectRayPrecalc {
    pub axis: [usize; 3], // permuted axes, dominant last
    pub shear: [f32; 2],
    pub direction: Float3,
}
impl IsectRayPrecalc {
    pub fn from_direction(direction: Float3) -> Self {
        let abs = [direction[0].abs(), direction[1].abs(), direction[2].abs()];
        let kz = if abs[0] > abs[1] && abs[0] > abs[2] { 0 }
                 else if abs[1] > abs[2] { 1 } else { 2 };
        let (mut kx, mut ky) = ((kz + 1) % 3, (kz + 2) % 3);
        if direction[kz] < 0.0 { std::mem::swap(&mut kx, &mut ky); }
        let inv = if direction[kz] != 0.0 { 1.0 / direction[kz] } else { 0.0 };
        Self { axis: [kx, ky, kz],
               shear: [-direction[kx] * inv, -direction[ky] * inv], direction }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NearestHit { pub depth: f32, pub dist_sq: f32 }

/// Minimal BMesh leaf shape: current and pre-stroke triangles.
#[derive(Clone, Debug, Default)]
pub struct BMeshNode {
    pub tris: Vec<[Float3; 3]>,
    pub orig_tris: Vec<[Float3; 3]>,
}

pub trait PbvhIntern {
    fn ray_face_intersection_quad(&self, ray_start: Float3,
        precalc: &IsectRayPrecalc, quad: [Float3; 4]) -> Option<f32>;
    fn ray_face_intersection_tri(&self, ray_start: Float3,
        precalc: &IsectRayPrecalc, tri: [Float3; 3]) -> Option<f32>;
    fn ray_face_nearest_quad(&self, ray_start: Float3, ray_normal: Float3,
        quad: [Float3; 4], best: &mut NearestHit) -> bool;
    fn ray_face_nearest_tri(&self, ray_start: Float3, ray_normal: Float3,
        tri: [Float3; 3], best: &mut NearestHit) -> bool;
    fn bmesh_node_nearest_to_ray(&self, node: &BMeshNode, ray_start: Float3,
        ray_normal: Float3, use_original: bool, best: &mut NearestHit) -> bool;
    fn bmesh_normals_update(&mut self, nodes_to_update: &[usize]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precalc_dominant_axis() {
        assert_eq!(IsectRayPrecalc::from_direction([0.1,-2.0,0.5]).axis[2], 1);
        let p = IsectRayPrecalc::from_direction([0.0,0.0,-1.0]);
        assert_eq!(p.axis, [1,0,2]);
        assert_eq!(p.shear, [0.0,0.0]);
    }
}
