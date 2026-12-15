//! Edge-ring preselection preview (`EditMesh_PreSelEdgeRing`), mirroring
//! `editmesh_preselect_edgering.cc`: from a hovered edge, walk the edge
//! ring (opposite edges of quads) collecting preview segments and, for a
//! loop-cut factor, preview verts along the ring edges.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_preselect_edgering.cc";
pub const ORIGINAL_LINES: u32 = 371;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self([self.0[0] + (o.0[0] - self.0[0]) * t,
              self.0[1] + (o.0[1] - self.0[1]) * t,
              self.0[2] + (o.0[2] - self.0[2]) * t])
    }
}

/// Stand-in mesh: faces as edge-index loops in winding order.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>, pub edges: Vec<(usize, usize)>,
    pub faces: Vec<Vec<usize>>,
}
impl Mesh {
    pub fn edge_faces(&self, e: usize) -> Vec<usize> {
        self.faces.iter().enumerate().filter(|(_, f)| f.contains(&e))
            .map(|(i, _)| i).collect()
    }
    pub fn quad_opposite(&self, face: usize, e: usize) -> Option<usize> {
        let f = &self.faces[face];
        if f.len() != 4 { return None; }
        f.iter().position(|&x| x == e).map(|i| f[(i + 2) % 4])
    }
    pub fn other_vert(&self, e: usize, v: usize) -> usize {
        let (a, b) = self.edges[e]; if a == v { b } else { a }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EditMeshPreSelEdgeRing { pub edges: Vec<[Vec3; 2]>, pub verts: Vec<Vec3> }
impl EditMeshPreSelEdgeRing {
    pub fn create() -> Self { Self::default() }
    pub fn clear(&mut self) { self.edges.clear(); self.verts.clear(); }
    pub fn destroy(self) {}
    pub fn is_empty(&self) -> bool { self.edges.is_empty() && self.verts.is_empty() }
    pub fn draw(&self, m: &[[f32; 4]; 4]) -> (Vec<[Vec3; 2]>, Vec<Vec3>) {
        if self.is_empty() { return (Vec::new(), Vec::new()); }
        let xf = |p: Vec3| Vec3([
            m[0][0] * p.0[0] + m[0][1] * p.0[1] + m[0][2] * p.0[2] + m[0][3],
            m[1][0] * p.0[0] + m[1][1] * p.0[1] + m[1][2] * p.0[2] + m[1][3],
            m[2][0] * p.0[0] + m[2][1] * p.0[1] + m[2][2] * p.0[2] + m[2][3]]);
        (self.edges.iter().map(|s| [xf(s[0]), xf(s[1])]).collect(),
         self.verts.iter().map(|&v| xf(v)).collect())
    }
}

pub fn edgering_vcos_get_pair(mesh: &Mesh, e: usize, cage: Option<&[Vec3]>) -> [Vec3; 2] {
    let (a, b) = mesh.edges[e];
    let pos = |v: usize| cage.and_then(|c| c.get(v).copied()).unwrap_or(mesh.verts[v]);
    [pos(a), pos(b)]
}
/// `edgering_vcos_get`: both edges of a ring step, ordered pairs.
pub fn edgering_vcos_get(mesh: &Mesh, v: [[usize; 2]; 2],
    cage: Option<&[Vec3]>) -> [[Vec3; 2]; 2] {
    let pos = |x: usize| cage.and_then(|c| c.get(x).copied()).unwrap_or(mesh.verts[x]);
    [[pos(v[0][0]), pos(v[0][1])], [pos(v[1][0]), pos(v[1][1])]]
}

/// Order next ring edge's verts to match previous orientation
/// (nearest-endpoint to the anchor vert of the previous edge).
pub fn edgering_find_order(mesh: &Mesh, eed_last: usize, eed: usize,
    eve_last: usize) -> [usize; 2] {
    let anchor = mesh.other_vert(eed_last, eve_last);
    let (a, b) = mesh.edges[eed];
    let d = |x: usize| (0..3).map(|i| (mesh.verts[anchor].0[i] - mesh.verts[x].0[i]).powi(2)).sum::<f32>();
    if d(a) <= d(b) { [a, b] } else { [b, a] }
}

/// Walk ring through quads both ways; stop at non-quad/boundary/close.
pub fn edge_ring(mesh: &Mesh, start: usize) -> Vec<usize> {
    let mut ring = vec![start];
    for dir in 0..2 {
        let mut cur = start;
        let mut came_from: Option<usize> = None;
        loop {
            let faces = mesh.edge_faces(cur);
            let next_face = match came_from {
                None => faces.get(dir).copied(),
                Some(prev) => faces.iter().copied().find(|&f| f != prev),
            };
            let Some(face) = next_face else { break };
            let Some(opp) = mesh.quad_opposite(face, cur) else { break };
            if ring.contains(&opp) { break; }
            ring.push(opp);
            came_from = Some(face);
            cur = opp;
        }
    }
    ring
}

pub fn update_edges_from_edge(psel: &mut EditMeshPreSelEdgeRing, mesh: &Mesh,
    e: usize, cage: Option<&[Vec3]>) {
    psel.edges = edge_ring(mesh, e).iter()
        .map(|&re| edgering_vcos_get_pair(mesh, re, cage)).collect();
}
pub fn update_verts_from_edge(psel: &mut EditMeshPreSelEdgeRing, mesh: &Mesh,
    e: usize, fac: f32, cage: Option<&[Vec3]>) {
    psel.verts = edge_ring(mesh, e).iter().map(|&re| {
        let [a, b] = edgering_vcos_get_pair(mesh, re, cage);
        a.lerp(b, fac.clamp(0.0, 1.0))
    }).collect();
}
pub fn edbm_preselect_edgering_update_from_edge(psel: &mut EditMeshPreSelEdgeRing,
    mesh: &Mesh, e: Option<usize>, fac: Option<f32>, cage: Option<&[Vec3]>) {
    psel.clear();
    if let Some(e) = e {
        update_edges_from_edge(psel, mesh, e, cage);
        if let Some(fac) = fac { update_verts_from_edge(psel, mesh, e, fac, cage); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip() -> Mesh {
        let verts = (0..6).map(|i| Vec3([(i % 3) as f32, (i / 3) as f32, 0.0])).collect();
        Mesh { verts,
            edges: vec![(0, 3), (3, 4), (4, 1), (1, 0), (4, 5), (5, 2), (2, 1)],
            faces: vec![vec![0, 1, 2, 3], vec![2, 4, 5, 6]] }
    }
    #[test]
    fn ring_walks_quads() {
        let mut ring = edge_ring(&strip(), 0);
        ring.sort_unstable();
        assert_eq!(ring, vec![0, 2, 5]);
    }
    #[test]
    fn update_edges_and_midpoints() {
        let m = strip();
        let mut psel = EditMeshPreSelEdgeRing::create();
        edbm_preselect_edgering_update_from_edge(&mut psel, &m, Some(0), Some(0.5), None);
        assert_eq!(psel.edges.len(), 3);
        assert_eq!(psel.verts[0], Vec3([0.0, 0.5, 0.0]));
        edbm_preselect_edgering_update_from_edge(&mut psel, &m, None, None, None);
        assert!(psel.is_empty());
    }
    #[test]
    fn cage_overrides() {
        let m = strip();
        let cage: Vec<Vec3> = m.verts.iter().map(|v| Vec3([v.0[0], v.0[1], 9.0])).collect();
        assert_eq!(edgering_vcos_get_pair(&m, 0, Some(&cage))[0].0[2], 9.0);
    }
}
