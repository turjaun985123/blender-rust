//! Construction/destruction of the transfer structs and
//! `MatrixTransfer::setup_slim_data`: builds solver state for one
//! chart via `GeometryData`, converting a `SlimFailedException` into
//! `valid = false` / `succeeded = false`. The `GeometryData`
//! construction itself is recorded as an action; the merged pin
//! count it reports back is computed from the chart's boundary/pin
//! indices exactly as `geometry_data_retrieval.cpp` merges them.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/slim_matrix_transfer.cpp";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: GeometryData construction and construct_slim_data recorded as actions, not executed";

/// Opaque solver state stand-in (full type in `slim.h`).
#[derive(Clone, Debug)]
pub struct SlimData {
    pub valid: bool,
}

impl Default for SlimData {
    fn default() -> Self {
        SlimData { valid: true }
    }
}

pub type SlimDataPtr = Option<Box<SlimData>>;

/// One chart's flat transferred matrices (see `slim_matrix_transfer.h`).
#[derive(Clone, Debug, Default)]
pub struct MatrixTransferChart {
    pub verts_num: i32,
    pub faces_num: i32,
    pub pinned_vertices_num: i32,
    pub boundary_vertices_num: i32,
    pub edges_num: i32,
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

#[derive(Clone, Debug, Default)]
pub struct PinnedVertexData {
    pub pinned_vertex_indices: Vec<i32>,
    pub pinned_vertex_positions_2d: Vec<f64>,
    pub selected_pins: Vec<i32>,
}

/// External call recorded by `setup_slim_data`.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    ConstructSlimData { skip_initialization: bool, reflection_mode: i32 },
}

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
    pub pinned_vertex_data: PinnedVertexData,
    pub actions: Vec<Action>,
}

impl MatrixTransferChart {
    pub fn free_slim_data(&mut self) {
        self.data = None;
    }
}

/// Pin count after merging boundary vertices (fixed boundary) with
/// explicit pins beyond the highest boundary index.
fn merged_pinned_count(chart: &MatrixTransferChart, fixed_boundary: bool) -> i32 {
    if !fixed_boundary {
        return chart.pinned_vertices_num;
    }
    let highest = chart.b_vectors.last().copied().unwrap_or(-1);
    let extra = chart.p_matrices.iter().filter(|&&i| i > highest).count() as i32;
    chart.boundary_vertices_num + extra
}

impl MatrixTransfer {
    /// Transfers the chart's matrices and initializes SLIM state.
    /// A chart that already failed stays failed, with invalid data
    /// attached (upstream catches its own throw the same way).
    pub fn setup_slim_data(&mut self, chart: &mut MatrixTransferChart) {
        let mut slim_data = Box::new(SlimData::default());
        if !chart.succeeded {
            slim_data.valid = false;
            chart.succeeded = false;
        } else {
            self.actions.push(Action::ConstructSlimData {
                skip_initialization: self.skip_initialization,
                reflection_mode: self.reflection_mode,
            });
            chart.pinned_vertices_num = merged_pinned_count(chart, self.fixed_boundary);
        }
        chart.data = Some(slim_data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_chart_gets_invalid_data() {
        let mut transfer = MatrixTransfer::default();
        let mut chart = MatrixTransferChart { succeeded: false, ..Default::default() };
        transfer.setup_slim_data(&mut chart);
        assert!(!chart.succeeded);
        assert!(!chart.data.as_ref().unwrap().valid);
        assert!(transfer.actions.is_empty());
        chart.free_slim_data();
        assert!(chart.data.is_none());
    }
    #[test]
    fn setup_records_action_and_merged_pins() {
        let mut transfer = MatrixTransfer {
            fixed_boundary: true,
            skip_initialization: true,
            reflection_mode: 2,
            ..Default::default()
        };
        let mut chart = MatrixTransferChart {
            succeeded: true,
            pinned_vertices_num: 2,
            boundary_vertices_num: 3,
            b_vectors: vec![0, 1, 2],
            p_matrices: vec![1, 5],
            ..Default::default()
        };
        transfer.setup_slim_data(&mut chart);
        // Boundary 0..2 plus explicit pin 5 (pin 1 already boundary).
        assert_eq!(chart.pinned_vertices_num, 4);
        assert_eq!(
            transfer.actions,
            vec![Action::ConstructSlimData { skip_initialization: true, reflection_mode: 2 }]
        );
        assert!(chart.data.as_ref().unwrap().valid);
    }
}
