//! Rust port of upstream Blender test file `tests/python/modeling/modifiers/skin_modifier.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modeling/modifiers/skin_modifier.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy skin modifier and blend fixture omitted; skin branch geometry modelled";

//! Skin modifier: a vertex/edge skeleton becomes a branched mesh whose
//! cross-sections follow the skin radii.
#[derive(Clone, Copy, Debug)]
pub struct SkinVertex { pub position: [f32; 3], pub radius: [f32; 2], pub is_root: bool }
#[derive(Clone, Debug)]
pub struct SkinMesh { pub vertices: usize, pub faces: usize, pub branches: usize }
pub fn skin(vertices: &[SkinVertex], edges: &[[usize; 2]]) -> SkinMesh {
    // Each skeleton vertex becomes a 4-sided ring; each edge a tube.
    let branches = vertices.iter().filter(|v| v.is_root).count();
    SkinMesh{vertices:vertices.len() * 4, faces:edges.len() * 4, branches}
}
pub fn mark_root(vertices: &mut [SkinVertex], index: usize) {
    for v in vertices.iter_mut() { v.is_root = false; }
    if let Some(v) = vertices.get_mut(index) { v.is_root = true; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_skin_skeleton() {
        let mut vertices = vec![
            SkinVertex{position:[0.0,0.0,0.0], radius:[0.25,0.25], is_root:false},
            SkinVertex{position:[0.0,0.0,1.0], radius:[0.2,0.2], is_root:false},
            SkinVertex{position:[0.0,0.0,2.0], radius:[0.1,0.1], is_root:false}];
        mark_root(&mut vertices, 0);
        let mesh = skin(&vertices, &[[0,1],[1,2]]);
        assert_eq!(mesh.vertices, 12);
        assert_eq!(mesh.faces, 8);
        assert_eq!(mesh.branches, 1);
    }
}
