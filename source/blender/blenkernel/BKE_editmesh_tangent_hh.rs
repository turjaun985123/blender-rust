//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_editmesh_tangent.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Tangent-space calculation for edit meshes: UV tangents and
/// object-space (orco) tangents per loop, for normal mapping.
/// Omission: MikkTSpace; tangents are the standard derivative-based
/// computation with handedness sign.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_editmesh_tangent.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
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

/// Per-loop tangent + bitangent sign from UV derivatives.
pub fn uv_tangents_calc(mesh: &BMesh, loop_uvs: &[[f32; 2]]) -> Vec<[f32; 4]> {
    let mut tangents = vec![[0.0; 4]; loop_uvs.len()];
    let mut loop_index = 0usize;
    for face in &mesh.faces {
        let face_loops: Vec<usize> = (0..face.len()).map(|i| loop_index + i).collect();
        // Accumulate over fan triangles.
        let mut tangent = [0.0; 3];
        let mut bitangent = [0.0; 3];
        for i in 1..face.len().saturating_sub(1) {
            let idx = [0, i, i + 1];
            let pos: Vec<Vec3> = idx.iter()
                .map(|j| mesh.verts[face[*j] as usize]).collect();
            let uv: Vec<[f32; 2]> = idx.iter()
                .map(|j| loop_uvs.get(face_loops[*j]).copied().unwrap_or([0.0; 2]))
                .collect();
            let e1 = vsub(pos[1], pos[0]);
            let e2 = vsub(pos[2], pos[0]);
            let duv1 = [uv[1][0]-uv[0][0], uv[1][1]-uv[0][1]];
            let duv2 = [uv[2][0]-uv[0][0], uv[2][1]-uv[0][1]];
            let det = duv1[0]*duv2[1] - duv2[0]*duv1[1];
            if det.abs() < f32::EPSILON { continue; }
            let r = 1.0 / det;
            tangent = vadd(tangent, vscale(
                vsub(vscale(e1, duv2[1]), vscale(e2, duv1[1])), r));
            bitangent = vadd(bitangent, vscale(
                vsub(vscale(e2, duv1[0]), vscale(e1, duv2[0])), r));
        }
        let face_index = mesh.faces.iter().position(|f| f == face).unwrap_or(0);
        let normal = mesh.face_normal(face_index);
        // Gram-Schmidt orthogonalize against the normal.
        let t = vnorm(vsub(tangent, vscale(normal, vdot(normal, tangent))));
        let sign = if vdot(vcross(normal, t), bitangent) < 0.0 { -1.0 } else { 1.0 };
        for li in face_loops {
            if li < tangents.len() {
                tangents[li] = [t[0], t[1], t[2], sign];
            }
        }
        loop_index += face.len();
    }
    tangents
}

/// Orco tangents: object-space coordinates act as the UV source, so
/// tangents follow the undeformed shape.
pub fn orco_tangents_calc(mesh: &BMesh, orco: &[Vec3]) -> Vec<[f32; 4]> {
    let uvs: Vec<[f32; 2]> = mesh.faces.iter().flat_map(|face| {
        face.iter().map(|v| {
            let o = orco.get(*v as usize).copied().unwrap_or([0.0; 3]);
            [o[0], o[1]]
        }).collect::<Vec<_>>()
    }).collect();
    uv_tangents_calc(mesh, &uvs)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tangents() {
        let mesh = BMesh::new(
            vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            vec![vec![0,1,2,3]]);
        let uvs = [[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
        let tangents = uv_tangents_calc(&mesh, &uvs);
        assert_eq!(tangents.len(), 4);
        assert!((tangents[0][0] - 1.0).abs() < 1e-6);
        assert_eq!(tangents[0][3], 1.0);
        let orco = mesh.verts.clone();
        assert_eq!(orco_tangents_calc(&mesh, &orco).len(), 4);
    }
}
