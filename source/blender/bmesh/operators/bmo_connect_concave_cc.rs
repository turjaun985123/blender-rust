//! Rust port of upstream `source/blender/bmesh/operators/bmo_connect_concave.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Make concave faces convex: triangulate, then merge triangulation
//! diagonals back (longest first, concave-concave diagonals last) while
//! the merged polygon stays convex. Omissions: upstream polyfill
//! beautification is replaced by ear clipping; duplicate-face cleanup
//! is a set check. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_connect_concave.cc";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
pub type EdgeKey = (VertId, VertId);
pub fn edge_key(a: VertId, b: VertId) -> EdgeKey { if a <= b { (a,b) } else { (b,a) } }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub faces: Vec<Vec<VertId>> }

fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
impl Mesh {
    pub fn face_normal(&self, f: &[VertId]) -> [f32;3] {
        let mut n = [0.0f32;3];
        for i in 0..f.len() {
            let c = cross(self.coords[f[i].0], self.coords[f[(i+1)%f.len()].0]);
            n = [n[0]+c[0], n[1]+c[1], n[2]+c[2]];
        }
        let l = dot(n,n).sqrt();
        if l > 0.0 { [n[0]/l, n[1]/l, n[2]/l] } else { n }
    }
    /// Signed convexity of corner i w.r.t. face normal (<=eps = concave).
    pub fn corner_cross_dot(&self, f: &[VertId], i: usize, normal: [f32;3]) -> f32 {
        let n = f.len();
        let c = cross(sub(self.coords[f[i].0], self.coords[f[(i+n-1)%n].0]),
                      sub(self.coords[f[(i+1)%n].0], self.coords[f[i].0]));
        dot(c, normal)
    }
    pub fn is_convex(&self, f: &[VertId], eps: f32) -> bool {
        if f.len() <= 3 { return true; }
        let normal = self.face_normal(f);
        (0..f.len()).all(|i| self.corner_cross_dot(f, i, normal) > eps)
    }
    /// Tag concave verts; true if the face is concave at all.
    pub fn concave_verts(&self, f: &[VertId]) -> HashSet<VertId> {
        if f.len() <= 3 { return HashSet::new(); }
        let normal = self.face_normal(f);
        (0..f.len()).filter(|&i| self.corner_cross_dot(f, i, normal) <= 0.0)
            .map(|i| f[i]).collect()
    }
    fn project2d(&self, f: &[VertId]) -> Vec<[f32;2]> {
        let n = self.face_normal(f);
        let axis = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() { [1.,0.,0.] }
            else if n[1].abs() <= n[2].abs() { [0.,1.,0.] } else { [0.,0.,1.] };
        let u = cross(n, axis); let ul = dot(u,u).sqrt().max(1e-12);
        let u = [u[0]/ul, u[1]/ul, u[2]/ul];
        let v = cross(n, u);
        f.iter().map(|p| [dot(self.coords[p.0], u), dot(self.coords[p.0], v)]).collect()
    }
    /// Ear-clipping triangulation in the face plane.
    pub fn triangulate(&self, f: &[VertId]) -> Vec<[VertId;3]> {
        let pts = self.project2d(f);
        let area2: f32 = (0..f.len()).map(|i| {
            let (a,b) = (pts[i], pts[(i+1)%f.len()]); a[0]*b[1]-b[0]*a[1] }).sum();
        let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
        let cross2 = |a:[f32;2],b:[f32;2],c:[f32;2]|
            (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]);
        let mut idx: Vec<usize> = (0..f.len()).collect();
        let mut tris = Vec::new();
        let mut guard = 0;
        while idx.len() > 3 && guard < f.len()*f.len() + 16 {
            guard += 1;
            let m = idx.len(); let mut clipped = false;
            for k in 0..m {
                let (ia, ib, ic) = (idx[(k+m-1)%m], idx[k], idx[(k+1)%m]);
                if cross2(pts[ia], pts[ib], pts[ic]) * sign <= 0.0 { continue; }
                let inside = idx.iter().any(|&j| j != ia && j != ib && j != ic
                    && cross2(pts[ia], pts[ib], pts[j]) * sign > 0.0
                    && cross2(pts[ib], pts[ic], pts[j]) * sign > 0.0
                    && cross2(pts[ic], pts[ia], pts[j]) * sign > 0.0);
                if inside { continue; }
                tris.push([f[ia], f[ib], f[ic]]);
                idx.remove(k); clipped = true; break;
            }
            if !clipped { break; }
        }
        if idx.len() == 3 { tris.push([f[idx[0]], f[idx[1]], f[idx[2]]]); }
        tris
    }
}
fn merge_polys(a: &[VertId], b: &[VertId], e: EdgeKey) -> Option<Vec<VertId>> {
    // Splice b into a along shared edge e (opposite directions).
    let pos = |f: &[VertId], v: VertId| f.iter().position(|x| *x == v);
    let (a0, a1) = (pos(a, e.0)?, pos(a, e.1)?);
    let (b0, b1) = (pos(b, e.0)?, pos(b, e.1)?);
    let chain = |f: &[VertId], from: usize, to: usize| -> Vec<VertId> {
        let mut out = Vec::new(); let mut i = from;
        loop { out.push(f[i]); if i == to { break; } i = (i+1)%f.len(); }
        out };
    // a: e.1 -> ... -> e.0 ; b: e.0 -> ... -> e.1 (interiors only)
    let mut out = chain(a, a1, a0);
    let inner = chain(b, b0, b1);
    out.extend_from_slice(&inner[1..inner.len()-1]);
    let _ = (a0, b1);
    if out.len() >= 3 { Some(out) } else { None }
}

#[derive(Clone, Default, Debug)]
pub struct ConcaveOutput { pub edges_out: Vec<EdgeKey>, pub faces_out: Vec<usize>,
    pub changed: bool }
pub fn connect_verts_concave_exec(mesh: &mut Mesh, faces_in: &[usize]) -> ConcaveOutput {
    let mut out = ConcaveOutput::default();
    for &fid in faces_in {
        let face = mesh.faces[fid].clone();
        if face.len() <= 3 { continue; }
        let concave = mesh.concave_verts(&face);
        if concave.is_empty() { continue; }
        let tris = mesh.triangulate(&face);
        if tris.is_empty() { continue; }
        // Diagonals = tri edges that are not polygon boundary edges.
        let boundary: HashSet<EdgeKey> = (0..face.len())
            .map(|i| edge_key(face[i], face[(i+1)%face.len()])).collect();
        let mut diagonals: Vec<EdgeKey> = Vec::new();
        for t in &tris { for i in 0..3 {
            let k = edge_key(t[i], t[(i+1)%3]);
            if !boundary.contains(&k) && !diagonals.contains(&k) { diagonals.push(k); }
        }}
        // Merge order: concave-concave diagonals last; otherwise longest
        // first (so shortest, most-likely-removed diagonals merge last).
        let len2 = |e: &EdgeKey| { let d = sub(mesh.coords[e.0.0], mesh.coords[e.1.0]);
            dot(d, d) };
        diagonals.sort_by(|a, b| {
            let ca = concave.contains(&a.0) && concave.contains(&a.1);
            let cb = concave.contains(&b.0) && concave.contains(&b.1);
            ca.cmp(&cb).then(len2(b).partial_cmp(&len2(a)).unwrap_or(std::cmp::Ordering::Equal))
        });
        let mut pieces: Vec<Vec<VertId>> = tris.iter().map(|t| t.to_vec()).collect();
        for e in &diagonals {
            out.edges_out.push(*e);
            let users: Vec<usize> = pieces.iter().enumerate()
                .filter(|(_, p)| p.contains(&e.0) && p.contains(&e.1))
                .map(|(i, _)| i).collect();
            if users.len() != 2 { continue; }
            if let Some(merged) = merge_polys(&pieces[users[0]], &pieces[users[1]], *e) {
                if mesh.is_convex(&merged, f32::EPSILON) {
                    let (hi, lo) = (users[0].max(users[1]), users[0].min(users[1]));
                    pieces.remove(hi); pieces[lo] = merged;
                }
            }
        }
        mesh.faces[fid] = pieces.remove(0);
        out.faces_out.push(fid);
        for p in pieces { mesh.faces.push(p); out.faces_out.push(mesh.faces.len()-1); }
        out.changed = true;
    }
    if !out.changed { out.edges_out.clear(); out.faces_out.clear(); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arrowhead_becomes_convex_pieces() {
        // Concave pentagon (arrow notch at vert 3).
        let coords = vec![[0.,0.,0.],[2.,0.,0.],[2.,2.,0.],[1.,1.,0.],[0.,2.,0.]];
        let mut m = Mesh { coords, faces: vec![(0..5).map(VertId).collect()] };
        assert!(!m.concave_verts(&m.faces[0].clone()).is_empty());
        let out = connect_verts_concave_exec(&mut m, &[0]);
        assert!(out.changed);
        assert!(m.faces.iter().all(|f| m.is_convex(f, -1e-6)));
        // Convex quad untouched.
        let mut q = Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
            faces: vec![(0..4).map(VertId).collect()] };
        assert!(!connect_verts_concave_exec(&mut q, &[0]).changed);
    }
}
