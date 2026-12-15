//! Core SLIM types: the `SLIMData` state struct (inputs, soft pin
//! constraints, weighted-parameterization data, output UVs and the
//! internal gradient/weight state), the energy selector and the
//! failure exception, plus `slim_precompute` / `slim_solve`
//! declarations. Definitions in `slim.cpp`. Eigen dense/sparse
//! matrices become row vectors and triplet lists.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/slim.h";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";

/// Thrown upstream when a solve produces non-finite values or a line
/// search root is non-finite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlimFailedException;

impl std::fmt::Display for SlimFailedException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Slim operation failed")
    }
}
impl std::error::Error for SlimFailedException {}

/// Sparse matrix in triplet form (`Eigen::SparseMatrix<double>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparseMatrix {
    pub rows: usize,
    pub cols: usize,
    pub triplets: Vec<(usize, usize, f64)>,
}

/// Distortion energy minimized by SLIM (Rabinovich et al. 2016).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlimEnergy {
    Arap,
    LogArap,
    #[default]
    SymmetricDirichlet,
    Conformal,
    ExpConformal,
    ExpSymmetricDirichlet,
}

/// All state of one SLIM parametrization, mirroring upstream fields.
#[derive(Clone, Debug)]
pub struct SlimData {
    pub valid: bool,
    // Input.
    /// #V×3 mesh vertex positions.
    pub v: Vec<[f64; 3]>,
    /// #F×3 triangle indices.
    pub f: Vec<[usize; 3]>,
    pub slim_energy: SlimEnergy,
    // Optional input: soft constraints.
    /// Pinned vertex indices.
    pub b: Vec<usize>,
    /// #b×2 pinned positions.
    pub bc: Vec<[f64; 2]>,
    pub soft_const_p: f64,
    /// Used for exponential energies, ignored otherwise.
    pub exp_factor: f64,
    /// Only supported for 3D (unused in parametrization).
    pub mesh_improvement_3d: bool,
    pub reflection_mode: i32,
    pub skip_initialization: bool,
    pub valid_pre_initialization: bool,
    pub expected_surface_area_of_resulting_map: f64,
    // Output.
    /// #V×2 resulting UV positions.
    pub v_o: Vec<[f64; 2]>,
    /// UVs before interactive iterations (for blending).
    pub old_uvs: Vec<[f64; 2]>,
    // Weight-map for weighted parameterization.
    pub with_weighted_parameterization: bool,
    pub weightmap: Vec<f32>,
    pub weight_per_face_map: Vec<f32>,
    pub weight_influence: f64,
    pub global_scale_invariance_factor: f64,
    /// Objective value (energy per unit mesh area).
    pub energy: f64,
    // Internal.
    /// Per-face areas.
    pub m: Vec<f64>,
    pub mesh_area: f64,
    pub avg_edge_length: f64,
    pub v_num: usize,
    pub f_num: usize,
    pub proximal_p: f64,
    /// Flattened per-face area weights (dim·dim blocks of #F).
    pub wgl_m: Vec<f64>,
    pub rhs: Vec<f64>,
    /// Per-face closest rotations / Jacobians, flattened 2×2.
    pub ri: Vec<[f64; 4]>,
    pub ji: Vec<[f64; 4]>,
    /// Per-face 2×2 weight matrix entries.
    pub w_11: Vec<f64>,
    pub w_12: Vec<f64>,
    pub w_13: Vec<f64>,
    pub w_21: Vec<f64>,
    pub w_22: Vec<f64>,
    pub w_23: Vec<f64>,
    pub w_31: Vec<f64>,
    pub w_32: Vec<f64>,
    pub w_33: Vec<f64>,
    /// Surface-gradient operators along the two local basis axes
    /// (`dz` is declared upstream but unused for 2D parametrization).
    pub dx: SparseMatrix,
    pub dy: SparseMatrix,
    pub dz: SparseMatrix,
    pub f_n: usize,
    pub v_n: usize,
    pub first_solve: bool,
    pub has_pre_calc: bool,
    pub dim: usize,
}

impl Default for SlimData {
    fn default() -> Self {
        SlimData {
            valid: true,
            v: Vec::new(),
            f: Vec::new(),
            slim_energy: SlimEnergy::default(),
            b: Vec::new(),
            bc: Vec::new(),
            soft_const_p: 0.0,
            exp_factor: 0.0,
            mesh_improvement_3d: false,
            reflection_mode: 0,
            skip_initialization: false,
            valid_pre_initialization: false,
            expected_surface_area_of_resulting_map: 0.0,
            v_o: Vec::new(),
            old_uvs: Vec::new(),
            with_weighted_parameterization: false,
            weightmap: Vec::new(),
            weight_per_face_map: Vec::new(),
            weight_influence: 0.0,
            global_scale_invariance_factor: 1.0,
            energy: 0.0,
            m: Vec::new(),
            mesh_area: 0.0,
            avg_edge_length: 0.0,
            v_num: 0,
            f_num: 0,
            proximal_p: 0.0,
            wgl_m: Vec::new(),
            rhs: Vec::new(),
            ri: Vec::new(),
            ji: Vec::new(),
            w_11: Vec::new(),
            w_12: Vec::new(),
            w_13: Vec::new(),
            w_21: Vec::new(),
            w_22: Vec::new(),
            w_23: Vec::new(),
            w_31: Vec::new(),
            w_32: Vec::new(),
            w_33: Vec::new(),
            dx: SparseMatrix::default(),
            dy: SparseMatrix::default(),
            dz: SparseMatrix::default(),
            f_n: 0,
            v_n: 0,
            first_solve: false,
            has_pre_calc: false,
            dim: 0,
        }
    }
}

/// The two upstream entry points, as declarations.
pub trait SlimSolver {
    /// Fills `data` from mesh `v`/`f`, initial UVs `v_init`, pins
    /// `b`/`bc` and soft-constraint penalty `soft_p`, precomputes
    /// gradient operators and the initial energy.
    fn slim_precompute(
        &mut self,
        v: Vec<[f64; 3]>,
        f: Vec<[usize; 3]>,
        v_init: Vec<[f64; 2]>,
        slim_energy: SlimEnergy,
        b: Vec<usize>,
        bc: Vec<[f64; 2]>,
        soft_p: f64,
    );
    /// Runs `iter_num` SLIM iterations, updating and returning `v_o`.
    fn slim_solve(&mut self, iter_num: i32) -> Result<Vec<[f64; 2]>, SlimFailedException>;
}
