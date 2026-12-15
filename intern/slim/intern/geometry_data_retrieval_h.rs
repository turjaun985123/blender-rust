//! Declaration of `GeometryData`: the view over one transferred
//! chart's flat matrices (Eigen `Map`s upstream; owned row vectors
//! here) that builds a `SLIMData`, decides whether initialization
//! can be skipped, merges boundary vertices into the pin set and
//! runs convex-border initialization when needed. Definitions in
//! `geometry_data_retrieval.cpp`.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/geometry_data_retrieval.h";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

/// One chart's transferred data (stand-in for `MatrixTransferChart`
/// fields read here; flat upstream arrays reshaped to rows).
#[derive(Clone, Debug, Default)]
pub struct ChartData {
    pub verts_num: usize,
    pub faces_num: usize,
    pub pinned_vertices_num: usize,
    pub boundary_vertices_num: usize,
    pub edges_num: usize,
    /// #V×3 vertex positions.
    pub v: Vec<[f64; 3]>,
    /// #V×2 UV positions.
    pub uv: Vec<[f64; 2]>,
    /// #pinned×2 pinned positions (row-major upstream).
    pub pinned_positions: Vec<[f64; 2]>,
    /// Edge lengths, one per directed edge.
    pub edge_lengths: Vec<f64>,
    pub weights: Vec<f32>,
    /// #F×3 faces.
    pub faces: Vec<[usize; 3]>,
    pub pinned_indices: Vec<usize>,
    /// Directed edges; boundary edges appear once.
    pub edges: Vec<[usize; 2]>,
    pub boundary_indices: Vec<usize>,
}

/// Transfer-wide settings read by the constructor.
#[derive(Clone, Copy, Debug, Default)]
pub struct TransferSettings {
    pub fixed_boundary: bool,
    pub use_weights: bool,
    pub weight_influence: f64,
}

/// Geometry view over a chart. Upstream the `Map` members must be
/// declared last (they alias the chart's storage); here the data is
/// owned, so ordering carries no such constraint.
#[derive(Clone, Debug, Default)]
pub struct GeometryData {
    pub columns_2: usize,
    pub columns_3: usize,
    pub number_of_vertices: usize,
    pub number_of_faces: usize,
    /// Directed-edge count: boundary edges counted twice overall
    /// (`edges_num + boundary_vertices_num` upstream).
    pub number_of_edges_twice: usize,
    pub number_of_boundary_vertices: usize,
    pub number_of_pinned_vertices: usize,
    pub use_weights: bool,
    pub weight_influence: f64,
    pub vertex_positions3d: Vec<[f64; 3]>,
    pub uv_positions2d: Vec<[f64; 2]>,
    /// Merged pin positions (explicit pins, plus boundary if fixed).
    pub positions_of_pinned_vertices2d: Vec<[f64; 2]>,
    pub positions_of_explicitly_pinned_vertices2d: Vec<[f64; 2]>,
    pub faces_by_vertexindices: Vec<[usize; 3]>,
    pub edges_by_vertexindices: Vec<[usize; 2]>,
    pub pinned_vertex_indices: Vec<usize>,
    pub explicitly_pinned_vertex_indices: Vec<usize>,
    pub edge_lengths: Vec<f64>,
    pub boundary_vertex_indices: Vec<usize>,
    pub weights_per_vertex: Vec<f32>,
}

/// Operations declared upstream. `SlimData` is generic here because
/// the full definition lives in `slim.h`; the `_cpp` file provides
/// the concrete implementation and its recorded external actions.
pub trait GeometryDataOps<SlimData> {
    fn construct_slim_data(
        &self,
        slim_data: &mut SlimData,
        skip_initialization: bool,
        reflection_mode: i32,
    );
    fn retrieve_pinned_vertices(&mut self, border_vertices_are_pinned: bool);
}
