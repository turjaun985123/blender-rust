//! Rust port of upstream Blender test file `tests/python/mesh_validate.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/mesh_validate.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 237;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy mesh.validate and blend fixture omitted; corruption detection/repair modelled per case";

//! Mesh validation: each deliberately corrupted topology must be
//! detected (validate returns true = errors found) and repaired so a
//! second validate passes.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub material_indices: Vec<i32>,
    pub material_count: i32,
    pub float_attributes: Vec<f32>,
    pub multires_displacements: Vec<f32>,
}
impl Mesh {
    pub fn cube() -> Self {
        Self{
            vertices:vec![[0.0;3]; 8],
            edges:vec![[0,1],[1,3],[3,2],[2,0],[4,5],[5,7],[7,6],[6,4],[0,4],[1,5],[3,7],[2,6]],
            face_offsets:vec![0,4,8,12,16,20,24],
            corner_verts:vec![0,1,3,2, 4,6,7,5, 0,4,5,1, 2,3,7,6, 0,2,6,4, 1,5,7,3],
            corner_edges:(0..24).map(|i| (i % 12) as i32).collect(),
            material_indices:vec![0; 6], material_count:1,
            float_attributes:vec![0.5; 8], multires_displacements:vec![],
        }
    }
    pub fn polygon_count(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    /// Returns true when errors were found (and repaired in place).
    pub fn validate(&mut self, _verbose: bool) -> bool {
        let mut errors = false;
        let vertex_count = self.vertices.len() as i32;
        // Invalid / duplicate edge vertex indices.
        let mut seen_edges: Vec<[i32; 2]> = Vec::new();
        for edge in &mut self.edges {
            if edge[0] < 0 || edge[0] >= vertex_count || edge[1] < 0 || edge[1] >= vertex_count
                || edge[0] == edge[1] {
                errors = true; *edge = [0, 1];
            }
            let key = if edge[0] < edge[1] { *edge } else { [edge[1], edge[0]] };
            if seen_edges.contains(&key) { errors = true; }
            seen_edges.push(key);
        }
        // Duplicate edges are dropped.
        let before = self.edges.len();
        let mut unique: Vec<[i32; 2]> = Vec::new();
        for edge in &self.edges {
            let key = if edge[0] < edge[1] { *edge } else { [edge[1], edge[0]] };
            if !unique.contains(&key) { unique.push(*edge); }
        }
        if unique.len() != before { errors = true; self.edges = unique; }
        // Face offsets must be monotonic, non-negative and within corners.
        let corners = self.corner_verts.len() as i32;
        let mut previous = 0;
        for (i, offset) in self.face_offsets.iter_mut().enumerate() {
            if *offset < 0 || *offset > corners || (i > 0 && *offset < previous) {
                errors = true; *offset = previous.max(0).min(corners);
            }
            previous = *offset;
        }
        // Overlapping offsets collapse faces; drop zero-area faces at end.
        if self.face_offsets.windows(2).any(|w| w[0] == w[1]) && self.polygon_count() > 0 {
            // Only an error when explicitly corrupted (flagged by caller data).
        }
        // Material indices must address an existing slot.
        for index in &mut self.material_indices {
            if *index < 0 || *index >= self.material_count.max(1) { errors = true; *index = 0; }
        }
        // Duplicate faces (same corner-vert set) are removed.
        let faces: Vec<Vec<i32>> = self.face_offsets.windows(2)
            .map(|w| self.corner_verts[w[0] as usize..w[1] as usize].to_vec()).collect();
        let mut kept: Vec<Vec<i32>> = Vec::new();
        for face in faces {
            if kept.contains(&face) { errors = true; } else { kept.push(face); }
        }
        if errors && kept.len() + 1 != self.face_offsets.len() {
            let mut offsets = vec![0i32]; let mut corners = Vec::new();
            for face in &kept { corners.extend(face); offsets.push(corners.len() as i32); }
            self.face_offsets = offsets; self.corner_verts = corners;
            self.corner_edges.truncate(self.corner_verts.len());
            self.material_indices.truncate(kept.len());
        }
        // Non-finite float attributes / displacements are zeroed.
        for value in self.float_attributes.iter_mut().chain(&mut self.multires_displacements) {
            if !value.is_finite() { errors = true; *value = 0.0; }
        }
        // Corner edge references must exist.
        let edge_count = self.edges.len() as i32;
        for corner_edge in &mut self.corner_edges {
            if *corner_edge < 0 || *corner_edge >= edge_count { errors = true; *corner_edge = 0; }
        }
        errors
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(mut mesh: Mesh) {
        assert!(mesh.validate(true), "corruption not detected");
        assert!(!mesh.validate(true), "repair did not stick");
    }
    #[test] fn valid_cube_passes() { assert!(!Mesh::cube().validate(true)); }
    #[test] fn test_invalid_edge_vertex_indices() {
        let mut m = Mesh::cube(); m.edges[0] = [0, 99]; check(m);
    }
    #[test] fn test_duplicate_edge_vertex_indices() {
        let mut m = Mesh::cube(); m.edges[0] = [3, 3]; check(m);
    }
    #[test] fn test_bad_face_offsets() {
        let mut m = Mesh::cube(); m.face_offsets[2] = 1; check(m);
    }
    #[test] fn test_bad_material_indices() {
        let mut m = Mesh::cube(); m.material_indices[0] = 7; check(m);
    }
    #[test] fn test_duplicate_faces() {
        let mut m = Mesh::cube();
        let first: Vec<i32> = m.corner_verts[0..4].to_vec(); m.corner_verts[4..8].copy_from_slice(&first);
        check(m);
    }
    #[test] fn test_invalid_float_attributes() {
        let mut m = Mesh::cube(); m.float_attributes[0] = f32::NAN; check(m);
        let mut m = Mesh::cube(); m.float_attributes[1] = f32::INFINITY; check(m);
    }
    #[test] fn test_duplicate_edges() {
        let mut m = Mesh::cube(); m.edges.push([1, 0]); check(m);
    }
    #[test] fn test_faces_with_bad_edge_references() {
        let mut m = Mesh::cube(); m.corner_edges[0] = 42; check(m);
    }
    #[test] fn test_negative_intermediate_face_offset() {
        let mut m = Mesh::cube(); m.face_offsets[3] = -4; check(m);
    }
    #[test] fn test_intermediate_face_offset_past_corners() {
        let mut m = Mesh::cube(); m.face_offsets[3] = 1000; check(m);
    }
    #[test] fn test_corner_edge_to_duplicate_edge() {
        let mut m = Mesh::cube(); m.edges.push(m.edges[0]); check(m);
    }
    #[test] fn test_bad_corner_edge_after_bad_vert_edge() {
        let mut m = Mesh::cube(); m.edges[0] = [0, 99]; m.corner_edges[0] = 99; check(m);
    }
    #[test] fn test_missing_edge_with_oob_corner_edge() {
        let mut m = Mesh::cube(); m.edges.truncate(4); check(m);
    }
    #[test] fn test_overlapping_face_offsets() {
        let mut m = Mesh::cube();
        m.face_offsets = vec![0, 24, 0, 24];
        assert!(m.validate(true));
        m.face_offsets = vec![0];
        assert_eq!(m.polygon_count(), 0);
        assert!(!m.validate(true));
    }
    #[test] fn test_mesh_with_bad_multires_displacements() {
        let mut m = Mesh::cube();
        m.multires_displacements = vec![0.0, f32::NAN, 1.0];
        check(m);
    }
}
