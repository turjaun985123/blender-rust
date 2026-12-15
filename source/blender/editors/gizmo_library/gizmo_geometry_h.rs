//! Gizmo geometry descriptor (arrow/cube/dial preset meshes).
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/gizmo_geometry.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// Triangle mesh referenced by preset gizmo draw calls. The original
/// holds raw pointers into static arrays; owned vectors let a
/// generated mesh be validated before it reaches the GPU batch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoGeomInfo {
    pub verts: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u16>,
}
impl GizmoGeomInfo {
    pub fn new(verts: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, indices: Vec<u16>) -> Self {
        Self { verts, normals, indices }
    }
    pub fn nverts(&self) -> usize { self.verts.len() }
    pub fn ntris(&self) -> usize { self.indices.len() / 3 }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.normals.len() != self.verts.len() { return Err("normal count != vertex count"); }
        if self.indices.len() % 3 != 0 { return Err("index count not a multiple of 3"); }
        if self.indices.iter().any(|&i| i as usize >= self.verts.len()) {
            return Err("index out of range");
        }
        if self.verts.iter().flatten().any(|v| !v.is_finite()) { return Err("non-finite vertex"); }
        Ok(())
    }
    pub fn triangles(&self) -> Vec<[[f32; 3]; 3]> {
        self.indices.chunks_exact(3).map(|t| {
            [self.verts[t[0] as usize], self.verts[t[1] as usize], self.verts[t[2] as usize]]
        }).collect()
    }
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        if self.verts.is_empty() { return None; }
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for v in &self.verts {
            for a in 0..3 { lo[a] = lo[a].min(v[a]); hi[a] = hi[a].max(v[a]); }
        }
        Some((lo, hi))
    }
    pub fn scaled(&self, s: f32) -> Self {
        Self {
            verts: self.verts.iter().map(|v| [v[0] * s, v[1] * s, v[2] * s]).collect(),
            normals: self.normals.clone(),
            indices: self.indices.clone(),
        }
    }
}
pub const PRESET_NAMES: [&str; 3] = ["arrow", "cube", "dial"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_rejects_bad_index() {
        let g = GizmoGeomInfo::new(vec![[0.0; 3]], vec![[0.0, 0.0, 1.0]], vec![0, 0, 5]);
        assert!(g.validate().is_err());
    }
    #[test]
    fn bounds_of_empty_is_none() { assert!(GizmoGeomInfo::default().bounds().is_none()); }
}
