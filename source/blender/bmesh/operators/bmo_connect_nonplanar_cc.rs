//! Rust port of upstream `source/blender/bmesh/operators/bmo_connect_nonplanar.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Iteratively split non-planar faces along the diagonal minimising
//! total subset non-planarity, while the angle between subset normals
//! exceeds the limit. Omission: upstream split-legality check is
//! reduced to non-adjacency + non-degenerate subsets.
//! No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_connect_nonplanar.cc";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written-partial";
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
    /// Newell normal of a corner subset (not normalised); magnitude is
    /// twice the projected area, 0 for degenerate subsets.
    pub fn subset_normal(&self, subset: &[VertId]) -> [f32;3] {
        let mut n = [0.0f32;3];
        for i in 0..subset.len() {
            let c = cross(self.coords[subset[i].0],
                          self.coords[subset[(i+1)%subset.len()].0]);
            n = [n[0]+c[0], n[1]+c[1], n[2]+c[2]];
        }
        n
    }
    fn normalized(&self, subset: &[VertId]) -> Option<[f32;3]> {
        let n = self.subset_normal(subset);
        let l = dot(n,n).sqrt();
        if l == 0.0 { None } else { Some([n[0]/l, n[1]/l, n[2]/l]) }
    }
    /// Non-planarity of a subset: summed |delta z| along its boundary in
    /// the frame whose z is the subset normal (upstream measure).
    pub fn subset_planar_error(&self, subset: &[VertId], normal: [f32;3]) -> f32 {
        // Dominant-axis frame: z row is the normal itself, which is what
        // the upstream axis matrix reduces to for the z component.
        let mut prev = dot(normal, self.coords[*subset.last().unwrap()]);
        let mut err = 0.0;
        for &v in subset {
            let z = dot(normal, self.coords[v.0]);
            err += (z - prev).abs(); prev = z;
        }
        err
    }
    /// Best diagonal (corner indices) + cosine between subset normals.
    pub fn find_split(&self, face: &[VertId]) -> Option<((usize, usize), f32)> {
        let n = face.len();
        let mut best: Option<((usize, usize), f32)> = None;
        let mut err_best = f32::MAX;
        for a in 0..n {
            for b in a+2..n {
                if a == 0 && b == n-1 { continue; } // adjacent wrap
                let sub_a: Vec<VertId> = face[a..=b].to_vec();
                let mut sub_b: Vec<VertId> = face[b..].to_vec();
                sub_b.extend_from_slice(&face[..=a]);
                let (Some(na), Some(nb)) =
                    (self.normalized(&sub_a), self.normalized(&sub_b)) else { continue };
                let err = self.subset_planar_error(&sub_a, na)
                    + self.subset_planar_error(&sub_b, nb);
                if err < err_best {
                    err_best = err;
                    best = Some(((a, b), dot(na, nb)));
                }
            }
        }
        best
    }
}
#[derive(Clone, Default, Debug)]
pub struct NonplanarOutput { pub edges_out: Vec<EdgeKey>,
    pub faces_out: Vec<usize>, pub changed: bool }
pub fn connect_verts_nonplanar_exec(mesh: &mut Mesh, faces_in: &[usize],
    angle_limit: f32) -> NonplanarOutput {
    let angle_limit_cos = angle_limit.cos();
    let mut out = NonplanarOutput::default();
    let mut stack: Vec<usize> = faces_in.iter().copied()
        .filter(|&f| mesh.faces[f].len() > 3).collect();
    while let Some(fid) = stack.pop() {
        let face = mesh.faces[fid].clone();
        if face.len() <= 3 { continue; }
        let Some(((a, b), angle_cos)) = mesh.find_split(&face) else { continue };
        if angle_cos >= angle_limit_cos { continue; }
        let p1: Vec<VertId> = face[a..=b].to_vec();
        let mut p2: Vec<VertId> = face[b..].to_vec();
        p2.extend_from_slice(&face[..=a]);
        if p1.len() < 3 || p2.len() < 3 { continue; }
        mesh.faces[fid] = p1;
        mesh.faces.push(p2);
        let new_id = mesh.faces.len() - 1;
        out.edges_out.push(edge_key(face[a], face[b]));
        out.faces_out.push(fid); out.faces_out.push(new_id);
        out.changed = true;
        for id in [fid, new_id] {
            if mesh.faces[id].len() > 3 { stack.push(id); }
        }
    }
    if !out.changed { out.edges_out.clear(); out.faces_out.clear(); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bent_quad_splits_flat_quad_does_not() {
        // Quad folded along 0-2 diagonal.
        let mut m = Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,1.],[0.,1.,0.]],
            faces: vec![(0..4).map(VertId).collect()] };
        let out = connect_verts_nonplanar_exec(&mut m, &[0], 0.1);
        assert!(out.changed && m.faces.len() == 2);
        let mut flat = Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
            faces: vec![(0..4).map(VertId).collect()] };
        assert!(!connect_verts_nonplanar_exec(&mut flat, &[0], 0.1).changed);
        let _ = sub([0.;3],[0.;3]);
    }
}
