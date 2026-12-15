//! Rust port of upstream `source/blender/bmesh/operators/bmo_connect.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Connect tagged verts across faces by splitting polygons between
//! consecutive non-adjacent tagged corners. Omissions: upstream
//! legal/optimal split checks (`BM_face_splits_check_*`) are reduced to
//! a non-degenerate-area test, and duplicate-face cleanup is a set
//! check; tool-flag/slot plumbing is modelled with plain id lists.
//! No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_connect.cc";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct FaceId(pub usize);
pub type EdgeKey = (VertId, VertId);
pub fn edge_key(a: VertId, b: VertId) -> EdgeKey { if a <= b { (a, b) } else { (b, a) } }

#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub coords: Vec<[f32; 3]>,
    pub faces: Vec<Vec<VertId>>,
    pub edges: HashSet<EdgeKey>,
}
fn sub(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn cross(a: [f32;3], b: [f32;3]) -> [f32;3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
impl Mesh {
    pub fn face_area2(&self, f: &[VertId]) -> f32 {
        if f.len() < 3 { return 0.0; }
        let mut n = [0.0f32; 3];
        for i in 0..f.len() {
            let c = cross(self.coords[f[i].0], self.coords[f[(i+1)%f.len()].0]);
            n = [n[0]+c[0], n[1]+c[1], n[2]+c[2]];
        }
        (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt()
    }
    fn add_face_edges(&mut self, f: &[VertId]) {
        for i in 0..f.len() { self.edges.insert(edge_key(f[i], f[(i+1)%f.len()])); }
    }
}

/// Split pairs for one face: consecutive tagged corners (skipping the
/// interior of contiguous tagged runs) that are not already adjacent.
pub fn face_split_pairs(face: &[VertId], tagged: &HashSet<VertId>)
    -> Vec<(usize, usize)> {
    let n = face.len();
    let mut corners: Vec<usize> = Vec::new();
    for i in 0..n {
        if tagged.contains(&face[i])
            && (!tagged.contains(&face[(i+n-1)%n]) || !tagged.contains(&face[(i+1)%n])) {
            corners.push(i);
        }
    }
    if corners.len() < 2 { return Vec::new(); }
    let adjacent = |a: usize, b: usize| (a + 1) % n == b || (b + 1) % n == a;
    let mut pairs = Vec::new();
    for w in corners.windows(2) {
        if !adjacent(w[0], w[1]) { pairs.push((w[0], w[1])); }
    }
    let (first, last) = (corners[0], corners[corners.len()-1]);
    if !adjacent(first, last) && !pairs.contains(&(first, last)) {
        pairs.push((first, last));
    }
    pairs
}

/// Split polygon `face` along corner indices a..b into two polygons.
pub fn split_polygon(face: &[VertId], a: usize, b: usize)
    -> (Vec<VertId>, Vec<VertId>) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let p1: Vec<VertId> = face[lo..=hi].to_vec();
    let mut p2: Vec<VertId> = face[hi..].to_vec();
    p2.extend_from_slice(&face[..=lo]);
    (p1, p2)
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct ConnectOutput { pub edges_out: Vec<EdgeKey>, pub faces_created: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectError { CouldNotConnect }

pub fn connect_verts_exec(mesh: &mut Mesh, verts_in: &[VertId],
    faces_exclude: &HashSet<FaceId>, check_degenerate: bool)
    -> Result<ConnectOutput, ConnectError> {
    let tagged: HashSet<VertId> = verts_in.iter().copied().collect();
    let mut out = ConnectOutput::default();
    let mut seen_edges: HashSet<EdgeKey> = HashSet::new();
    // Adjacent tagged pairs are reported even though nothing is created.
    for face in &mesh.faces {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i+1)%face.len()]);
            if tagged.contains(&a) && tagged.contains(&b) {
                let k = edge_key(a, b);
                if seen_edges.insert(k) { out.edges_out.push(k); }
            }
        }
    }
    // Faces touching tagged verts, >3 sides, not excluded (upstream order
    // is a stack; result set is the same).
    let mut work: Vec<FaceId> = mesh.faces.iter().enumerate()
        .filter(|(i, f)| f.len() > 3 && !faces_exclude.contains(&FaceId(*i))
            && f.iter().any(|v| tagged.contains(v)))
        .map(|(i, _)| FaceId(i)).collect();
    while let Some(fid) = work.pop() {
        let face = mesh.faces[fid.0].clone();
        let pairs = face_split_pairs(&face, &tagged);
        if pairs.is_empty() { continue; }
        // Apply pairs one at a time against the evolving face list,
        // relocating corners by vertex (upstream relocates by loop).
        let mut current = fid;
        for (ia, ib) in pairs {
            let (va, vb) = (face[ia], face[ib]);
            // Find a current piece containing both verts non-adjacently.
            let mut target = None;
            for cand in std::iter::once(current).chain(
                (mesh.faces.len().saturating_sub(out.faces_created)..mesh.faces.len())
                    .map(FaceId)) {
                let f = &mesh.faces[cand.0];
                if let (Some(pa), Some(pb)) = (f.iter().position(|v| *v == va),
                                               f.iter().position(|v| *v == vb)) {
                    let n = f.len();
                    if (pa+1)%n != pb && (pb+1)%n != pa { target = Some((cand, pa, pb)); break; }
                }
            }
            let Some((cand, pa, pb)) = target else { continue };
            let poly = mesh.faces[cand.0].clone();
            let (p1, p2) = split_polygon(&poly, pa, pb);
            if check_degenerate
                && (mesh.face_area2(&p1) <= f32::EPSILON
                    || mesh.face_area2(&p2) <= f32::EPSILON) { continue; }
            if p1.len() < 3 || p2.len() < 3 { return Err(ConnectError::CouldNotConnect); }
            mesh.faces[cand.0] = p1.clone();
            // Duplicate-face guard (upstream kills freshly made doubles).
            let mut key: Vec<VertId> = p2.clone(); key.sort();
            let dup = mesh.faces.iter().any(|f| { let mut k = f.clone(); k.sort(); k == key });
            if !dup {
                mesh.faces.push(p2.clone());
                out.faces_created += 1;
                current = FaceId(mesh.faces.len() - 1);
            }
            mesh.add_face_edges(&p1); mesh.add_face_edges(&p2);
            let k = edge_key(va, vb);
            if seen_edges.insert(k) { out.edges_out.push(k); }
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quad_diagonal_and_adjacent_reporting() {
        let mut m = Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
            faces: vec![vec![VertId(0),VertId(1),VertId(2),VertId(3)]],
            edges: HashSet::new() };
        let out = connect_verts_exec(&mut m, &[VertId(0), VertId(2)],
            &HashSet::new(), true).unwrap();
        assert_eq!(m.faces.len(), 2);
        assert!(out.edges_out.contains(&edge_key(VertId(0), VertId(2))));
        // Hexagon, three alternating tagged verts -> triangulated fan pieces.
        let coords: Vec<[f32;3]> = (0..6).map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_3; [a.cos(), a.sin(), 0.] }).collect();
        let mut m2 = Mesh { coords, edges: HashSet::new(),
            faces: vec![(0..6).map(VertId).collect()] };
        connect_verts_exec(&mut m2, &[VertId(0), VertId(2), VertId(4)],
            &HashSet::new(), false).unwrap();
        assert!(m2.faces.iter().all(|f| f.len() >= 3));
        assert!(m2.faces.len() >= 3);
    }
}
