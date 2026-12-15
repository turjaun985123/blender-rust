//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/implicit.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//!
//! Internal interface of the implicit mass-spring solver: compile-time
//! feature switches, the per-step solver result, every force/constraint
//! entry point the cloth code calls, and the hair volumetric grid API.
//! Upstream these are free functions over an opaque `Implicit_Data`;
//! here they form the [`ImplicitSolver`] and [`HairVolumeGrid`] traits
//! the two backends implement. No copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/implicit.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 279;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Which backend is compiled in. Upstream selects with
/// `IMPLICIT_SOLVER_BLENDER` (the Eigen backend is commented out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImplicitSolverBackend {
    Blender,
    Eigen,
}
pub const ACTIVE_BACKEND: ImplicitSolverBackend = ImplicitSolverBackend::Blender;

/// Root-frame coordinate transform for hair roots (`CLOTH_ROOT_FRAME`).
pub const CLOTH_ROOT_FRAME: bool = true;
/// Enabled force families (the `CLOTH_FORCE_*` switches upstream).
pub const CLOTH_FORCE_GRAVITY: bool = true;
pub const CLOTH_FORCE_DRAG: bool = true;
pub const CLOTH_FORCE_SPRING_STRUCTURAL: bool = true;
pub const CLOTH_FORCE_SPRING_SHEAR: bool = true;
pub const CLOTH_FORCE_SPRING_BEND: bool = true;
/// Goal/effector spring switches are commented out upstream.
pub const CLOTH_FORCE_SPRING_GOAL: bool = false;
pub const CLOTH_FORCE_EFFECTORS: bool = false;

/// Maximum hair grid resolution per axis (`MAX_HAIR_GRID_RES`).
pub const MAX_HAIR_GRID_RES: usize = 256;

pub type Vec3 = [f32; 3];
/// 3x3 matrix in Blender layout: `m[col][row]`, columns are basis axes.
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Per-step solver diagnostics (`ImplicitSolverResult`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImplicitSolverResult {
    /// `eMassSpringSolverStatus` bit flags.
    pub status: u32,
    pub iterations: i32,
    /// Estimated relative error of the CG solve.
    pub error: f32,
}

/// Debug-print one matrix element (`implicit_print_matrix_elem`,
/// `printf("%-8.3f", v)` upstream).
pub fn format_matrix_elem(v: f32) -> String {
    format!("{v:<8.3}")
}

/// The implicit solver contract. Forces accumulate into `F`, `dFdX`,
/// `dFdV` between `clear_forces` and `solve_velocities`; constraints
/// build the filter matrix `S` and target velocity `z` of the
/// Baraff-Witkin modified CG.
pub trait ImplicitSolver {
    // ---- per-vertex state ----
    fn set_vertex_mass(&mut self, index: usize, mass: f32);
    fn set_rest_transform(&mut self, index: usize, tfm: &Mat3);
    fn set_motion_state(&mut self, index: usize, x: Vec3, v: Vec3);
    fn set_position(&mut self, index: usize, x: Vec3);
    fn set_velocity(&mut self, index: usize, v: Vec3);
    fn motion_state(&self, index: usize) -> (Vec3, Vec3);
    fn position(&self, index: usize) -> Vec3;
    fn velocity(&self, index: usize) -> Vec3;
    /// Modified state during the solver step (collision response).
    fn new_position(&self, index: usize) -> Vec3;
    fn set_new_position(&mut self, index: usize, x: Vec3);
    fn new_velocity(&self, index: usize) -> Vec3;
    fn set_new_velocity(&mut self, index: usize, v: Vec3);

    // ---- constraints ----
    fn clear_constraints(&mut self);
    /// Fully constrained vertex (0 dof), target velocity change `dv`.
    fn add_constraint_ndof0(&mut self, index: usize, dv: Vec3);
    /// 1 dof left: motion allowed only along the remaining axis,
    /// `c1`/`c2` are the two constrained unit directions.
    fn add_constraint_ndof1(&mut self, index: usize, c1: Vec3, c2: Vec3, dv: Vec3);
    /// 2 dof left: motion forbidden along unit direction `c1`.
    fn add_constraint_ndof2(&mut self, index: usize, c1: Vec3, dv: Vec3);

    // ---- stepping ----
    /// Solve `A dV = B` for the velocity change; false on failure.
    fn solve_velocities(&mut self, dt: f32, result: &mut ImplicitSolverResult) -> bool;
    /// Advance positions with the new velocities.
    fn solve_positions(&mut self, dt: f32) -> bool;
    /// Commit `Xnew/Vnew` as the current state.
    fn apply_result(&mut self);

    // ---- forces ----
    fn clear_forces(&mut self);
    /// Fictitious forces of a moving (root) reference frame.
    fn force_reference_frame(
        &mut self,
        index: usize,
        acceleration: Vec3,
        omega: Vec3,
        domega_dt: Vec3,
        mass: f32,
    );
    fn force_gravity(&mut self, index: usize, mass: f32, g: Vec3);
    /// Global velocity damping.
    fn force_drag(&mut self, drag: f32);
    fn force_extern(&mut self, i: usize, f: Vec3, dfdx: &Mat3, dfdv: &Mat3);
    /// Wind pressure on a face; `winvec` is per-vertex wind velocity.
    fn force_face_wind(&mut self, v1: usize, v2: usize, v3: usize, winvec: &[Vec3]);
    /// Arbitrary per-unit-area vector field on a face.
    fn force_face_extern(&mut self, v1: usize, v2: usize, v3: usize, forcevec: &[Vec3]);
    fn force_edge_wind(
        &mut self,
        v1: usize,
        v2: usize,
        radius1: f32,
        radius2: f32,
        winvec: &[Vec3],
    );
    fn force_vertex_wind(&mut self, v: usize, radius: f32, winvec: &[Vec3]);
    /// Linear spring; false when the spring exerts nothing this step
    /// (compressed and compression not resisted/modelled).
    #[allow(clippy::too_many_arguments)]
    fn force_spring_linear(
        &mut self,
        i: usize,
        j: usize,
        restlen: f32,
        stiffness_tension: f32,
        damping_tension: f32,
        stiffness_compression: f32,
        damping_compression: f32,
        resist_compress: bool,
        new_compress: bool,
        clamp_force: f32,
    ) -> bool;
    /// Angular bending spring between the two polygons sharing edge i-j.
    #[allow(clippy::too_many_arguments)]
    fn force_spring_angular(
        &mut self,
        i: usize,
        j: usize,
        poly_a: &[usize],
        poly_b: &[usize],
        restang: f32,
        stiffness: f32,
        damping: f32,
    ) -> bool;
    /// Choi-Ko bending spring (active only when compressed).
    fn force_spring_bending(
        &mut self,
        i: usize,
        j: usize,
        restlen: f32,
        kb: f32,
        cb: f32,
    ) -> bool;
    /// Hair bending toward a target edge vector at vertex `j`.
    fn force_spring_bending_hair(
        &mut self,
        i: usize,
        j: usize,
        k: usize,
        target: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool;
    /// Goal spring pulling a vertex to a prescribed motion.
    fn force_spring_goal(
        &mut self,
        i: usize,
        goal_x: Vec3,
        goal_v: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool;

    /// Signed volume (x6) of the tetrahedron origin + triangle.
    fn tri_tetra_volume_signed_6x(&self, v1: usize, v2: usize, v3: usize) -> f32;
    fn tri_area(&self, v1: usize, v2: usize, v3: usize) -> f32;
    /// Pressure force on a face, with optional per-vertex pressure and
    /// per-corner weights.
    fn force_pressure(
        &mut self,
        v1: usize,
        v2: usize,
        v3: usize,
        common_pressure: f32,
        vertex_pressure: Option<&[f32]>,
        weights: [f32; 3],
    );
}

/// Interpolated grid sample returned by [`HairVolumeGrid::interpolate`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HairGridSample {
    pub density: f32,
    pub velocity: Vec3,
    pub velocity_smooth: Vec3,
    pub density_gradient: Vec3,
    pub velocity_gradient: Mat3,
}

/// Hair volumetric interaction grid (Petrovic et al. / McAdams & Selle).
pub trait HairVolumeGrid {
    /// `SIM_hair_volume_create_vertex_grid`.
    fn create_vertex_grid(cellsize: f32, gmin: Vec3, gmax: Vec3) -> Self
    where
        Self: Sized;
    /// `SIM_hair_volume_grid_geometry`: (cellsize, res, gmin, gmax).
    fn grid_geometry(&self) -> (f32, [usize; 3], Vec3, Vec3);
    fn grid_clear(&mut self);
    fn add_vertex(&mut self, x: Vec3, v: Vec3);
    /// Add the segment x2-x3 (neighbours x1/x4 and directions are part
    /// of the upstream signature; the active implementation samples
    /// only the middle segment).
    #[allow(clippy::too_many_arguments)]
    fn add_segment(
        &mut self,
        x1: Vec3,
        v1: Vec3,
        x2: Vec3,
        v2: Vec3,
        x3: Vec3,
        v3: Vec3,
        x4: Vec3,
        v4: Vec3,
        dir1: Vec3,
        dir2: Vec3,
        dir3: Vec3,
    );
    /// Divide accumulated velocity by density per grid vertex.
    fn normalize_vertex_grid(&mut self);
    /// Pressure projection making the grid velocity divergence-free
    /// (with a target-density term); false when CG fails to converge.
    fn solve_divergence(&mut self, dt: f32, target_density: f32, target_strength: f32) -> bool;
    fn interpolate(&self, x: Vec3) -> HairGridSample;
    /// PIC/FLIP blended grid velocity (`fluid_factor` 0 = PIC, 1 = FLIP).
    fn grid_velocity(&self, x: Vec3, v: Vec3, fluid_factor: f32) -> Vec3;
    /// Grid effect expressed as a force plus Jacobians. Upstream warns
    /// this is unstable; the hybrid velocity approach is preferred.
    fn vertex_grid_forces(
        &self,
        x: Vec3,
        v: Vec3,
        smoothfac: f32,
        pressurefac: f32,
        minpressure: f32,
    ) -> (Vec3, Mat3, Mat3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_match_upstream() {
        assert_eq!(ACTIVE_BACKEND, ImplicitSolverBackend::Blender);
        assert!(CLOTH_FORCE_GRAVITY && CLOTH_FORCE_SPRING_BEND);
        assert!(!CLOTH_FORCE_SPRING_GOAL);
        assert_eq!(MAX_HAIR_GRID_RES, 256);
        assert_eq!(format_matrix_elem(1.5), "1.500   ");
    }
}
