//! Exact-mesh intersection types (upstream `BLI_mesh_intersect.hh`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_mesh_intersect.hh";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str = "written-partial: f64 coords instead of GMP mpq exact; intersect algorithms (intern/mesh_intersect.cc) reduced to bbox candidates + fan triangulation";
pub const NO_INDEX: i32 = -1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vert { pub co: [f64;3], pub id: i32, pub orig: i32 }
impl Vert {
    pub fn new(co: [f64;3], id: i32, orig: i32) -> Self { Self { co, id, orig } }
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for v in self.co { h ^= v.to_bits(); h = h.wrapping_mul(0x100_0000_01b3); }
        h
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane { pub norm: [f64;3], pub d: f64 }
impl Plane {
    pub fn new(norm: [f64;3], d: f64) -> Self { Self { norm, d } }
    pub fn from_points(a: [f64;3], b: [f64;3], c: [f64;3]) -> Self {
        let u = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
        let v = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
        let n = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
        Self { norm: n, d: -(n[0]*a[0] + n[1]*a[1] + n[2]*a[2]) }
    }
    /// Canonical sign: first nonzero normal component positive.
    pub fn make_canonical(&mut self) {
        for k in 0..3 {
            if self.norm[k].abs() > 1e-15 {
                if self.norm[k] < 0.0 { self.norm = [-self.norm[0], -self.norm[1], -self.norm[2]]; self.d = -self.d; }
                break;
            }
        }
    }
    pub fn signed_distance(&self, p: [f64;3]) -> f64 {
        self.norm[0]*p[0] + self.norm[1]*p[1] + self.norm[2]*p[2] + self.d
    }
    pub fn hash(&self) -> u64 {
        let mut h = self.d.to_bits();
        for v in self.norm { h ^= v.to_bits().rotate_left(17); }
        h
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub vert: Vec<usize>, // indices into arena verts
    pub edge_orig: Vec<i32>,
    pub is_intersect: Vec<bool>,
    pub plane: Option<Plane>,
    pub id: i32,
    pub orig: i32,
}
impl Face {
    pub fn new(vert: Vec<usize>, id: i32, orig: i32) -> Self {
        let n = vert.len();
        Self { vert, edge_orig: vec![NO_INDEX; n], is_intersect: vec![false; n], plane: None, id, orig }
    }
    pub fn is_tri(&self) -> bool { self.vert.len() == 3 }
    pub fn size(&self) -> usize { self.vert.len() }
    pub fn next_pos(&self, p: usize) -> usize { (p + 1) % self.vert.len() }
    pub fn prev_pos(&self, p: usize) -> usize { (p + self.vert.len() - 1) % self.vert.len() }
    pub fn cyclic_equal(&self, other: &Face) -> bool {
        if self.vert.len() != other.vert.len() || self.vert.is_empty() { return self.vert == other.vert; }
        let n = self.vert.len();
        (0..n).any(|shift| (0..n).all(|i| self.vert[i] == other.vert[(i + shift) % n]))
    }
}
#[derive(Default, Debug)]
pub struct IMeshArena { pub verts: Vec<Vert>, pub faces: Vec<Face> }
impl IMeshArena {
    pub fn new() -> Self { Self::default() }
    pub fn reserve(&mut self, vert_hint: usize, face_hint: usize) {
        self.verts.reserve(vert_hint); self.faces.reserve(face_hint);
    }
    pub fn tot_allocated_verts(&self) -> usize { self.verts.len() }
    pub fn tot_allocated_faces(&self) -> usize { self.faces.len() }
    pub fn add_or_find_vert(&mut self, co: [f64;3], orig: i32) -> usize {
        if let Some(i) = self.find_vert(co) { return i; }
        let id = self.verts.len() as i32;
        self.verts.push(Vert::new(co, id, orig));
        self.verts.len() - 1
    }
    pub fn find_vert(&self, co: [f64;3]) -> Option<usize> {
        self.verts.iter().position(|v| v.co == co)
    }
    pub fn add_face(&mut self, vert: Vec<usize>, orig: i32) -> usize {
        if let Some(i) = self.find_face(&vert) { return i; }
        let id = self.faces.len() as i32;
        self.faces.push(Face::new(vert, id, orig));
        self.faces.len() - 1
    }
    pub fn find_face(&self, vert: &[usize]) -> Option<usize> {
        self.faces.iter().position(|f| f.vert.len() == vert.len()
            && (0..vert.len()).any(|s| (0..vert.len()).all(|i| f.vert[i] == vert[(i+s)%vert.len()])))
    }
    pub fn populate_plane(&mut self, face: usize) {
        let f = &self.faces[face];
        if f.vert.len() >= 3 {
            let plane = Plane::from_points(
                self.verts[f.vert[0]].co, self.verts[f.vert[1]].co, self.verts[f.vert[2]].co);
            self.faces[face].plane = Some(plane);
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct IMesh { pub face: Vec<usize>, pub vert: Vec<usize> }
impl IMesh {
    pub fn new(face: Vec<usize>) -> Self { Self { face, vert: Vec::new() } }
    pub fn face_size(&self) -> usize { self.face.len() }
    pub fn vert_size(&self) -> usize { self.vert.len() }
    pub fn has_verts(&self) -> bool { !self.vert.is_empty() }
    pub fn populate_vert(&mut self, arena: &IMeshArena) {
        self.vert.clear();
        for &fi in &self.face {
            for &v in &arena.faces[fi].vert {
                if !self.vert.contains(&v) { self.vert.push(v); }
            }
        }
    }
    pub fn lookup_vert(&self, v: usize) -> i32 {
        self.vert.iter().position(|&x| x == v).map_or(NO_INDEX, |i| i as i32)
    }
    pub fn remove_null_faces(&mut self, arena: &IMeshArena) {
        self.face.retain(|&fi| arena.faces[fi].vert.len() >= 3);
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BoundingBox { pub min: [f32;3], pub max: [f32;3] }
impl Default for BoundingBox {
    fn default() -> Self { Self { min: [f32::INFINITY;3], max: [f32::NEG_INFINITY;3] } }
}
impl BoundingBox {
    pub fn new(min: [f32;3], max: [f32;3]) -> Self { Self { min, max } }
    pub fn combine_point(&mut self, p: [f32;3]) {
        for k in 0..3 { self.min[k] = self.min[k].min(p[k]); self.max[k] = self.max[k].max(p[k]); }
    }
    pub fn combine(&mut self, other: &BoundingBox) {
        self.combine_point(other.min); self.combine_point(other.max);
    }
    pub fn expand(&mut self, pad: f32) {
        for k in 0..3 { self.min[k] -= pad; self.max[k] += pad; }
    }
}
pub fn bbs_might_intersect(a: &BoundingBox, b: &BoundingBox) -> bool {
    (0..3).all(|k| a.min[k] <= b.max[k] && b.min[k] <= a.max[k])
}
/// Fan-triangulate polygonal faces into arena triangles.
pub fn triangulate_polymesh(imesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut out = Vec::new();
    for &fi in &imesh.face {
        let f = arena.faces[fi].clone();
        if f.vert.len() < 3 { continue; }
        for i in 1..f.vert.len() - 1 {
            out.push(arena.add_face(vec![f.vert[0], f.vert[i], f.vert[i+1]], f.orig));
        }
    }
    IMesh::new(out)
}
/// Pairs of triangles whose bounding boxes overlap (candidate self-intersections).
pub fn trimesh_self_intersect_candidates(tm: &IMesh, arena: &IMeshArena) -> Vec<(usize, usize)> {
    let bb = |fi: usize| {
        let mut b = BoundingBox::default();
        for &v in &arena.faces[fi].vert {
            let c = arena.verts[v].co;
            b.combine_point([c[0] as f32, c[1] as f32, c[2] as f32]);
        }
        b
    };
    let boxes: Vec<BoundingBox> = tm.face.iter().map(|&fi| bb(fi)).collect();
    let mut pairs = Vec::new();
    for i in 0..tm.face.len() {
        for j in (i+1)..tm.face.len() {
            let shared = arena.faces[tm.face[i]].vert.iter()
                .filter(|v| arena.faces[tm.face[j]].vert.contains(v)).count();
            if shared < 2 && bbs_might_intersect(&boxes[i], &boxes[j]) {
                pairs.push((tm.face[i], tm.face[j]));
            }
        }
    }
    pairs
}
pub fn write_obj_mesh(imesh: &IMesh, arena: &IMeshArena) -> String {
    let mut s = String::new();
    for v in &arena.verts { s += &format!("v {} {} {}\n", v.co[0], v.co[1], v.co[2]); }
    for &fi in &imesh.face {
        s += "f";
        for &v in &arena.faces[fi].vert { s += &format!(" {}", v + 1); }
        s += "\n";
    }
    s
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arena_and_triangulate() {
        let mut arena = IMeshArena::new();
        let vs: Vec<usize> = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]]
            .iter().map(|&c| arena.add_or_find_vert(c, -1)).collect();
        assert_eq!(arena.add_or_find_vert([0.0,0.0,0.0], -1), vs[0]);
        let f = arena.add_face(vs.clone(), 0);
        arena.populate_plane(f);
        assert!(arena.faces[f].plane.unwrap().norm[2] > 0.0);
        let mesh = IMesh::new(vec![f]);
        let tris = triangulate_polymesh(&mesh, &mut arena);
        assert_eq!(tris.face_size(), 2);
        assert!(write_obj_mesh(&tris, &arena).contains("f 1 2 3"));
        let mut p = Plane::new([-1.0, 0.0, 0.0], 2.0);
        p.make_canonical();
        assert_eq!(p.norm[0], 1.0); assert_eq!(p.d, -2.0);
    }
}
