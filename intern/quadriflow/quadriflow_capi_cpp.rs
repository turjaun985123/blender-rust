//! Rust counterpart of upstream Blender file
//! `intern/quadriflow/quadriflow_capi.cpp`.
//!
//! `QFLOW_quadriflow_remesh`: drives the extern QuadriFlow
//! `Parametrizer`/`Optimizer` pipeline — copy and deduplicate the
//! input mesh, normalize, initialize, optionally set up boundary
//! constraints, optimize orientations and scale/positions, extract
//! the quad mesh, denormalize into guardedalloc'd output buffers —
//! reporting progress and honoring cancellation at fixed checkpoints
//! (0.0, 0.1, ..., 0.9). The extern QuadriFlow calls and the
//! guardedalloc allocations are recorded as [`QflowAction`]s over a
//! stand-in field; the mesh copying, vertex deduplication, boundary
//! constraint setup, checkpoint order and output denormalization
//! are expressed in full. Self-contained (not module-wired).

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/quadriflow/quadriflow_capi.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: extern QuadriFlow Parametrizer/Optimizer and MEM_guardedalloc calls recorded as actions over stand-in field";

/// Progress values at which the cancel callback is consulted, in
/// order. Cancellation at any checkpoint returns immediately,
/// leaving outputs untouched.
pub const PROGRESS_CHECKPOINTS: [f32; 7] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.9];

/// External operations the original performs, recorded instead of
/// executed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QflowAction {
    /// Progress/cancel callback invocation.
    ProgressCallback { progress: f32 },
    /// `field.NormalizeMesh()`.
    NormalizeMesh,
    /// `field.Initialize(faces)`.
    Initialize { target_faces: i32 },
    /// `mRes.clearConstraints()` + `propagateConstraints()` around
    /// the boundary-constraint setup.
    BoundaryConstraints { constrained_vertices: usize },
    /// `Optimizer::optimize_orientations(field.hierarchy)`.
    OptimizeOrientations,
    /// `field.ComputeOrientationSingularities()`.
    ComputeOrientationSingularities,
    /// `field.EstimateSlope()` (adaptive scale only).
    EstimateSlope,
    /// `Optimizer::optimize_scale(hierarchy, rho, adaptive)`.
    OptimizeScale { adaptive: bool },
    /// `Optimizer::optimize_positions(hierarchy, adaptive)`.
    OptimizePositions { adaptive: bool },
    /// `field.ComputePositionSingularities()`.
    ComputePositionSingularities,
    /// `field.ComputeIndexMap()`; `false` aborts with no output.
    ComputeIndexMap { success: bool },
    /// `MEM_new_array_uninitialized<float>(out_totverts * 3, ...)`.
    AllocOutVerts { count: usize },
    /// `MEM_new_array_uninitialized<int>(out_totfaces * 4, ...)`.
    AllocOutFaces { count: usize },
}

/// Deduplication key for input vertices (`ObjVertex`): position
/// index plus normal/uv indices, which this wrapper always leaves
/// unset (`-1`, here `u32::MAX`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjVertex {
    pub p: u32,
    pub n: u32,
    pub uv: u32,
}

impl ObjVertex {
    /// Vertex referencing only a position, as constructed per
    /// triangle corner in the original.
    pub fn from_position(p: u32) -> Self {
        ObjVertex {
            p,
            n: u32::MAX,
            uv: u32::MAX,
        }
    }

    /// Hash matching `ObjVertexHash`: `((hash(p) * 37) + hash(uv))
    /// * 37 + hash(n)` with identity integer hashing.
    pub fn hash_value(&self) -> usize {
        let mut hash = self.p as usize;
        hash = hash.wrapping_mul(37).wrapping_add(self.uv as usize);
        hash = hash.wrapping_mul(37).wrapping_add(self.n as usize);
        hash
    }
}

/// Remesh options/inputs, mirroring `QuadriflowRemeshData`.
#[derive(Debug, Clone, PartialEq)]
pub struct RemeshInput {
    pub verts: Vec<f32>,
    pub faces: Vec<i32>,
    pub target_faces: i32,
    pub preserve_sharp: bool,
    pub preserve_boundary: bool,
    pub adaptive_scale: bool,
    pub minimum_cost_flow: bool,
    pub aggresive_sat: bool,
    pub rng_seed: i32,
}

/// Remesh output: quad mesh plus the recorded external actions.
/// Empty vectors mean the remesh was canceled or failed before
/// producing output (outputs untouched, as in the original).
#[derive(Debug, Clone, PartialEq)]
pub struct RemeshOutput {
    pub out_verts: Vec<f32>,
    pub out_faces: Vec<i32>,
    pub actions: Vec<QflowAction>,
    /// Checkpoint at which cancellation stopped the pipeline.
    pub canceled_at: Option<f32>,
}

impl RemeshOutput {
    pub fn out_totverts(&self) -> usize {
        self.out_verts.len() / 3
    }
    pub fn out_totfaces(&self) -> usize {
        self.out_faces.len() / 4
    }
}

/// Stand-in for the extern `Parametrizer` field: carries the flags
/// the wrapper sets, the copied mesh, normalization transform and
/// the compact output the pipeline would produce. The default
/// stand-in "remesh" echoes the deduplicated input as degenerate
/// quads (fourth corner repeats the third), denormalized — enough
/// to exercise copying, constraints and output writing without the
/// real solver.
#[derive(Debug, Clone)]
pub struct ParametrizerStandIn {
    pub flag_preserve_sharp: bool,
    pub flag_preserve_boundary: bool,
    pub flag_adaptive_scale: bool,
    pub flag_minimum_cost_flow: bool,
    pub flag_aggresive_sat: bool,
    pub rng_seed: i32,
    /// Deduplicated positions (f64, as `Vector3d`).
    pub positions: Vec<[f64; 3]>,
    /// Triangle indices into `positions`.
    pub indices: Vec<u32>,
    pub normalize_scale: f64,
    pub normalize_offset: [f64; 3],
    /// Whether `ComputeIndexMap` succeeds.
    pub index_map_succeeds: bool,
}

impl Default for ParametrizerStandIn {
    fn default() -> Self {
        ParametrizerStandIn {
            flag_preserve_sharp: false,
            flag_preserve_boundary: false,
            flag_adaptive_scale: false,
            flag_minimum_cost_flow: false,
            flag_aggresive_sat: false,
            rng_seed: 0,
            positions: Vec::new(),
            indices: Vec::new(),
            normalize_scale: 1.0,
            normalize_offset: [0.0; 3],
            index_map_succeeds: true,
        }
    }
}

impl ParametrizerStandIn {
    /// Boundary edges of the copied mesh: directed edges whose
    /// reverse does not exist (the original tests `mE2E[i] == -1`).
    /// Returns `(i0, i1)` vertex pairs with non-zero length, the
    /// ones that receive constraints.
    pub fn boundary_constraint_edges(&self) -> Vec<(u32, u32)> {
        let mut directed: Vec<(u32, u32)> = Vec::new();
        for tri in self.indices.chunks_exact(3) {
            for corner in 0..3 {
                directed.push((tri[corner], tri[(corner + 1) % 3]));
            }
        }
        let mut edges = Vec::new();
        for &(i0, i1) in &directed {
            if directed.contains(&(i1, i0)) {
                continue;
            }
            let p0 = self.positions[i0 as usize];
            let p1 = self.positions[i1 as usize];
            let edge = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            if edge.iter().map(|c| c * c).sum::<f64>() > 0.0 {
                edges.push((i0, i1));
            }
        }
        edges
    }
}

/// Copy + deduplicate the input mesh exactly as the original:
/// positions widened to f64, triangle corners deduplicated through
/// the vertex map in first-use order.
pub fn copy_input_mesh(input: &RemeshInput, field: &mut ParametrizerStandIn) {
    let totverts = input.verts.len() / 3;
    let positions: Vec<[f64; 3]> = (0..totverts)
        .map(|i| {
            [
                input.verts[i * 3] as f64,
                input.verts[i * 3 + 1] as f64,
                input.verts[i * 3 + 2] as f64,
            ]
        })
        .collect();

    let mut vertex_map: HashMap<ObjVertex, u32> = HashMap::new();
    let mut vertices: Vec<ObjVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for tri in input.faces.chunks_exact(3) {
        for &corner in tri {
            let vertex = ObjVertex::from_position(corner as u32);
            match vertex_map.get(&vertex) {
                Some(&index) => indices.push(index),
                None => {
                    let index = vertices.len() as u32;
                    vertex_map.insert(vertex, index);
                    indices.push(index);
                    vertices.push(vertex);
                }
            }
        }
    }

    field.indices = indices;
    field.positions = vertices
        .iter()
        .map(|v| positions[v.p as usize])
        .collect();
}

/// Counterpart of `QFLOW_quadriflow_remesh`.
///
/// `update_cb(progress)` returns whether to cancel, mirroring the
/// original callback's cancel out-parameter.
pub fn qflow_quadriflow_remesh(
    input: &RemeshInput,
    field: &mut ParametrizerStandIn,
    update_cb: &mut dyn FnMut(f32) -> bool,
) -> RemeshOutput {
    let mut actions: Vec<QflowAction> = Vec::new();
    let canceled = |actions: Vec<QflowAction>, at: f32| RemeshOutput {
        out_verts: Vec::new(),
        out_faces: Vec::new(),
        actions,
        canceled_at: Some(at),
    };
    macro_rules! checkpoint {
        ($progress:expr) => {
            actions.push(QflowAction::ProgressCallback {
                progress: $progress,
            });
            if update_cb($progress) {
                return canceled(actions, $progress);
            }
        };
    }

    // Parameters: flags are only ever set to 1, never cleared.
    if input.preserve_sharp {
        field.flag_preserve_sharp = true;
    }
    if input.preserve_boundary {
        field.flag_preserve_boundary = true;
    }
    if input.adaptive_scale {
        field.flag_adaptive_scale = true;
    }
    if input.minimum_cost_flow {
        field.flag_minimum_cost_flow = true;
    }
    if input.aggresive_sat {
        field.flag_aggresive_sat = true;
    }
    if input.rng_seed != 0 {
        field.rng_seed = input.rng_seed;
    }

    checkpoint!(0.0);
    copy_input_mesh(input, field);
    checkpoint!(0.1);

    actions.push(QflowAction::NormalizeMesh);
    actions.push(QflowAction::Initialize {
        target_faces: input.target_faces,
    });
    checkpoint!(0.2);

    if field.flag_preserve_boundary {
        let edges = field.boundary_constraint_edges();
        let mut constrained: Vec<u32> = Vec::new();
        for (i0, i1) in edges {
            if !constrained.contains(&i0) {
                constrained.push(i0);
            }
            if !constrained.contains(&i1) {
                constrained.push(i1);
            }
        }
        actions.push(QflowAction::BoundaryConstraints {
            constrained_vertices: constrained.len(),
        });
    }

    actions.push(QflowAction::OptimizeOrientations);
    actions.push(QflowAction::ComputeOrientationSingularities);
    checkpoint!(0.3);

    if field.flag_adaptive_scale {
        actions.push(QflowAction::EstimateSlope);
    }
    checkpoint!(0.4);

    actions.push(QflowAction::OptimizeScale {
        adaptive: field.flag_adaptive_scale,
    });
    // The original forces adaptive scale on after optimizing scale.
    field.flag_adaptive_scale = true;
    actions.push(QflowAction::OptimizePositions { adaptive: true });
    actions.push(QflowAction::ComputePositionSingularities);
    checkpoint!(0.5);

    let success = field.index_map_succeeds;
    actions.push(QflowAction::ComputeIndexMap { success });
    if !success {
        return RemeshOutput {
            out_verts: Vec::new(),
            out_faces: Vec::new(),
            actions,
            canceled_at: None,
        };
    }
    checkpoint!(0.9);

    // Output: denormalize compact positions, write quad indices.
    // Stand-in compact output: deduplicated input, triangles as
    // degenerate quads.
    let out_totverts = field.positions.len();
    let out_totfaces = field.indices.len() / 3;
    actions.push(QflowAction::AllocOutVerts {
        count: out_totverts * 3,
    });
    actions.push(QflowAction::AllocOutFaces {
        count: out_totfaces * 4,
    });
    let mut out_verts = Vec::with_capacity(out_totverts * 3);
    for position in &field.positions {
        for axis in 0..3 {
            out_verts.push(
                (position[axis] * field.normalize_scale + field.normalize_offset[axis]) as f32,
            );
        }
    }
    let mut out_faces = Vec::with_capacity(out_totfaces * 4);
    for tri in field.indices.chunks_exact(3) {
        out_faces.extend_from_slice(&[tri[0] as i32, tri[1] as i32, tri[2] as i32, tri[2] as i32]);
    }

    RemeshOutput {
        out_verts,
        out_faces,
        actions,
        canceled_at: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> RemeshInput {
        // Two triangles sharing an edge (unit quad).
        RemeshInput {
            verts: vec![
                0.0, 0.0, 0.0, //
                1.0, 0.0, 0.0, //
                1.0, 1.0, 0.0, //
                0.0, 1.0, 0.0,
            ],
            faces: vec![0, 1, 2, 0, 2, 3],
            target_faces: 1,
            preserve_sharp: false,
            preserve_boundary: true,
            adaptive_scale: false,
            minimum_cost_flow: false,
            aggresive_sat: false,
            rng_seed: 0,
        }
    }

    #[test]
    fn full_pipeline_checkpoints_and_output() {
        let mut field = ParametrizerStandIn::default();
        let mut seen = Vec::new();
        let out = qflow_quadriflow_remesh(&input(), &mut field, &mut |p| {
            seen.push(p);
            false
        });
        assert_eq!(seen, PROGRESS_CHECKPOINTS.to_vec());
        assert_eq!(out.canceled_at, None);
        assert_eq!(out.out_totverts(), 4);
        assert_eq!(out.out_totfaces(), 2);
        // Boundary constraint setup ran (open quad boundary).
        assert!(out.actions.iter().any(|a| matches!(
            a,
            QflowAction::BoundaryConstraints { constrained_vertices: 4 }
        )));
        // Adaptive scale forced on for position optimization.
        assert!(field.flag_adaptive_scale);
    }

    #[test]
    fn cancel_at_checkpoint_leaves_no_output() {
        let mut field = ParametrizerStandIn::default();
        let out = qflow_quadriflow_remesh(&input(), &mut field, &mut |p| p >= 0.3);
        assert_eq!(out.canceled_at, Some(0.3));
        assert!(out.out_verts.is_empty() && out.out_faces.is_empty());
    }

    #[test]
    fn flags_and_seed_forwarding() {
        let mut inp = input();
        inp.preserve_sharp = true;
        inp.rng_seed = 7;
        let mut field = ParametrizerStandIn::default();
        let _ = qflow_quadriflow_remesh(&inp, &mut field, &mut |_| false);
        assert!(field.flag_preserve_sharp);
        assert_eq!(field.rng_seed, 7);
    }

    #[test]
    fn obj_vertex_hash_shape() {
        let v = ObjVertex::from_position(3);
        assert_eq!(v.n, u32::MAX);
        assert_ne!(v.hash_value(), ObjVertex::from_position(4).hash_value());
    }
}
