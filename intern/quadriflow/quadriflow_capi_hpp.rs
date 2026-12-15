//! Rust counterpart of upstream Blender file
//! `intern/quadriflow/quadriflow_capi.hpp`.
//!
//! Declaration of the QuadriFlow remesh entry point and its data
//! struct: input triangle mesh, output quad mesh (allocated by the
//! callee), and remeshing options. The original uses raw pointers
//! and counts; here the shape is expressed with slices/vectors
//! keeping field names and semantics, including the original's
//! `aggresive_sat` spelling. The implementation lives in the
//! counterpart of `quadriflow_capi.cpp`. Self-contained (not
//! module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/quadriflow/quadriflow_capi.hpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "QUADRIFLOW_CAPI_HPP";

/// Name of the declared entry point.
pub const ENTRY_POINT: &str = "QFLOW_quadriflow_remesh";

/// Components per input vertex / output vertex.
pub const VERTEX_COMPONENTS: usize = 3;

/// Indices per input face (triangles).
pub const INPUT_FACE_INDICES: usize = 3;

/// Indices per output face (quads).
pub const OUTPUT_FACE_INDICES: usize = 4;

/// Remesh data (`QuadriflowRemeshData`): inputs are borrowed,
/// outputs are filled in by the callee (allocated with guardedalloc
/// in the original, owned by the caller afterwards).
#[derive(Debug, Clone, PartialEq)]
pub struct QuadriflowRemeshData {
    /// Input vertex positions, `totverts * 3` floats.
    pub verts: Vec<f32>,
    /// Input triangle indices, `totfaces * 3` ints.
    pub faces: Vec<i32>,
    pub totfaces: usize,
    pub totverts: usize,

    /// Output vertex positions, `out_totverts * 3` floats.
    pub out_verts: Vec<f32>,
    /// Output quad indices, `out_totfaces * 4` ints.
    pub out_faces: Vec<i32>,
    pub out_totverts: usize,
    pub out_totfaces: usize,

    /// Desired number of output faces.
    pub target_faces: i32,
    pub preserve_sharp: bool,
    pub preserve_boundary: bool,
    pub adaptive_scale: bool,
    pub minimum_cost_flow: bool,
    /// Original spelling kept.
    pub aggresive_sat: bool,
    /// RNG seed; 0 leaves the library default.
    pub rng_seed: i32,
}

impl QuadriflowRemeshData {
    /// Empty data with the given input mesh and defaults (all
    /// options off, no outputs yet).
    pub fn new(verts: Vec<f32>, faces: Vec<i32>, target_faces: i32) -> Self {
        let totverts = verts.len() / VERTEX_COMPONENTS;
        let totfaces = faces.len() / INPUT_FACE_INDICES;
        QuadriflowRemeshData {
            verts,
            faces,
            totfaces,
            totverts,
            out_verts: Vec::new(),
            out_faces: Vec::new(),
            out_totverts: 0,
            out_totfaces: 0,
            target_faces,
            preserve_sharp: false,
            preserve_boundary: false,
            adaptive_scale: false,
            minimum_cost_flow: false,
            aggresive_sat: false,
            rng_seed: 0,
        }
    }

    /// Whether the input buffers match the declared counts.
    pub fn input_consistent(&self) -> bool {
        self.verts.len() == self.totverts * VERTEX_COMPONENTS
            && self.faces.len() == self.totfaces * INPUT_FACE_INDICES
    }

    /// Whether outputs have been filled in (a completed remesh).
    pub fn has_output(&self) -> bool {
        self.out_totverts > 0
            && self.out_verts.len() == self.out_totverts * VERTEX_COMPONENTS
            && self.out_faces.len() == self.out_totfaces * OUTPUT_FACE_INDICES
    }

    /// Whether the RNG seed should be forwarded to the library
    /// (the original only sets it when non-zero).
    pub fn forwards_rng_seed(&self) -> bool {
        self.rng_seed != 0
    }
}

/// Progress callback shape (`update_cb`): called with a progress
/// fraction in `[0, 1]`; setting the cancel flag aborts the remesh.
pub type UpdateCallback<'a> = &'a mut dyn FnMut(f32, &mut bool);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_derives_counts() {
        let data = QuadriflowRemeshData::new(
            vec![0.0; 9],
            vec![0, 1, 2],
            100,
        );
        assert_eq!(data.totverts, 3);
        assert_eq!(data.totfaces, 1);
        assert!(data.input_consistent());
        assert!(!data.has_output());
        assert!(!data.forwards_rng_seed());
    }

    #[test]
    fn output_shape() {
        let mut data = QuadriflowRemeshData::new(vec![0.0; 3], vec![], 4);
        data.out_totverts = 4;
        data.out_verts = vec![0.0; 12];
        data.out_totfaces = 1;
        data.out_faces = vec![0, 1, 2, 3];
        assert!(data.has_output());
        data.rng_seed = 42;
        assert!(data.forwards_rng_seed());
    }
}
