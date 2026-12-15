//! Public interface of the mesh-Laplacian algorithms: the Laplacian
//! linear system, heat-diffusion bone weighting, and (behind the
//! disabled `RIGID_DEFORM` feature) as-rigid-as-possible deformation.
//! Harmonic-coordinate mesh-deform binding is declared with the
//! armature editor API upstream and only referenced here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/meshlaplacian.h";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

/// Mirrors the upstream `#define RIGID_DEFORM` being commented out.
pub const RIGID_DEFORM: bool = false;

pub type Vec3 = [f32; 3];

/// Opaque upstream stand-ins (forward declarations in the header).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub matrix_world: [[f32; 4]; 4],
}
#[derive(Clone, Debug, Default)]
pub struct DeformGroup {
    pub name: String,
    /// (vertex index, weight) pairs.
    pub weights: Vec<(u32, f32)>,
}
/// Only present upstream under `RIGID_DEFORM`.
#[derive(Clone, Debug, Default)]
pub struct EditMesh {
    pub positions: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

/// The Laplacian system API: build from vertices/triangles, pin some
/// vertices, then solve repeatedly with different right-hand sides
/// (one solve per bone / cage vertex in the callers).
pub trait LaplacianSystemApi {
    fn add_vertex(&mut self, co: Vec3, pinned: bool);
    fn add_triangle(&mut self, v1: u32, v2: u32, v3: u32);
    /// Start a solve; `index` selects which pinned set / RHS slot.
    fn begin_solve(&mut self, index: i32);
    fn add_right_hand_side(&mut self, vertex: u32, value: f32);
    /// Returns false when the system could not be solved.
    fn solve(&mut self) -> bool;
    fn solution(&self, vertex: u32) -> f32;
}

/// Inputs for heat-diffusion bone weighting. `roots`/`tips` are the
/// bone segments in mesh space, `groups`/`groups_flip` receive the
/// weights (flip groups are the mirrored counterparts, if any), and
/// `selected` marks bones to weight (empty means all).
pub struct HeatWeightingRequest<'a> {
    pub object: &'a Object,
    pub mesh: &'a Mesh,
    pub verts: &'a [Vec3],
    pub groups: &'a mut [DeformGroup],
    pub groups_flip: &'a mut [Option<DeformGroup>],
    pub roots: &'a [Vec3],
    pub tips: &'a [Vec3],
    pub selected: &'a [bool],
}

pub trait HeatWeightingApi {
    /// On failure returns the error message upstream reports through
    /// its `r_error_str` out-parameter.
    fn heat_bone_weighting(&mut self, request: HeatWeightingRequest<'_>) -> Result<(), String>;
}

/// As-rigid-as-possible deformation session (feature-gated upstream).
pub trait RigidDeformApi {
    fn rigid_deform_begin(&mut self, edit_mesh: &EditMesh);
    fn rigid_deform_iteration(&mut self);
    fn rigid_deform_end(&mut self, cancel: bool);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct CountingSystem { verts: usize, tris: usize, rhs: f32 }
    impl LaplacianSystemApi for CountingSystem {
        fn add_vertex(&mut self, _co: Vec3, _pinned: bool) { self.verts += 1; }
        fn add_triangle(&mut self, _a: u32, _b: u32, _c: u32) { self.tris += 1; }
        fn begin_solve(&mut self, _index: i32) { self.rhs = 0.0; }
        fn add_right_hand_side(&mut self, _v: u32, value: f32) { self.rhs += value; }
        fn solve(&mut self) -> bool { self.verts > 0 && self.tris > 0 }
        fn solution(&self, _v: u32) -> f32 { self.rhs }
    }

    #[test]
    fn api_surface() {
        assert!(!RIGID_DEFORM);
        let mut sys = CountingSystem::default();
        sys.add_vertex([0.0; 3], true);
        sys.add_triangle(0, 0, 0);
        sys.begin_solve(0);
        sys.add_right_hand_side(0, 1.5);
        assert!(sys.solve());
        assert_eq!(sys.solution(0), 1.5);
    }
}
