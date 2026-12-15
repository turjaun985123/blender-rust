//! Rust port of upstream `source/blender/bmesh/operators/bmo_connect_pair.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Connect two verts across faces: build a separating plane from the
//! pair direction and averaged normals, Dijkstra-search (shortest path
//! heap, each element touched once) over plane-crossing edges and
//! on-plane verts, split crossed edges, hand the resulting vert chain
//! to connect-verts. Omissions: upstream per-face branching with
//! two-direction min-distance pruning is reduced to graph neighbours;
//! the final connect_verts sub-operator is the caller's. No copied code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_connect_pair.cc";
pub const ORIGINAL_LINES: u32 = 757;
pub const STATUS: &str = "written-partial";
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
pub const CONNECT_EPS_BASIS: f32 = 0.00001;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct EdgeId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Elem { Vert(VertId), Edge(EdgeId) }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub normals: Vec<[f32;3]>,
    pub edges: Vec<[VertId;2]>, pub faces: Vec<Vec<VertId>> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn add(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn scale(a:[f32;3],s:f32)->[f32;3]{[a[0]*s,a[1]*s,a[2]*s]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn len(a:[f32;3])->f32{dot(a,a).sqrt()}
fn normalize(a:[f32;3])->[f32;3]{let l=len(a); if l>0.0 {scale(a,1.0/l)} else {a}}
fn project_plane(v:[f32;3], plane_no:[f32;3])->[f32;3]{
    sub(v, scale(plane_no, dot(v, plane_no))) }

/// Two-direction closest-intersection tracker (upstream MinDistDir).
#[derive(Clone, Copy, Debug)]
pub struct MinDistDir { pub dist_min: [f32;2], pub dir: [f32;3] }
impl Default for MinDistDir {
    fn default() -> Self { Self { dist_min: [f32::MAX;2], dir: [0.;3] } }
}
impl MinDistDir {
    /// Slot (0 aligned / 1 opposite) this hit improves, if any.
    pub fn test(&self, dist_dir: [f32;3], dist_sq: f32) -> Option<usize> {
        if self.dist_min[0] == f32::MAX { return Some(0); }
        if dot(dist_dir, self.dir) > 0.0 {
            if dist_sq < self.dist_min[0] { return Some(0); }
        } else if dist_sq < self.dist_min[1] { return Some(1); }
        None
    }
    pub fn update(&mut self, dist_dir: [f32;3], slot: usize, dist_sq: f32) {
        if self.dist_min[0] == f32::MAX { self.dir = dist_dir; }
        self.dist_min[slot] = dist_sq;
    }
}
/// Separating plane: rows are (sep axis, pair direction, normal axis)
/// after inversion upstream; only the sep row + offset are used to test
/// crossings, so those are what we keep, plus the full basis.
#[derive(Clone, Copy, Debug)]
pub struct PairPlane { pub sep_axis: [f32;3], pub axis_sep: f32,
    pub basis: [[f32;3];3], pub connect_eps: f32 }
impl PairPlane {
    pub fn diff(&self, co: [f32;3]) -> f32 { dot(self.sep_axis, co) - self.axis_sep }
    pub fn isect_pair(&self, a: [f32;3], b: [f32;3]) -> bool {
        let side = |co| { let d = self.diff(co);
            if d.abs() < self.connect_eps { 0 } else if d < 0.0 { -1 } else { 1 } };
        let (ta, tb) = (side(a), side(b));
        ta != 0 && tb != 0 && ta != tb
    }
    pub fn isect_exact(&self, co: [f32;3]) -> bool {
        self.diff(co).abs() <= self.connect_eps
    }
    pub fn pair_fac(&self, a: [f32;3], b: [f32;3]) -> f32 {
        let (da, db) = (self.diff(a).abs(), self.diff(b).abs());
        if da + db > f32::EPSILON { da/(da+db) } else { 0.5 }
    }
    pub fn pair_co(&self, a: [f32;3], b: [f32;3]) -> [f32;3] {
        add(a, scale(sub(b, a), self.pair_fac(a, b)))
    }
}
pub fn vert_pair_plane(mesh: &Mesh, pair: [VertId;2]) -> PairPlane {
    let eps = 1e-8f32;
    let dir = normalize(sub(mesh.coords[pair[0].0], mesh.coords[pair[1].0]));
    // Align each normal off the direction; unnormalised so normals near
    // the direction count less; flip b if they oppose (flipped faces).
    let na = project_plane(mesh.normals[pair[0].0], dir);
    let mut nb = project_plane(mesh.normals[pair[1].0], dir);
    if dot(na, nb) < 0.0 { nb = scale(nb, -1.0); }
    let mut nor = normalize(add(na, nb));
    let mut tmp = cross(dir, nor);
    if len(tmp) < eps {
        // Normals opposite the direction: any ortho axis (upstream first
        // tries best face-normal projection, then this fallback).
        nor = normalize(if dir[0].abs() < 0.9 {
            cross(dir, [1.,0.,0.]) } else { cross(dir, [0.,1.,0.]) });
        tmp = cross(dir, nor);
    }
    tmp = normalize(tmp);
    // Basis rows (tmp, dir, nor); sep axis is the inverse's x row, which
    // for this orthonormal basis is tmp itself.
    let scale_eps = CONNECT_EPS_BASIS * len(mesh.coords[pair[0].0])
        .max(len(mesh.coords[pair[1].0])).max(1.0);
    PairPlane { sep_axis: tmp, axis_sep: dot(tmp, mesh.coords[pair[0].0]),
        basis: [tmp, dir, nor], connect_eps: scale_eps }
}

#[derive(Clone, Debug)]
struct PathState { dist: f32, co_prev: [f32;3], links: Vec<Elem> }
#[derive(PartialEq)]
struct HeapItem { dist: f32, state: usize }
impl Eq for HeapItem {}
impl PartialOrd for HeapItem {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for HeapItem {
    fn cmp(&self, o: &Self) -> Ordering {
        o.dist.partial_cmp(&self.dist).unwrap_or(Ordering::Equal) }
}

#[derive(Clone, Default, Debug)]
pub struct ConnectPairOutput {
    /// Verts to hand to connect-verts (pair + on-plane + split verts).
    pub verts_out: Vec<VertId>,
    /// Edges split, with their split factor from v1.
    pub split_edges: Vec<(EdgeId, f32, VertId)>,
    pub found: bool,
}
pub fn connect_vert_pair_exec(mesh: &mut Mesh, pair: [VertId;2],
    faces_exclude: &HashSet<usize>, verts_exclude: &HashSet<VertId>)
    -> ConnectPairOutput {
    let mut out = ConnectPairOutput::default();
    if pair[0] == pair[1] { return out; }
    let plane = vert_pair_plane(mesh, pair);
    // Candidate elements: on-plane verts and plane-crossing edges that
    // belong to a non-excluded face (or are wire-adjacent to pair verts).
    let face_of_edge = |e: EdgeId| -> Vec<usize> {
        let [a, b] = mesh.edges[e.0];
        mesh.faces.iter().enumerate()
            .filter(|(_, f)| f.contains(&a) && f.contains(&b))
            .map(|(i, _)| i).collect()
    };
    let elem_co = |mesh: &Mesh, e: Elem| -> [f32;3] {
        match e { Elem::Vert(v) => mesh.coords[v.0],
            Elem::Edge(ed) => { let [a,b] = mesh.edges[ed.0];
                plane.pair_co(mesh.coords[a.0], mesh.coords[b.0]) } }
    };
    // Neighbours of an element: crossing edges / on-plane verts sharing
    // a face with it (edge: faces using it; vert: faces using it, plus
    // on-plane edge-neighbours).
    let neighbours = |mesh: &Mesh, e: Elem, touched: &HashSet<Elem>| -> Vec<Elem> {
        let mut faces: Vec<usize> = Vec::new();
        match e {
            Elem::Edge(ed) => faces = face_of_edge(ed),
            Elem::Vert(v) => faces = mesh.faces.iter().enumerate()
                .filter(|(_, f)| f.contains(&v)).map(|(i,_)| i).collect(),
        }
        let mut result = Vec::new();
        let mut mddir = MinDistDir::default();
        let origin = elem_co(mesh, e);
        for f in faces {
            if faces_exclude.contains(&f) { continue; }
            let face = &mesh.faces[f];
            for i in 0..face.len() {
                let (a, b) = (face[i], face[(i+1)%face.len()]);
                if plane.isect_pair(mesh.coords[a.0], mesh.coords[b.0]) {
                    if let Some(ed) = mesh.edges.iter().position(|e| *e == [a,b] || *e == [b,a]) {
                        let cand = Elem::Edge(EdgeId(ed));
                        if !touched.contains(&cand) {
                            let co = elem_co(mesh, cand);
                            let dd = sub(co, origin);
                            if let Some(slot) = mddir.test(dd, dot(dd,dd)) {
                                mddir.update(dd, slot, dot(dd,dd));
                                result.push(cand);
                            }
                        }
                    }
                }
                if plane.isect_exact(mesh.coords[a.0]) && !verts_exclude.contains(&a) {
                    let cand = Elem::Vert(a);
                    if cand != e && !touched.contains(&cand) { result.push(cand); }
                }
            }
        }
        if let Elem::Vert(v) = e {
            for ed in &mesh.edges {
                let other = if ed[0] == v { Some(ed[1]) }
                    else if ed[1] == v { Some(ed[0]) } else { None };
                if let Some(o) = other {
                    if plane.isect_exact(mesh.coords[o.0])
                        && !verts_exclude.contains(&o)
                        && !touched.contains(&Elem::Vert(o)) {
                        result.push(Elem::Vert(o));
                    }
                }
            }
        }
        result.sort_by_key(|e| match e { Elem::Vert(v) => (0, v.0),
                                          Elem::Edge(e) => (1, e.0) });
        result.dedup();
        result
    };
    // Dijkstra over path states; each element touched at most once
    // across the whole search (upstream ELE_TOUCHED).
    let mut touched: HashSet<Elem> = HashSet::new();
    touched.insert(Elem::Vert(pair[0]));
    let mut states: Vec<Option<PathState>> = vec![Some(PathState {
        dist: 0.0, co_prev: mesh.coords[pair[0].0],
        links: vec![Elem::Vert(pair[0])] })];
    let mut heap = BinaryHeap::new();
    heap.push(HeapItem { dist: 0.0, state: 0 });
    let mut best: Option<PathState> = None;
    while let Some(item) = heap.pop() {
        let Some(state) = states[item.state].take() else { continue };
        if state.links.last() == Some(&Elem::Vert(pair[1])) {
            best = Some(state); break;
        }
        let last = *state.links.last().unwrap();
        for cand in neighbours(mesh, last, &touched) {
            if !touched.insert(cand) { continue; }
            let co = elem_co(mesh, cand);
            let dist = state.dist + len(sub(co, state.co_prev));
            let mut links = state.links.clone(); links.push(cand);
            states.push(Some(PathState { dist, co_prev: co, links }));
            heap.push(HeapItem { dist, state: states.len()-1 });
        }
    }
    out.verts_out = vec![pair[0], pair[1]];
    if let Some(state) = best {
        out.found = true;
        for link in &state.links {
            match *link {
                Elem::Vert(v) => if !out.verts_out.contains(&v) {
                    out.verts_out.push(v); },
                Elem::Edge(ed) => {
                    let [a, b] = mesh.edges[ed.0];
                    let fac = plane.pair_fac(mesh.coords[a.0], mesh.coords[b.0]);
                    let co = plane.pair_co(mesh.coords[a.0], mesh.coords[b.0]);
                    let new_v = VertId(mesh.coords.len());
                    mesh.coords.push(co);
                    mesh.normals.push(normalize(add(
                        mesh.normals[a.0], mesh.normals[b.0])));
                    // Split edge and any face using it.
                    mesh.edges[ed.0] = [a, new_v];
                    mesh.edges.push([new_v, b]);
                    for face in &mut mesh.faces {
                        if let Some(p) = face.iter().position(|v| *v == a) {
                            if face[(p+1)%face.len()] == b {
                                face.insert(p+1, new_v);
                            } else if face[(p+face.len()-1)%face.len()] == b {
                                face.insert(p, new_v);
                            }
                        }
                    }
                    out.split_edges.push((ed, fac, new_v));
                    out.verts_out.push(new_v);
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn across_two_quads() {
        // Strip of two quads; connect bottom-left to bottom-right across
        // the middle edge (plane crosses it, splitting it).
        let mut m = Mesh {
            coords: vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.],
                         [0.,1.,0.],[1.,1.,0.],[2.,1.,0.]],
            normals: vec![[0.,0.,1.];6],
            edges: vec![[VertId(0),VertId(1)],[VertId(1),VertId(2)],
                        [VertId(3),VertId(4)],[VertId(4),VertId(5)],
                        [VertId(0),VertId(3)],[VertId(1),VertId(4)],
                        [VertId(2),VertId(5)]],
            faces: vec![vec![VertId(0),VertId(1),VertId(4),VertId(3)],
                        vec![VertId(1),VertId(2),VertId(5),VertId(4)]] };
        // Pair across the strip vertically through middle verts: on-plane.
        let out = connect_vert_pair_exec(&mut m, [VertId(0), VertId(5)],
            &HashSet::new(), &HashSet::new());
        assert!(out.found, "{out:?}");
        assert!(out.verts_out.contains(&VertId(0)));
        // Same vert pair fails cleanly.
        let out = connect_vert_pair_exec(&mut m, [VertId(0), VertId(0)],
            &HashSet::new(), &HashSet::new());
        assert!(!out.found);
        let mut md = MinDistDir::default();
        assert_eq!(md.test([1.,0.,0.], 4.0), Some(0));
        md.update([1.,0.,0.], 0, 4.0);
        assert_eq!(md.test([-1.,0.,0.], 9.0), Some(1));
        assert_eq!(md.test([1.,0.,0.], 9.0), None);
    }
}
