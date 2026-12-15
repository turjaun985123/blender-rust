//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_editmesh_cache.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Edit-mesh derived caches: face/vert normals, face centers and
/// bounds, computed lazily and invalidated on edit.
/// Omission: mesh-wrapper sharing with evaluated meshes.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_editmesh_cache.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;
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

#[derive(Clone, Debug, Default)]
pub struct MeshWrapperCacheData {
    pub face_normals: Option<Vec<Vec3>>,
    pub vert_normals: Option<Vec<Vec3>>,
    pub face_centers: Option<Vec<Vec3>>,
    pub bounds: Option<(Vec3, Vec3)>,
}
impl MeshWrapperCacheData {
    pub fn invalidate(&mut self) { *self = Self::default(); }
}

#[derive(Clone, Debug)]
pub struct EditMeshCache {
    pub mesh: BMesh,
    pub cache: MeshWrapperCacheData,
}
impl EditMeshCache {
    pub fn new(mesh: BMesh) -> Self {
        Self { mesh, cache: MeshWrapperCacheData::default() }
    }
    pub fn ensure_face_normals(&mut self) -> &[Vec3] {
        if self.cache.face_normals.is_none() {
            self.cache.face_normals = Some(
                (0..self.mesh.faces.len()).map(|f| self.mesh.face_normal(f)).collect());
        }
        self.cache.face_normals.as_deref().unwrap()
    }
    pub fn ensure_vert_normals(&mut self) -> &[Vec3] {
        if self.cache.vert_normals.is_none() {
            self.cache.vert_normals = Some(self.mesh.vert_normals());
        }
        self.cache.vert_normals.as_deref().unwrap()
    }
    pub fn ensure_face_centers(&mut self) -> &[Vec3] {
        if self.cache.face_centers.is_none() {
            self.cache.face_centers = Some(
                (0..self.mesh.faces.len()).map(|f| self.mesh.face_center(f)).collect());
        }
        self.cache.face_centers.as_deref().unwrap()
    }
    pub fn calc_minmax(&mut self) -> Option<(Vec3, Vec3)> {
        if self.cache.bounds.is_none() {
            let first = *self.mesh.verts.first()?;
            let (mut lo, mut hi) = (first, first);
            for p in &self.mesh.verts { for i in 0..3 {
                lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]);
            } }
            self.cache.bounds = Some((lo, hi));
        }
        self.cache.bounds
    }
    /// Editing verts invalidates everything derived.
    pub fn tag_changed(&mut self) { self.cache.invalidate(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caches() {
        let mesh = BMesh::new(
            vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            vec![vec![0,1,2,3]]);
        let mut cache = EditMeshCache::new(mesh);
        assert_eq!(cache.ensure_face_normals()[0], [0.0, 0.0, 1.0]);
        assert_eq!(cache.ensure_face_centers()[0], [0.5, 0.5, 0.0]);
        assert_eq!(cache.calc_minmax().unwrap().1, [1.0, 1.0, 0.0]);
        cache.mesh.verts[2] = [1.0, 1.0, 2.0];
        cache.tag_changed();
        assert_eq!(cache.calc_minmax().unwrap().1, [1.0, 1.0, 2.0]);
    }
}
