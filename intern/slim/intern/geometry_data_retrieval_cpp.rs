//! Builds `SLIMData` from one transferred chart: reshapes the flat
//! (column-major, Eigen `Map`) matrices, merges boundary vertices
//! into the pin set when the boundary is fixed, derives per-face
//! weights, decides whether the existing UV map can be kept as the
//! initialization, and otherwise initializes UVs on a convex border
//! via mean-value coordinates. Calls into sibling modules
//! (`mvc`, `map_vertices_to_convex_border`, `count_flips`,
//! `transform_initialization_if_necessary`,
//! `correct_mesh_surface_area_if_necessary`, `slim_precompute`) are
//! recorded as `Action`s; the cheap ones are also evaluated locally
//! where a result is needed for control flow.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/geometry_data_retrieval.cpp";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: mvc, transform_initialization_if_necessary, correct_mesh_surface_area_if_necessary and slim_precompute recorded as actions, not executed";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlimEnergy {
    SymmetricDirichlet,
}

/// Stand-in for `slim::SLIMData` (fields touched here).
#[derive(Clone, Debug)]
pub struct SlimData {
    pub valid: bool,
    pub v: Vec<[f64; 3]>,
    pub f: Vec<[usize; 3]>,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
    pub v_o: Vec<[f64; 2]>,
    pub old_uvs: Vec<[f64; 2]>,
    pub weightmap: Vec<f32>,
    pub weight_per_face_map: Vec<f32>,
    pub with_weighted_parameterization: bool,
    pub weight_influence: f64,
    pub skip_initialization: bool,
    pub reflection_mode: i32,
    pub soft_const_p: f64,
    pub slim_energy: SlimEnergy,
}

impl Default for SlimData {
    fn default() -> Self {
        SlimData {
            valid: true,
            v: Vec::new(),
            f: Vec::new(),
            b: Vec::new(),
            bc: Vec::new(),
            v_o: Vec::new(),
            old_uvs: Vec::new(),
            weightmap: Vec::new(),
            weight_per_face_map: Vec::new(),
            with_weighted_parameterization: false,
            weight_influence: 0.0,
            skip_initialization: false,
            reflection_mode: 0,
            soft_const_p: 0.0,
            slim_energy: SlimEnergy::SymmetricDirichlet,
        }
    }
}

/// Flat chart matrices as transferred (column-major except
/// `pp_matrices`, which is row-major upstream).
#[derive(Clone, Debug, Default)]
pub struct MatrixTransferChart {
    pub verts_num: usize,
    pub faces_num: usize,
    pub pinned_vertices_num: usize,
    pub boundary_vertices_num: usize,
    pub edges_num: usize,
    pub v_matrices: Vec<f64>,
    pub uv_matrices: Vec<f64>,
    pub pp_matrices: Vec<f64>,
    pub el_vectors: Vec<f64>,
    pub w_vectors: Vec<f32>,
    pub f_matrices: Vec<i32>,
    pub p_matrices: Vec<i32>,
    pub e_matrices: Vec<i32>,
    pub b_vectors: Vec<i32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MatrixTransfer {
    pub fixed_boundary: bool,
    pub use_weights: bool,
    pub weight_influence: f64,
}

/// External sibling-module calls, in the order they would run.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    CountFlips { faces: usize },
    MapVerticesToConvexBorder { boundary_vertices: usize },
    Mvc { faces: usize, boundary_vertices: usize },
    TransformInitializationIfNecessary,
    CorrectMeshSurfaceAreaIfNecessary,
    SlimPrecompute { soft_const_p: f64 },
}

/// Column-major flat matrix to rows: element (i, j) at `flat[j*rows+i]`.
fn unflatten<const D: usize>(flat: &[f64], rows: usize) -> Vec<[f64; D]> {
    (0..rows)
        .map(|i| std::array::from_fn(|j| flat[j * rows + i]))
        .collect()
}
fn unflatten_i32<const D: usize>(flat: &[i32], rows: usize) -> Vec<[usize; D]> {
    (0..rows)
        .map(|i| std::array::from_fn(|j| flat[j * rows + i] as usize))
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct GeometryData {
    pub columns_2: usize,
    pub columns_3: usize,
    pub number_of_vertices: usize,
    pub number_of_faces: usize,
    pub number_of_edges_twice: usize,
    pub number_of_boundary_vertices: usize,
    pub number_of_pinned_vertices: usize,
    pub use_weights: bool,
    pub weight_influence: f64,
    pub vertex_positions3d: Vec<[f64; 3]>,
    pub uv_positions2d: Vec<[f64; 2]>,
    pub positions_of_pinned_vertices2d: Vec<[f64; 2]>,
    pub positions_of_explicitly_pinned_vertices2d: Vec<[f64; 2]>,
    pub faces_by_vertexindices: Vec<[usize; 3]>,
    pub edges_by_vertexindices: Vec<[usize; 2]>,
    pub pinned_vertex_indices: Vec<usize>,
    pub explicitly_pinned_vertex_indices: Vec<usize>,
    pub edge_lengths: Vec<f64>,
    pub boundary_vertex_indices: Vec<usize>,
    pub weights_per_vertex: Vec<f32>,
    pub actions: Vec<Action>,
}

impl GeometryData {
    pub fn new(mt: &MatrixTransfer, chart: &MatrixTransferChart) -> Self {
        // `edges_num` accounts for boundary edges only once.
        let number_of_edges_twice = chart.edges_num + chart.boundary_vertices_num;
        let mut data = GeometryData {
            columns_2: 2,
            columns_3: 3,
            number_of_vertices: chart.verts_num,
            number_of_faces: chart.faces_num,
            number_of_edges_twice,
            number_of_boundary_vertices: chart.boundary_vertices_num,
            number_of_pinned_vertices: chart.pinned_vertices_num,
            use_weights: mt.use_weights,
            weight_influence: mt.weight_influence,
            vertex_positions3d: unflatten(&chart.v_matrices, chart.verts_num),
            uv_positions2d: unflatten(&chart.uv_matrices, chart.verts_num),
            positions_of_pinned_vertices2d: Vec::new(),
            // Row-major upstream.
            positions_of_explicitly_pinned_vertices2d: chart
                .pp_matrices
                .chunks_exact(2)
                .map(|c| [c[0], c[1]])
                .collect(),
            faces_by_vertexindices: unflatten_i32(&chart.f_matrices, chart.faces_num),
            edges_by_vertexindices: unflatten_i32(&chart.e_matrices, number_of_edges_twice),
            pinned_vertex_indices: Vec::new(),
            explicitly_pinned_vertex_indices: chart
                .p_matrices
                .iter()
                .map(|&i| i as usize)
                .collect(),
            edge_lengths: chart.el_vectors.clone(),
            boundary_vertex_indices: chart.b_vectors.iter().map(|&i| i as usize).collect(),
            weights_per_vertex: chart.w_vectors.clone(),
            actions: Vec::new(),
        };
        data.retrieve_pinned_vertices(mt.fixed_boundary);
        data
    }

    fn set_geometry_data_matrices(&self, slim_data: &mut SlimData) {
        if !slim_data.valid {
            return;
        }
        slim_data.v = self.vertex_positions3d.clone();
        slim_data.f = self.faces_by_vertexindices.clone();
        slim_data.b = self.pinned_vertex_indices.clone();
        slim_data.bc = self.positions_of_pinned_vertices2d.clone();
        slim_data.v_o = self.uv_positions2d.clone();
        slim_data.old_uvs = self.uv_positions2d.clone();
        slim_data.weightmap = self.weights_per_vertex.clone();
        create_weights_per_face(slim_data);
    }

    fn has_valid_preinitialized_map(&mut self) -> bool {
        if self.uv_positions2d.len() == self.vertex_positions3d.len() {
            self.actions.push(Action::CountFlips { faces: self.faces_by_vertexindices.len() });
            count_flips(&self.faces_by_vertexindices, &self.uv_positions2d) == 0
        } else {
            false
        }
    }

    /// Interactive parametrization starts from an existing flip-free
    /// map and pinning fights convex-border initialization, so
    /// skipping is allowed only with a valid pre-initialized map.
    fn can_initialization_be_skipped(&mut self, skip_initialization: bool) -> bool {
        skip_initialization && self.has_valid_preinitialized_map()
    }

    pub fn construct_slim_data(
        &mut self,
        slim_data: &mut SlimData,
        skip_initialization: bool,
        reflection_mode: i32,
    ) {
        debug_assert!(slim_data.valid);
        slim_data.skip_initialization = self.can_initialization_be_skipped(skip_initialization);
        slim_data.weight_influence = self.weight_influence;
        slim_data.reflection_mode = reflection_mode;
        slim_data.with_weighted_parameterization = self.use_weights;
        self.set_geometry_data_matrices(slim_data);

        slim_data.soft_const_p = 10.0e100; // penalty for violating pins
        slim_data.slim_energy = SlimEnergy::SymmetricDirichlet;

        self.initialize_if_needed(slim_data);
        self.actions.push(Action::TransformInitializationIfNecessary);
        self.actions.push(Action::CorrectMeshSurfaceAreaIfNecessary);
        self.actions.push(Action::SlimPrecompute { soft_const_p: slim_data.soft_const_p });
    }

    fn combine_matrices_of_pinned_and_boundary_vertices(&mut self) {
        // Boundary vertices occupy indices 0..boundary count; their
        // pin positions are their current UVs. Explicit pins beyond
        // the highest boundary index are appended (also at their
        // current UVs, upstream behaviour).
        let mut indices = self.boundary_vertex_indices.clone();
        let mut positions: Vec<[f64; 2]> =
            self.uv_positions2d[..self.number_of_boundary_vertices].to_vec();
        let highest = self
            .boundary_vertex_indices
            .last()
            .map(|&i| i as i64)
            .unwrap_or(-1);
        for &vertex_index in &self.explicitly_pinned_vertex_indices {
            if vertex_index as i64 > highest {
                indices.push(vertex_index);
                positions.push(self.uv_positions2d[vertex_index]);
            }
        }
        self.number_of_pinned_vertices = indices.len();
        self.pinned_vertex_indices = indices;
        self.positions_of_pinned_vertices2d = positions;
    }

    /// Fixed border: pin boundary vertices in addition to explicit
    /// pins; otherwise only the explicit pins.
    pub fn retrieve_pinned_vertices(&mut self, border_vertices_are_pinned: bool) {
        if border_vertices_are_pinned {
            self.combine_matrices_of_pinned_and_boundary_vertices();
        } else {
            self.pinned_vertex_indices = self.explicitly_pinned_vertex_indices.clone();
            self.positions_of_pinned_vertices2d =
                self.positions_of_explicitly_pinned_vertices2d.clone();
        }
    }

    fn initialize_if_needed(&mut self, slim_data: &mut SlimData) {
        debug_assert!(slim_data.valid);
        if !slim_data.skip_initialization {
            self.initialize_uvs(slim_data);
        }
    }

    fn initialize_uvs(&mut self, slim_data: &mut SlimData) {
        let mut boundary_uv = vec![[0.0, 0.0]; self.boundary_vertex_indices.len()];
        self.actions.push(Action::MapVerticesToConvexBorder {
            boundary_vertices: boundary_uv.len(),
        });
        map_vertices_to_convex_border(&mut boundary_uv);
        if slim_data.v_o.len() == boundary_uv.len() {
            slim_data.v_o = boundary_uv;
            return;
        }
        // Mean-value-coordinates solve recorded, not executed here.
        self.actions.push(Action::Mvc {
            faces: self.faces_by_vertexindices.len(),
            boundary_vertices: boundary_uv.len(),
        });
    }
}

/// Per-face weight `max_factor^(sign · 2 · ((1 − mean) − 0.5))` from
/// the mean vertex weight of the face; all ones when unweighted.
fn create_weights_per_face(slim_data: &mut SlimData) {
    if !slim_data.valid {
        return;
    }
    if !slim_data.with_weighted_parameterization {
        slim_data.weight_per_face_map = vec![1.0; slim_data.f.len()];
        return;
    }
    let sign = if slim_data.weight_influence >= 0.0 { 1.0 } else { -1.0 };
    let max_factor = slim_data.weight_influence.abs() + 1.0;
    slim_data.weight_per_face_map = slim_data
        .f
        .iter()
        .map(|&[i0, i1, i2]| {
            let mean = (slim_data.weightmap[i0] + slim_data.weightmap[i1] + slim_data.weightmap[i2])
                / 3.0;
            let flipped_mean = 1.0 - mean;
            max_factor.powf(sign * 2.0 * (flipped_mean as f64 - 0.5)) as f32
        })
        .collect();
}

fn count_flips(f: &[[usize; 3]], uv: &[[f64; 2]]) -> usize {
    f.iter()
        .filter(|&&[i0, i1, i2]| {
            let (p, q, r) = (uv[i0], uv[i1], uv[i2]);
            p[0] * (q[1] - r[1]) + q[0] * (r[1] - p[1]) + r[0] * (p[1] - q[1]) < 0.0
        })
        .count()
}

fn map_vertices_to_convex_border(positions: &mut [[f64; 2]]) {
    let angle = 2.0 * std::f64::consts::PI / positions.len() as f64;
    for (i, p) in positions.iter_mut().enumerate() {
        p[0] = (angle * i as f64).cos() * 0.5 + 0.5;
        p[1] = (angle * i as f64).sin() * 0.5 + 0.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chart() -> MatrixTransferChart {
        // One triangle; column-major v = x...,y...,z... and uv = u...,v...
        MatrixTransferChart {
            verts_num: 3,
            faces_num: 1,
            pinned_vertices_num: 1,
            boundary_vertices_num: 3,
            edges_num: 0,
            v_matrices: vec![0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
            uv_matrices: vec![0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            pp_matrices: vec![0.25, 0.75],
            el_vectors: vec![1.0, 1.0, 1.0],
            w_vectors: vec![0.0, 0.5, 1.0],
            f_matrices: vec![0, 1, 2],
            p_matrices: vec![2],
            e_matrices: vec![0, 1, 2, 1, 2, 0],
            b_vectors: vec![0, 1, 2],
        }
    }
    #[test]
    fn reshapes_column_major_and_pins_boundary() {
        let mt = MatrixTransfer { fixed_boundary: true, use_weights: false, weight_influence: 0.0 };
        let data = GeometryData::new(&mt, &chart());
        assert_eq!(data.vertex_positions3d[1], [1.0, 0.0, 0.0]);
        assert_eq!(data.faces_by_vertexindices, vec![[0, 1, 2]]);
        assert_eq!(data.number_of_edges_twice, 3);
        // Explicit pin 2 is within the boundary range: not duplicated.
        assert_eq!(data.pinned_vertex_indices, vec![0, 1, 2]);
        assert_eq!(data.number_of_pinned_vertices, 3);
    }
    #[test]
    fn explicit_pins_only_when_border_free() {
        let mt = MatrixTransfer::default();
        let data = GeometryData::new(&mt, &chart());
        assert_eq!(data.pinned_vertex_indices, vec![2]);
        assert_eq!(data.positions_of_pinned_vertices2d, vec![[0.25, 0.75]]);
    }
    #[test]
    fn construct_records_actions_and_weights() {
        let mt = MatrixTransfer { fixed_boundary: false, use_weights: true, weight_influence: 1.0 };
        let mut data = GeometryData::new(&mt, &chart());
        let mut slim = SlimData::default();
        data.construct_slim_data(&mut slim, true, 0);
        assert!(slim.skip_initialization); // flip-free map, skip allowed
        assert_eq!(slim.soft_const_p, 10.0e100);
        // mean weight 0.5 -> flipped 0.5 -> factor 2^0 = 1
        assert_eq!(slim.weight_per_face_map, vec![1.0]);
        assert_eq!(
            data.actions,
            vec![
                Action::CountFlips { faces: 1 },
                Action::TransformInitializationIfNecessary,
                Action::CorrectMeshSurfaceAreaIfNecessary,
                Action::SlimPrecompute { soft_const_p: 10.0e100 },
            ]
        );
    }
}
