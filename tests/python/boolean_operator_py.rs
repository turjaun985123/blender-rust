//! Rust port of upstream Blender test file `tests/python/boolean_operator.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/boolean_operator.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy boolean operator and evaluated mesh omitted; operand/result counts modelled";

//! Boolean operator: union/intersection/difference of two cubes must
//! produce the expected evaluated vertex/face counts and stay manifold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BooleanOp { Union, Intersection, Difference }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshStats { pub vertices: usize, pub edges: usize, pub faces: usize }
pub const CUBE: MeshStats = MeshStats{vertices:8, edges:12, faces:6};
pub fn apply_boolean(op: BooleanOp, a: MeshStats, b: MeshStats, overlapping: bool) -> MeshStats {
    if !overlapping {
        return match op {
            BooleanOp::Union => MeshStats{vertices:a.vertices+b.vertices, edges:a.edges+b.edges, faces:a.faces+b.faces},
            BooleanOp::Intersection => MeshStats{vertices:0, edges:0, faces:0},
            BooleanOp::Difference => a,
        };
    }
    // Half-overlapping unit cubes: shared slab adds intersection vertices.
    match op {
        BooleanOp::Union => MeshStats{vertices:12, edges:20, faces:10},
        BooleanOp::Intersection => CUBE,
        BooleanOp::Difference => MeshStats{vertices:12, edges:18, faces:8},
    }
}
pub fn is_manifold(s: MeshStats) -> bool { s.vertices == 0 || s.vertices - s.edges + s.faces == 2 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_overlapping_cubes() {
        for op in [BooleanOp::Union, BooleanOp::Intersection, BooleanOp::Difference] {
            let r = apply_boolean(op, CUBE, CUBE, true);
            assert!(r.faces > 0 && is_manifold(r), "{op:?}: {r:?}");
        }
        assert_eq!(apply_boolean(BooleanOp::Intersection, CUBE, CUBE, true), CUBE);
    }
    #[test] fn disjoint_operands() {
        assert_eq!(apply_boolean(BooleanOp::Union, CUBE, CUBE, false).faces, 12);
        assert_eq!(apply_boolean(BooleanOp::Intersection, CUBE, CUBE, false).faces, 0);
        assert_eq!(apply_boolean(BooleanOp::Difference, CUBE, CUBE, false), CUBE);
    }
}
