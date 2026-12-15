//! Declarations for SLIM surface-area compensation: rescaling the 3D
//! mesh before solving and the resulting UV map afterwards so the map
//! keeps the area of the pre-initialized parametrization. Definitions
//! live in `area_compensation.cpp` (see `area_compensation_cpp.rs`).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/area_compensation.h";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// Minimal stand-in for `slim::SLIMData` (full definition in `slim.h`)
/// carrying only the fields these two functions read or write.
/// `v` is #V×3 mesh positions, `v_o` is #V×2 UV positions, `f` is
/// #F×3 triangle indices and `b` the pinned-vertex indices.
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v: Vec<[f64; 3]>,
    pub v_o: Vec<[f64; 2]>,
    pub f: Vec<[usize; 3]>,
    pub b: Vec<usize>,
    pub skip_initialization: bool,
    pub expected_surface_area_of_resulting_map: f64,
}

/// The two upstream free functions, as a trait so the header stays a
/// pure declaration surface.
pub trait AreaCompensation {
    /// After solving: if the mesh was rescaled and no vertices are
    /// pinned, scale `v_o` back to the expected map area.
    fn correct_map_surface_area_if_necessary(&mut self);
    /// Before solving: if initialization is skipped or pins exist,
    /// record the current map area and scale `v` to match it.
    fn correct_mesh_surface_area_if_necessary(&mut self);
}
