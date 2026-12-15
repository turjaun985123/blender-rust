//! Winged-edge construction and queries: making faces (deduplicating
//! shared edges into twin oriented pairs), area, boundary tests.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WEdge.cpp";
pub const ORIGINAL_LINES: u32 = 726;
pub const STATUS: &str = "written-partial: copy/duplicate semantics via Clone; incoming-edge iterator as index walk";
use std::collections::HashMap;
pub type Vec3f = [f32; 3];
fn sub(a: Vec3f, b: Vec3f) -> Vec3f { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3f, b: Vec3f) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: Vec3f) -> f32 { dot(a, a).sqrt() }

#[derive(Clone, Debug, PartialEq)]
pub struct WVertex { pub id: i32, pub vertex: Vec3f, pub edge_list: Vec<usize>,
    pub smooth: bool, pub border: i16 }
impl WVertex {
    pub fn new(v: Vec3f) -> Self {
        Self { id: 0, vertex: v, edge_list: Vec::new(), smooth: true, border: -1 }
    }
    pub fn add_edge(&mut self, e: usize) {
        if !self.edge_list.contains(&e) { self.edge_list.push(e); }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WOEdge {
    pub a_cw: Option<usize>, pub b_cw: Option<usize>,
    pub a_ccw: Option<usize>, pub b_ccw: Option<usize>,
    pub a_vertex: usize, pub b_vertex: usize,
    pub a_face: Option<usize>, pub b_face: Option<usize>,
    pub owner: Option<usize>, pub vec: Vec3f, pub angle: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WEdge { pub a_oedge: Option<usize>, pub b_oedge: Option<usize>,
    pub n_oedges: i16, pub mark: bool, pub id: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WFace { pub oedge_list: Vec<usize>, pub normal: Vec3f, pub id: i32,
    pub frs_material_index: u32, pub mark: bool,
    pub vertices_normals: Vec<Vec3f>, pub vertices_tex_coords: Vec<[f32; 2]> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WShape {
    pub vertices: Vec<WVertex>, pub edges: Vec<WEdge>, pub faces: Vec<WFace>,
    pub oedges: Vec<WOEdge>, pub id: i32, pub name: String, pub library_path: String,
    edge_map: HashMap<(usize, usize), usize>,
}
impl WShape {
    pub fn new(id: i32) -> Self { Self { id, ..Self::default() } }
    pub fn add_vertex(&mut self, v: Vec3f) -> usize {
        let id = self.vertices.len() as i32;
        self.vertices.push(WVertex { id, ..WVertex::new(v) });
        self.vertices.len() - 1
    }
    /// Oriented edge a->b for `face`, reusing the twin of an existing
    /// b->a edge so shared edges end up with two oriented halves.
    fn make_oedge(&mut self, a: usize, b: usize, face: usize) -> usize {
        let oe = self.oedges.len();
        let vec = sub(self.vertices[b].vertex, self.vertices[a].vertex);
        self.oedges.push(WOEdge { a_vertex: a, b_vertex: b, a_face: Some(face),
            vec, angle: vec[1].atan2(vec[0]), ..WOEdge::default() });
        let key = (a.min(b), a.max(b));
        let edge = match self.edge_map.get(&key) {
            Some(&e) => {
                if self.edges[e].b_oedge.is_none() {
                    self.edges[e].b_oedge = Some(oe);
                    self.edges[e].n_oedges += 1;
                }
                e
            }
            None => {
                let e = self.edges.len();
                self.edges.push(WEdge { a_oedge: Some(oe), n_oedges: 1,
                    id: e as i32, ..WEdge::default() });
                self.edge_map.insert(key, e);
                e
            }
        };
        self.oedges[oe].owner = Some(edge);
        // Back-face of each half is the other half's face.
        if let Some(twin) = self.twin(oe) {
            let (f1, f2) = (self.oedges[oe].a_face, self.oedges[twin].a_face);
            self.oedges[oe].b_face = f2;
            self.oedges[twin].b_face = f1;
        }
        self.vertices[a].add_edge(edge);
        self.vertices[b].add_edge(edge);
        oe
    }
    pub fn twin(&self, oe: usize) -> Option<usize> {
        let owner = self.oedges[oe].owner?;
        let e = &self.edges[owner];
        if e.a_oedge == Some(oe) { e.b_oedge } else { e.a_oedge }
    }
    /// Previous oriented edge on the same face (cyclic).
    pub fn prev_on_face(&self, oe: usize) -> Option<usize> {
        let face = self.oedges[oe].a_face?;
        let list = &self.faces[face].oedge_list;
        let pos = list.iter().position(|&x| x == oe)?;
        Some(list[(pos + list.len() - 1) % list.len()])
    }
    pub fn make_face(&mut self, corners: &[usize], material_index: u32,
        normals: &[Vec3f], tex_coords: &[[f32; 2]]) -> Option<usize> {
        if corners.len() < 3 || corners.iter().any(|&c| c >= self.vertices.len()) {
            return None;
        }
        let face = self.faces.len();
        self.faces.push(WFace { id: face as i32, frs_material_index: material_index,
            vertices_normals: normals.to_vec(), vertices_tex_coords: tex_coords.to_vec(),
            ..WFace::default() });
        let mut oes = Vec::new();
        for i in 0..corners.len() {
            oes.push(self.make_oedge(corners[i], corners[(i + 1) % corners.len()], face));
        }
        // Ring links around each endpoint.
        for i in 0..oes.len() {
            let (cur, next) = (oes[i], oes[(i + 1) % oes.len()]);
            self.oedges[cur].b_ccw = Some(next);
            self.oedges[next].a_ccw = Some(cur);
            if let Some(t) = self.twin(cur) { self.oedges[t].b_cw = Some(cur); }
        }
        self.faces[face].oedge_list = oes;
        let pts: Vec<Vec3f> = corners.iter().map(|&c| self.vertices[c].vertex).collect();
        self.faces[face].normal = newell_normal(&pts);
        Some(face)
    }
    pub fn face_vertices(&self, face: usize) -> Vec<usize> {
        self.faces[face].oedge_list.iter().map(|&oe| self.oedges[oe].a_vertex).collect()
    }
    pub fn face_area(&self, face: usize) -> f32 {
        let pts: Vec<Vec3f> = self.face_vertices(face).iter()
            .map(|&v| self.vertices[v].vertex).collect();
        0.5 * norm(newell_vector(&pts))
    }
    /// Edge of `face` opposite corner `v` (triangles), if present.
    pub fn opposite_edge(&self, face: usize, v: usize) -> Option<usize> {
        self.faces[face].oedge_list.iter().copied()
            .find(|&oe| self.oedges[oe].a_vertex != v && self.oedges[oe].b_vertex != v)
    }
    pub fn bordering_faces(&self, face: usize) -> Vec<Option<usize>> {
        self.faces[face].oedge_list.iter().map(|&oe| self.oedges[oe].b_face).collect()
    }
    pub fn vertex_is_boundary(&self, v: usize) -> bool {
        if self.vertices[v].border >= 0 { return self.vertices[v].border == 1; }
        self.vertices[v].edge_list.iter().any(|&e| self.edges[e].n_oedges == 1)
    }
    /// Incoming oriented edges at `v` (those ending there), index walk.
    pub fn incoming_edges(&self, v: usize) -> Vec<usize> {
        self.oedges.iter().enumerate()
            .filter(|(_, oe)| oe.b_vertex == v).map(|(i, _)| i).collect()
    }
    pub fn mean_edge_size(&self) -> f64 {
        if self.edges.is_empty() { return 0.0; }
        let total: f64 = self.edges.iter().filter_map(|e| e.a_oedge)
            .map(|oe| norm(self.oedges[oe].vec) as f64).sum();
        total / self.edges.len() as f64
    }
}
pub fn newell_vector(pts: &[Vec3f]) -> Vec3f {
    let mut n = [0.0f32; 3];
    for i in 0..pts.len() {
        let a = pts[i]; let b = pts[(i + 1) % pts.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}
pub fn newell_normal(pts: &[Vec3f]) -> Vec3f {
    let n = newell_vector(pts); let l = norm(n);
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { n }
}
pub fn triangle_normal(a: Vec3f, b: Vec3f, c: Vec3f) -> Vec3f {
    let n = cross(sub(b, a), sub(c, a)); let l = norm(n);
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { n }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad_pair() -> WShape {
        let mut s = WShape::new(0);
        for p in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]] {
            s.add_vertex(p);
        }
        s.make_face(&[0, 1, 2], 0, &[], &[]).unwrap();
        s.make_face(&[0, 2, 3], 0, &[], &[]).unwrap();
        s
    }
    #[test]
    fn shared_edge_gets_twin() {
        let s = quad_pair();
        assert_eq!(s.edges.len(), 5);
        assert_eq!(s.edges.iter().filter(|e| e.n_oedges == 2).count(), 1);
        assert!((s.face_area(0) - 0.5).abs() < 1e-6);
        assert_eq!(s.faces[0].normal, [0.0, 0.0, 1.0]);
        assert!(s.vertex_is_boundary(1));
        assert_eq!(s.bordering_faces(0).iter().filter(|f| f.is_some()).count(), 1);
    }
    #[test]
    fn opposite_and_prev() {
        let s = quad_pair();
        let opp = s.opposite_edge(0, 1).unwrap();
        assert_eq!((s.oedges[opp].a_vertex, s.oedges[opp].b_vertex), (2, 0));
        let first = s.faces[0].oedge_list[0];
        assert_eq!(s.prev_on_face(first), Some(s.faces[0].oedge_list[2]));
        assert!(s.mean_edge_size() > 0.0);
    }
}
