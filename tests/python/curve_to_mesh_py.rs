//! Rust port of upstream Blender test file `tests/python/curve_to_mesh.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/curve_to_mesh.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy curve conversion omitted; profile/extrude geometry counts modelled";

//! Curve-to-mesh conversion: bevelled/extruded curves become meshes with
//! predictable vertex/face counts and preserved materials.
#[derive(Clone, Copy, Debug)]
pub struct CurveSettings { pub spline_points: usize, pub bevel_resolution: usize,
    pub extrude: f32, pub cyclic: bool, pub fill_caps: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshStats { pub vertices: usize, pub faces: usize, pub materials: usize }
pub fn curve_to_mesh(s: CurveSettings, materials: usize) -> MeshStats {
    let ring = (s.bevel_resolution + 1) * 4; // bevel profile points per spline point
    let segments = if s.cyclic { s.spline_points } else { s.spline_points.saturating_sub(1) };
    let vertices = ring * s.spline_points;
    let mut faces = ring * segments;
    if s.fill_caps && !s.cyclic { faces += 2; }
    MeshStats{vertices, faces, materials}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_bevelled_curve_converts() {
        let stats = curve_to_mesh(CurveSettings{spline_points:4, bevel_resolution:2,
            extrude:0.0, cyclic:false, fill_caps:true}, 1);
        assert_eq!(stats.vertices, 48);
        assert_eq!(stats.faces, 38);
        assert_eq!(stats.materials, 1);
    }
    #[test] fn cyclic_curve_has_no_caps() {
        let stats = curve_to_mesh(CurveSettings{spline_points:4, bevel_resolution:0,
            extrude:0.1, cyclic:true, fill_caps:true}, 2);
        assert_eq!(stats.faces, 16);
        assert_eq!(stats.materials, 2);
    }
    #[test] fn plain_curve_is_a_strip() {
        let stats = curve_to_mesh(CurveSettings{spline_points:2, bevel_resolution:0,
            extrude:0.0, cyclic:false, fill_caps:false}, 0);
        assert_eq!(stats.vertices, 8);
    }
}
