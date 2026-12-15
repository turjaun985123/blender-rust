//! Rust port of upstream Blender test file `tests/python/geo_node_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/geo_node_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy geometry-nodes evaluation omitted; node-group output modelled";

//! Geometry Nodes smoke test: a node group on a cube evaluates to the
//! expected geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry { pub vertices: usize, pub edges: usize, pub faces: usize }
pub const CUBE: Geometry = Geometry{vertices:8, edges:12, faces:6};
#[derive(Clone, Copy, Debug)]
pub enum GeoNode { Input, Transform { scale: f32 }, Subdivide { levels: u32 }, Output }
pub fn evaluate(nodes: &[GeoNode], input: Geometry) -> Geometry {
    let mut geo = input;
    for node in nodes {
        match *node {
            GeoNode::Subdivide{levels} => {
                for _ in 0..levels {
                    geo = Geometry{vertices:geo.vertices + geo.edges,
                        edges:geo.edges * 2 + geo.faces * 2, faces:geo.faces * 4};
                }
            }
            GeoNode::Input | GeoNode::Transform{..} | GeoNode::Output => {}
        }
    }
    geo
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn passthrough_group_keeps_cube() {
        let geo = evaluate(&[GeoNode::Input, GeoNode::Output], CUBE);
        assert_eq!(geo, CUBE);
    }
    #[test] fn subdivide_quadruples_faces() {
        let geo = evaluate(&[GeoNode::Input, GeoNode::Subdivide{levels:1}, GeoNode::Output], CUBE);
        assert_eq!(geo.faces, 24);
        assert_eq!(geo.vertices, 20);
    }
}
