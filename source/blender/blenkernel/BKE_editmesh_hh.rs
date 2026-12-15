//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_editmesh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `EditMesh`: the edit-mode mesh wrapper — creation/copying, loop
/// triangle tessellation (with partial-update ranges), vertex
/// coordinate extraction and object vert-reference remapping.
/// Omission: BMesh operators, shape-key and orig-index layers.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_editmesh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 193;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }

/// Minimal BMesh-like edit mesh: verts, edges, polygon faces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub verts: Vec<Vec3>,
    pub vert_selected: Vec<bool>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub face_selected: Vec<bool>,
}
impl BMesh {
    pub fn new(verts: Vec<Vec3>, faces: Vec<Vec<u32>>) -> Self {
        let vert_selected = vec![false; verts.len()];
        let face_selected = vec![false; faces.len()];
        let mut edges: Vec<[u32; 2]> = Vec::new();
        for face in &faces {
            for i in 0..face.len() {
                let e = [face[i], face[(i + 1) % face.len()]];
                let key = if e[0] < e[1] { e } else { [e[1], e[0]] };
                if !edges.contains(&key) { edges.push(key); }
            }
        }
        Self { verts, vert_selected, edges, faces, face_selected }
    }
    pub fn face_normal(&self, face: usize) -> Vec3 {
        let f = &self.faces[face];
        if f.len() < 3 { return [0.0, 0.0, 1.0]; }
        // Newell's method, robust for n-gons.
        let mut n = [0.0; 3];
        for i in 0..f.len() {
            let a = self.verts[f[i] as usize];
            let b = self.verts[f[(i + 1) % f.len()] as usize];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        vnorm(n)
    }
    pub fn face_center(&self, face: usize) -> Vec3 {
        let f = &self.faces[face];
        if f.is_empty() { return [0.0; 3]; }
        let sum = f.iter().fold([0.0; 3], |acc, v| vadd(acc, self.verts[*v as usize]));
        vscale(sum, 1.0 / f.len() as f32)
    }
    pub fn vert_normals(&self) -> Vec<Vec3> {
        let mut normals = vec![[0.0; 3]; self.verts.len()];
        for face in 0..self.faces.len() {
            let n = self.face_normal(face);
            for v in &self.faces[face] {
                normals[*v as usize] = vadd(normals[*v as usize], n);
            }
        }
        normals.iter().map(|n| vnorm(*n)).collect()
    }
    /// Loop triangles (fan tessellation) with owning face index.
    pub fn looptris(&self) -> Vec<([u32; 3], usize)> {
        let mut out = Vec::new();
        for (face_index, face) in self.faces.iter().enumerate() {
            for i in 1..face.len().saturating_sub(1) {
                out.push(([face[0], face[i], face[i + 1]], face_index));
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditMesh {
    pub bm: BMesh,
    pub looptris: Vec<([u32; 3], usize)>,
    pub looptri_normals: Vec<Vec3>,
    pub select_mode: u8,
    pub ob_type: i16,
}
impl EditMesh {
    pub fn create(bm: BMesh) -> Self {
        let mut em = Self { bm, ..Self::default() };
        em.looptris_calc();
        em
    }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn looptris_calc(&mut self) {
        self.looptris = self.bm.looptris();
    }
    pub fn looptris_and_normals_calc(&mut self) {
        self.looptris_calc();
        self.looptri_normals = self.looptris.iter()
            .map(|(_, face)| self.bm.face_normal(*face)).collect();
    }
    /// Partial update: only faces in `dirty_faces` are re-tessellated;
    /// other loop triangles are kept.
    pub fn looptris_calc_with_partial(&mut self, dirty_faces: &[bool]) {
        let mut kept: Vec<([u32; 3], usize)> = self.looptris.iter()
            .filter(|(_, face)| !dirty_faces.get(*face).copied().unwrap_or(true))
            .copied().collect();
        for (face_index, face) in self.bm.faces.iter().enumerate() {
            if dirty_faces.get(face_index).copied().unwrap_or(true) {
                for i in 1..face.len().saturating_sub(1) {
                    kept.push(([face[0], face[i], face[i + 1]], face_index));
                }
            }
        }
        kept.sort_by_key(|(_, face)| *face);
        self.looptris = kept;
    }
    pub fn vert_coords_alloc(&self) -> Vec<Vec3> { self.bm.verts.clone() }
    /// Coordinates relative to the object origin (orco-style).
    pub fn vert_coords_alloc_orco(&self, origin: Vec3, scale: Vec3) -> Vec<Vec3> {
        self.bm.verts.iter().map(|v| {
            let d = vsub(*v, origin);
            [d[0] / scale[0].max(f32::EPSILON),
             d[1] / scale[1].max(f32::EPSILON),
             d[2] / scale[2].max(f32::EPSILON)]
        }).collect()
    }
    pub fn eval_orig_map_available(&self) -> bool { !self.looptris.is_empty() }
    pub fn free_data(&mut self) {
        self.bm = BMesh::default();
        self.looptris.clear();
        self.looptri_normals.clear();
    }
}

/// Objects whose modifiers reference specific verts of `object`
/// (vertex-group / hook style references).
pub fn mesh_find_objects_with_vert_references(
    references: &[(u64, u64, Vec<u32>)], object: u64) -> Vec<u64> {
    references.iter()
        .filter(|(_, target, verts)| *target == object && !verts.is_empty())
        .map(|(owner, _, _)| *owner).collect()
}
/// Remap stored vert indices after topology change; unmapped become -1
/// and are dropped.
pub fn mesh_remap_object_vert_indices(indices: &[u32], remap: &[i32]) -> Vec<u32> {
    indices.iter()
        .filter_map(|i| remap.get(*i as usize).copied())
        .filter(|i| *i >= 0)
        .map(|i| i as u32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editmesh() {
        let mesh = BMesh::new(
            vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],
                 [2.0,0.0,0.0],[2.0,1.0,0.0]],
            vec![vec![0,1,2,3], vec![1,4,5,2]]);
        let mut em = EditMesh::create(mesh);
        assert_eq!(em.looptris.len(), 4);
        em.looptris_and_normals_calc();
        assert_eq!(em.looptri_normals.len(), 4);
        em.bm.faces[0] = vec![0, 1, 2];
        em.looptris_calc_with_partial(&[true, false]);
        assert_eq!(em.looptris.len(), 3);
        assert_eq!(mesh_remap_object_vert_indices(&[0, 1, 2], &[5, -1, 7]), vec![5, 7]);
    }
}
