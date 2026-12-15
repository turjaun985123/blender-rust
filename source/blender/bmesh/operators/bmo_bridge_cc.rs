//! Rust port of upstream `source/blender/bmesh/operators/bmo_bridge.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Bridge edge loops: align winding, best rotation for closed loops,
//! twist, expand the shorter loop by repeating verts (fan triangles),
//! create quad/tri strip, or merge-splice equal loops by interpolation.
//! Omissions: edgeloop discovery/ordering, loop-data attribute copying,
//! winding votes from connected faces, and the triangulate+beautify
//! post-pass for unequal loops. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_bridge.cc";
pub const ORIGINAL_LINES: u32 = 662;
pub const STATUS: &str = "written-partial";
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
pub type EdgeKey = (VertId, VertId);
pub fn edge_key(a: VertId, b: VertId) -> EdgeKey { if a <= b { (a,b) } else { (b,a) } }
#[derive(Clone, Debug)]
pub struct EdgeLoop { pub verts: Vec<VertId>, pub closed: bool }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub faces: Vec<Vec<VertId>> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn add(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn len(a:[f32;3])->f32{dot(a,a).sqrt()}
impl Mesh {
    pub fn loop_center(&self, l: &EdgeLoop) -> [f32;3] {
        let mut c = [0.0f32;3];
        for v in &l.verts { c = add(c, self.coords[v.0]); }
        let n = l.verts.len().max(1) as f32;
        [c[0]/n, c[1]/n, c[2]/n]
    }
    pub fn loop_normal(&self, l: &EdgeLoop) -> [f32;3] {
        let mut n = [0.0f32;3];
        let m = l.verts.len();
        let segs = if l.closed { m } else { m.saturating_sub(1) };
        for i in 0..segs {
            let c = cross(self.coords[l.verts[i].0], self.coords[l.verts[(i+1)%m].0]);
            n = add(n, c);
        }
        let ll = len(n);
        if ll > 0.0 { [n[0]/ll, n[1]/ll, n[2]/ll] } else { n }
    }
    fn offset_length(&self, a: &[VertId], b: &[VertId], off: usize, max: f32) -> f32 {
        let mut total = 0.0;
        for (i, &va) in a.iter().enumerate() {
            total += len(sub(self.coords[va.0], self.coords[b[(i+off)%b.len()].0]));
            if total >= max { break; }
        }
        total
    }
    /// Rotate `b` to the offset minimising summed pairing distance.
    pub fn best_rotation(&self, a: &[VertId], b: &mut Vec<VertId>) {
        if a.is_empty() || b.is_empty() { return; }
        let (mut best, mut best_len) = (0usize, f32::MAX);
        for off in 0..b.len() {
            let l = self.offset_length(a, b, off, best_len);
            if l < best_len { best_len = l; best = off; }
        }
        b.rotate_left(best);
    }
}
/// Expand a loop to `target` verts by repeating verts as evenly as
/// possible (repeated consecutive verts become fan triangles).
pub fn expand_loop(verts: &[VertId], target: usize) -> Vec<VertId> {
    if verts.len() >= target || verts.is_empty() { return verts.to_vec(); }
    let mut out = Vec::with_capacity(target);
    for i in 0..target {
        out.push(verts[(i * verts.len()) / target]);
    }
    out
}
#[derive(Clone, Copy, Debug)]
pub struct BridgeParams { pub use_pairs: bool, pub use_merge: bool,
    pub merge_factor: f32, pub use_cyclic: bool, pub twist_offset: i32 }
#[derive(Clone, Default, Debug)]
pub struct BridgeOutput { pub faces_out: Vec<usize>, pub edges_out: Vec<EdgeKey>,
    pub merged_pairs: Vec<(VertId, VertId)>, pub changed: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeError { TooFewLoops, OddPairs, MergeLengthMismatch }

fn bridge_pair(mesh: &mut Mesh, a_in: &EdgeLoop, b_in: &EdgeLoop,
    params: &BridgeParams, out: &mut BridgeOutput) {
    let eps = 1e-5f32;
    let (mut a, mut b) = (a_in.clone(), b_in.clone());
    if a.verts.len() < b.verts.len() { std::mem::swap(&mut a, &mut b); }
    let closed = a.closed && b.closed;
    let dir = sub(mesh.loop_center(&a), mesh.loop_center(&b));
    // Align winding: open loops by end-to-end direction projected off
    // `dir`; closed loops by normal vs `dir` (flip b on disagreement).
    if !closed {
        let da = sub(mesh.coords[a.verts[0].0], mesh.coords[*a.verts.last().unwrap()]);
        let db = sub(mesh.coords[b.verts[0].0], mesh.coords[*b.verts.last().unwrap()]);
        let pa = cross(cross(da, dir), dir);
        let pb = cross(cross(db, dir), dir);
        let (ta, tb) = if len(pa) > 0.0 && len(pb) > 0.0 { (pa, pb) } else { (da, db) };
        if dot(ta, tb) < 0.0 { b.verts.reverse(); }
    }
    let (na, nb) = (mesh.loop_normal(&a), mesh.loop_normal(&b));
    let (dot_a, dot_b) = (dot(na, dir), dot(nb, dir));
    if len(dir).powi(2) < eps || (dot_a.abs() < eps && dot_b.abs() < eps) {
        if dot(na, nb) < 0.0 { b.verts.reverse(); }
    } else if (dot_a < 0.0) != (dot_b < 0.0) {
        b.verts.reverse();
    }
    if !params.use_merge && dot(add(na, nb), dir) < 0.0 {
        a.verts.reverse(); b.verts.reverse();
    }
    if a.verts.len() > b.verts.len() {
        b.verts = expand_loop(&b.verts, a.verts.len());
    }
    if closed {
        mesh.best_rotation(&a.verts, &mut b.verts);
        if params.twist_offset != 0 && !b.verts.is_empty() {
            let n = b.verts.len() as i32;
            b.verts.rotate_left(params.twist_offset.rem_euclid(n) as usize);
        }
    }
    if params.use_merge {
        for (&va, &vb) in a.verts.iter().zip(&b.verts) {
            let (ca, cb) = (mesh.coords[va.0], mesh.coords[vb.0]);
            let f = params.merge_factor;
            mesh.coords[vb.0] = [ca[0]+(cb[0]-ca[0])*f, ca[1]+(cb[1]-ca[1])*f,
                                 ca[2]+(cb[2]-ca[2])*f];
            out.merged_pairs.push((va, vb));
        }
        return;
    }
    let segs = if closed { a.verts.len() } else { a.verts.len().saturating_sub(1) };
    for i in 0..segs {
        let (va, va_n) = (a.verts[i], a.verts[(i+1)%a.verts.len()]);
        let (vb, vb_n) = (b.verts[i], b.verts[(i+1)%b.verts.len()]);
        // Duplicate-vert guard between the two loops.
        if vb == va || vb == va_n || vb_n == va || vb_n == va_n { continue; }
        let face: Vec<VertId> = if vb != vb_n {
            vec![vb, vb_n, va_n, va]
        } else if vb != va_n && vb != va {
            vec![vb, va_n, va]
        } else { continue };
        let mut key = face.clone(); key.sort();
        if mesh.faces.iter().any(|f| { let mut k = f.clone(); k.sort(); k == key }) {
            continue;
        }
        for j in 0..face.len() {
            let k = edge_key(face[j], face[(j+1)%face.len()]);
            // Loop edges themselves are not reported as output.
            let is_loop_edge = (k == edge_key(va, va_n)) || (k == edge_key(vb, vb_n));
            if !is_loop_edge && !out.edges_out.contains(&k) { out.edges_out.push(k); }
        }
        mesh.faces.push(face);
        out.faces_out.push(mesh.faces.len() - 1);
    }
}

pub fn bridge_loops_exec(mesh: &mut Mesh, loops: &[EdgeLoop],
    params: &BridgeParams) -> Result<BridgeOutput, BridgeError> {
    if loops.len() < 2 { return Err(BridgeError::TooFewLoops); }
    if params.use_pairs && loops.len() % 2 != 0 { return Err(BridgeError::OddPairs); }
    if params.use_merge && loops.iter().any(|l| l.verts.len() != loops[0].verts.len()) {
        return Err(BridgeError::MergeLengthMismatch);
    }
    let mut out = BridgeOutput::default();
    let cyclic = params.use_cyclic && !params.use_merge && loops.len() > 2;
    let mut i = 0;
    while i < loops.len() {
        let next = if i + 1 < loops.len() { i + 1 }
            else if cyclic { 0 } else { break };
        bridge_pair(mesh, &loops[i], &loops[next], params, &mut out);
        out.changed = true;
        i += if params.use_pairs { 2 } else { 1 };
        if next == 0 { break; }
    }
    if params.use_merge { out.faces_out.clear(); out.edges_out.clear(); }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn square(base: usize) -> EdgeLoop {
        EdgeLoop { verts: (base..base+4).map(VertId).collect(), closed: true }
    }
    #[test] fn two_squares_bridge_to_tube() {
        let mut m = Mesh { coords: vec![
            [0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],
            [0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]], faces: vec![] };
        let p = BridgeParams { use_pairs: false, use_merge: false,
            merge_factor: 0.5, use_cyclic: false, twist_offset: 0 };
        let out = bridge_loops_exec(&mut m, &[square(0), square(4)], &p).unwrap();
        assert_eq!(out.faces_out.len(), 4);
        assert!(m.faces.iter().all(|f| f.len() == 4));
        // Merge with mismatched lengths cancels; too few loops cancels.
        let bad = BridgeParams { use_merge: true, ..p };
        let tri = EdgeLoop { verts: vec![VertId(0),VertId(1),VertId(2)], closed: true };
        assert_eq!(bridge_loops_exec(&mut m, &[square(0), tri], &bad).err(),
            Some(BridgeError::MergeLengthMismatch));
        assert_eq!(bridge_loops_exec(&mut m, &[square(0)], &p).err(),
            Some(BridgeError::TooFewLoops));
        assert_eq!(expand_loop(&[VertId(0), VertId(1)], 4).len(), 4);
    }
}
