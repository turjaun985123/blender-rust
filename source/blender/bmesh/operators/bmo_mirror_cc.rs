//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_mirror.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Basic mirror: duplicate input geometry, scale the copy by -1 on `axis`
//! (in the space given by `matrix`), optionally mirror UV layers, then weld
//! duplicated verts whose originals lie within `merge_dist` of the mirror
//! plane back onto those originals.
//! Omissions: shape-key mirroring (`use_shapekey`), full custom-data copy,
//! and operator slot plumbing; UVs are one layer per face loop here instead
//! of N float2 layers, and `matrix` is applied as a plain 4x4 around the
//! axis flip. Self-contained index mesh.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_mirror.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
fn apply(m: &Mat4, p: Vec3) -> Vec3 {
    let mut r = [0.0f32; 3];
    for i in 0..3 {
        r[i] = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3];
    }
    r
}
fn invert_affine(m: &Mat4) -> Option<Mat4> {
    // Inverse of [A|t] via adjugate of the 3x3 part.
    let a = [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]],
             [m[2][0], m[2][1], m[2][2]]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det == 0.0 { return None; }
    let inv_det = 1.0 / det;
    let mut inv = IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            let (r1, r2) = ((i + 1) % 3, (i + 2) % 3);
            let (c1, c2) = ((j + 1) % 3, (j + 2) % 3);
            inv[j][i] = (a[r1][c1] * a[r2][c2] - a[r1][c2] * a[r2][c1]) * inv_det;
        }
    }
    for i in 0..3 {
        inv[i][3] = -(inv[i][0] * m[0][3] + inv[i][1] * m[1][3] + inv[i][2] * m[2][3]);
    }
    Some(inv)
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    /// One UV per loop, parallel to `verts`.
    pub uvs: Vec<[f32; 2]>,
    pub mat_nr: i16,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub vert_alive: Vec<bool>,
    pub edges: Vec<[usize; 2]>,
    pub edge_alive: Vec<bool>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn add_vert(&mut self, co: Vec3) -> usize {
        self.verts.push(co);
        self.vert_alive.push(true);
        self.verts.len() - 1
    }
    pub fn add_edge(&mut self, a: usize, b: usize) -> usize {
        self.edges.push([a, b]);
        self.edge_alive.push(true);
        self.edges.len() - 1
    }
}

/// Slots: `geom` (verts/edges/faces), `merge_dist`, `axis`, `mirror_u`,
/// `mirror_v`, `mirror_udim`, `matrix`.
#[derive(Clone, Debug)]
pub struct MirrorParams {
    pub verts: Vec<usize>,
    pub edges: Vec<usize>,
    pub faces: Vec<usize>,
    pub merge_dist: f32,
    pub axis: usize,
    pub mirror_u: bool,
    pub mirror_v: bool,
    pub mirror_udim: bool,
    pub matrix: Mat4,
}
impl Default for MirrorParams {
    fn default() -> Self {
        Self { verts: vec![], edges: vec![], faces: vec![], merge_dist: 0.0,
               axis: 0, mirror_u: false, mirror_v: false, mirror_udim: false,
               matrix: IDENTITY }
    }
}
/// Slot out: `geom.out` (new elements, post-weld).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MirrorOutput {
    pub verts_out: Vec<usize>,
    pub edges_out: Vec<usize>,
    pub faces_out: Vec<usize>,
}

fn mirror_uv_component(x: f32, udim: bool) -> f32 {
    if udim { x.ceil() - x.rem_euclid(1.0) } else { 1.0 - x }
}

/// `bmo_mirror_exec`. Invalid axis (>2) or singular matrix: no-op, empty out.
pub fn mirror_exec(mesh: &mut Mesh, params: &MirrorParams) -> MirrorOutput {
    let mut out = MirrorOutput::default();
    if params.axis > 2 { return out; }
    let Some(inv) = invert_affine(&params.matrix) else { return out };

    // Duplicate verts (only those referenced / listed), remembering the map
    // the upstream `vert_map.out` would carry.
    let mut vert_map: HashMap<usize, usize> = HashMap::new();
    let mut wanted: Vec<usize> = params.verts.clone();
    for &e in &params.edges {
        if let Some(edge) = mesh.edges.get(e) { wanted.extend_from_slice(edge); }
    }
    for &f in &params.faces {
        if let Some(face) = mesh.faces.get(f) { wanted.extend_from_slice(&face.verts); }
    }
    wanted.sort_unstable();
    wanted.dedup();
    for v in wanted {
        if v >= mesh.verts.len() || !mesh.vert_alive[v] { continue; }
        // Transform into mirror space, flip axis, transform back: this is
        // what the upstream scale operator with `space=matrix` does.
        let mut p = apply(&params.matrix, mesh.verts[v]);
        p[params.axis] = -p[params.axis];
        let mirrored = apply(&inv, p);
        let nv = mesh.add_vert(mirrored);
        vert_map.insert(v, nv);
        out.verts_out.push(nv);
    }
    for &e in &params.edges {
        let Some(edge) = mesh.edges.get(e).copied() else { continue };
        if !mesh.edge_alive[e] { continue; }
        if let (Some(&a), Some(&b)) = (vert_map.get(&edge[0]), vert_map.get(&edge[1])) {
            out.edges_out.push(mesh.add_edge(a, b));
        }
    }
    for &f in &params.faces {
        let Some(face) = mesh.faces.get(f).cloned() else { continue };
        if !face.alive { continue; }
        let mut verts = Vec::with_capacity(face.verts.len());
        let mut ok = true;
        for &v in &face.verts {
            match vert_map.get(&v) { Some(&nv) => verts.push(nv), None => { ok = false; break; } }
        }
        if !ok { continue; }
        // Mirroring reverses winding; upstream relies on the negative
        // scale + normal handling, faces here are reversed explicitly so
        // the copy faces outward.
        verts.reverse();
        let mut uvs = face.uvs.clone();
        uvs.reverse();
        if params.mirror_u || params.mirror_v {
            for uv in uvs.iter_mut() {
                if params.mirror_u { uv[0] = mirror_uv_component(uv[0], params.mirror_udim); }
                if params.mirror_v { uv[1] = mirror_uv_component(uv[1], params.mirror_udim); }
            }
        }
        let nf = mesh.faces.len();
        mesh.faces.push(Face { verts, uvs, mat_nr: face.mat_nr, alive: true });
        out.faces_out.push(nf);
    }

    // Weld: originals within merge_dist of the plane (in mirror space)
    // absorb their duplicates. Faces/edges are re-pointed, dup vert dies.
    let mut weld: HashMap<usize, usize> = HashMap::new(); // dup -> original
    for &v in &params.verts {
        if let Some(&nv) = vert_map.get(&v) {
            let p = apply(&params.matrix, mesh.verts[v]);
            if p[params.axis].abs() <= params.merge_dist {
                weld.insert(nv, v);
            }
        }
    }
    if !weld.is_empty() {
        for face in mesh.faces.iter_mut() {
            for v in face.verts.iter_mut() {
                if let Some(&orig) = weld.get(v) { *v = orig; }
            }
        }
        for edge in mesh.edges.iter_mut() {
            for v in edge.iter_mut() {
                if let Some(&orig) = weld.get(v) { *v = orig; }
            }
        }
        for (&dup, _) in &weld { mesh.vert_alive[dup] = false; }
        out.verts_out.retain(|v| !weld.contains_key(v));
        // Degenerate self-edges created by welding are dropped.
        for &e in &out.edges_out.clone() {
            if mesh.edges[e][0] == mesh.edges[e][1] { mesh.edge_alive[e] = false; }
        }
        out.edges_out.retain(|&e| mesh.edge_alive[e]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn half_quad() -> Mesh {
        let mut m = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]] {
            m.add_vert(co);
        }
        m.faces.push(Face { verts: vec![0, 1, 2, 3],
            uvs: vec![[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]],
            mat_nr: 0, alive: true });
        m
    }
    #[test]
    fn mirror_and_weld_on_plane() {
        let mut mesh = half_quad();
        let out = mirror_exec(&mut mesh, &MirrorParams {
            verts: vec![0, 1, 2, 3], faces: vec![0], merge_dist: 0.001,
            axis: 0, mirror_u: true, ..Default::default()
        });
        assert_eq!(out.faces_out.len(), 1);
        // Two on-plane verts welded away, two new verts remain.
        assert_eq!(out.verts_out.len(), 2);
        let f = &mesh.faces[out.faces_out[0]];
        assert!(f.verts.contains(&0) && f.verts.contains(&3));
        assert!(f.uvs.iter().all(|uv| uv[0] >= 0.5));
        let xs: Vec<f32> = f.verts.iter().map(|&v| mesh.verts[v][0]).collect();
        assert!(xs.iter().all(|&x| x <= 0.0));
    }
    #[test]
    fn no_weld_when_far_from_plane() {
        let mut mesh = half_quad();
        let out = mirror_exec(&mut mesh, &MirrorParams {
            verts: vec![1, 2], merge_dist: 0.001, axis: 0, ..Default::default()
        });
        assert_eq!(out.verts_out.len(), 2);
        assert_eq!(mesh.verts[out.verts_out[0]], [-1.0, 0.0, 0.0]);
    }
    #[test]
    fn udim_uv_mirror_stays_in_tile() {
        assert_eq!(mirror_uv_component(2.25, true), 2.75);
        assert_eq!(mirror_uv_component(0.25, false), 0.75);
    }
    #[test]
    fn bad_axis_is_noop() {
        let mut mesh = half_quad();
        let out = mirror_exec(&mut mesh, &MirrorParams {
            verts: vec![0], axis: 7, ..Default::default()
        });
        assert!(out.verts_out.is_empty());
    }
}
