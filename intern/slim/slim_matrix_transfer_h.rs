//! Public interface of the SLIM module towards Blender: flat
//! linearized matrices per UV chart (`MatrixTransferChart`), pin
//! updates for live unwrap (`PinnedVertexData`) and the transfer
//! settings/driver (`MatrixTransfer`). Method definitions live in
//! `slim_matrix_transfer.cpp` and `slim_parametrizer.cpp`.
//! `SLIMData` is opaque here, as upstream (forward-declared).

pub const ORIGINAL_PATH: &str = "intern/slim/slim_matrix_transfer.h";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

/// Opaque solver state (`std::unique_ptr<SLIMData>` upstream);
/// concrete type defined by `slim.h`, boxed here as a stand-in with
/// the validity flag the transfer layer inspects.
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v_o: Vec<[f64; 2]>,
    pub old_uvs: Vec<[f64; 2]>,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
    pub expected_surface_area_of_resulting_map: f64,
}

pub type SlimDataPtr = Option<Box<SlimData>>;

/// All data matrices transferred from Blender to SLIM for one chart.
/// Matrices are linearized: `v_matrices` is #verts×3, `uv_matrices`
/// #verts×2, `pp_matrices` #pinned×2, `f_matrices` #faces×3,
/// `e_matrices` #edges×2. Non-copyable upstream (move-only).
#[derive(Clone, Debug, Default)]
pub struct MatrixTransferChart {
    pub verts_num: i32,
    pub faces_num: i32,
    pub pinned_vertices_num: i32,
    pub boundary_vertices_num: i32,
    pub edges_num: i32,
    /// Whether the last SLIM operation succeeded.
    pub succeeded: bool,
    pub v_matrices: Vec<f64>,
    pub uv_matrices: Vec<f64>,
    pub pp_matrices: Vec<f64>,
    pub el_vectors: Vec<f64>,
    pub w_vectors: Vec<f32>,
    pub f_matrices: Vec<i32>,
    pub p_matrices: Vec<i32>,
    pub e_matrices: Vec<i32>,
    pub b_vectors: Vec<i32>,
    pub data: SlimDataPtr,
}

/// Pin set used for updates during live unwrap: indices, flattened
/// 2D positions, and which of the pins are currently selected.
#[derive(Clone, Debug, Default)]
pub struct PinnedVertexData {
    pub pinned_vertex_indices: Vec<i32>,
    pub pinned_vertex_positions_2d: Vec<f64>,
    pub selected_pins: Vec<i32>,
}

/// Transfer settings plus all charts. Non-copyable upstream.
#[derive(Clone, Debug, Default)]
pub struct MatrixTransfer {
    pub fixed_boundary: bool,
    pub use_weights: bool,
    pub weight_influence: f64,
    pub reflection_mode: i32,
    pub n_iterations: i32,
    pub skip_initialization: bool,
    pub is_minimize_stretch: bool,
    pub charts: Vec<MatrixTransferChart>,
    /// Used for pins update in live unwrap.
    pub pinned_vertex_data: PinnedVertexData,
}

/// Chart methods declared upstream.
pub trait ChartOps {
    /// Runs `iter_num` SLIM iterations, recording failure in
    /// `succeeded` instead of propagating it.
    fn try_slim_solve(&mut self, iter_num: i32);
    /// One SLIM iteration; must follow proper setup/initialization.
    fn parametrize_single_iteration(&mut self);
    /// Writes UVs blended between the original map (`blend`) and the
    /// accumulated SLIM result (`1 - blend`) back to `uv_matrices`.
    fn transfer_uvs_blended(&mut self, blend: f32);
    fn free_slim_data(&mut self);
}

/// Transfer methods declared upstream.
pub trait TransferOps {
    /// Full parametrization of every chart.
    fn parametrize(&mut self);
    /// Live-unwrap iterations with updated selected-pin positions.
    fn parametrize_live(&mut self, chart_index: usize, pinned: &PinnedVertexData);
    /// Transfers the chart's matrices and initializes SLIM state.
    fn setup_slim_data(&self, chart: &mut MatrixTransferChart);
}
