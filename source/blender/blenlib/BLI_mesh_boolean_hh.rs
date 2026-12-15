// Mesh boolean interface (upstream `BLI_mesh_boolean.hh`, WITH_GMP).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_mesh_boolean.hh";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: face-classification boolean (centroid inside test); intersecting faces are not split (exact CDT/GMP path in intern/mesh_boolean.cc omitted)";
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BoolOpType { None = -1, Intersect = 0, Union = 1, Difference = 2 }
#[derive(Clone, Copy, PartialEq)]
enum RayHit { Miss, Hit, Degenerate }
fn ray_tri(origin: [f64;3], dir: [f64;3], a: [f64;3], b: [f64;3], c: [f64;3]) -> RayHit {
    // Moeller-Trumbore, counts crossings with t > eps. A crossing on a
    // triangle edge/vertex (or a ray coplanar with the triangle) is
    // Degenerate: fan triangulation would count a shared diagonal twice
    // and an edge-grazing ray arbitrarily, so the caller retries with a
    // different ray direction instead of trusting that parity.
    let sub = |x: [f64;3], y: [f64;3]| [x[0]-y[0], x[1]-y[1], x[2]-y[2]];
    let cross = |x: [f64;3], y: [f64;3]| [x[1]*y[2]-x[2]*y[1], x[2]*y[0]-x[0]*y[2], x[0]*y[1]-x[1]*y[0]];
    let dot = |x: [f64;3], y: [f64;3]| x[0]*y[0] + x[1]*y[1] + x[2]*y[2];
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 {
        // Ray parallel to the triangle: degenerate only if coplanar.
        let n = cross(e1, e2);
        let scale = dot(n, n).sqrt();
        if scale > 0.0 && dot(n, sub(origin, a)).abs() <= 1e-12 * scale {
            return RayHit::Degenerate;
        }
        return RayHit::Miss;
    }
    let inv = 1.0 / det;
    let tv = sub(origin, a);
    let u = dot(tv, p) * inv;
    let q = cross(tv, e1);
    let v = dot(dir, q) * inv;
    let t = dot(e2, q) * inv;
    if t <= 1e-9 { return RayHit::Miss; }
    const EPS: f64 = 1e-9;
    if u < -EPS || v < -EPS || u + v > 1.0 + EPS { return RayHit::Miss; }
    if u <= EPS || v <= EPS || u + v >= 1.0 - EPS { return RayHit::Degenerate; }
    RayHit::Hit
}
fn point_inside_mesh(p: [f64;3], faces: &[usize], arena: &IMeshArena) -> bool {
    // Parity of ray crossings over fan-triangulated faces, retrying with
    // perturbed directions when a ray hits an edge/vertex/diagonal
    // exactly (common for face centroids of symmetric shapes).
    const DIRS: [[f64;3]; 5] = [
        [1.0, 0.0, 0.0],
        [1.0, 0.123_456_789, 0.045_678_912],
        [0.045_678_912, 1.0, 0.123_456_789],
        [0.123_456_789, 0.045_678_912, 1.0],
        [1.0, -0.271_828_182, 0.161_803_398],
    ];
    let mut fallback = false;
    for dir in DIRS {
        let mut crossings = 0;
        let mut degenerate = false;
        for &fi in faces {
            let f = &arena.faces[fi];
            for i in 1..f.vert.len().saturating_sub(1) {
                match ray_tri(p, dir, arena.verts[f.vert[0]].co,
                              arena.verts[f.vert[i]].co, arena.verts[f.vert[i+1]].co) {
                    RayHit::Hit => crossings += 1,
                    RayHit::Degenerate => degenerate = true,
                    RayHit::Miss => {}
                }
            }
        }
        fallback = crossings % 2 == 1;
        if !degenerate { return fallback; }
    }
    fallback
}
fn centroid(fi: usize, arena: &IMeshArena) -> [f64;3] {
    let f = &arena.faces[fi];
    let mut c = [0.0;3];
    for &v in &f.vert { for k in 0..3 { c[k] += arena.verts[v].co[k]; } }
    let n = f.vert.len().max(1) as f64;
    [c[0]/n, c[1]/n, c[2]/n]
}
/// Boolean over shapes identified by `shape_fn(face_index) -> shape id`
/// (0 = first operand for Difference). Faces are kept/dropped whole by
/// centroid classification; Difference flips kept faces of other shapes.
pub fn boolean_mesh(imesh: &IMesh, op: BoolOpType, nshapes: i32,
                    shape_fn: impl Fn(usize) -> i32, _use_self: bool,
                    _hole_tolerant: bool, arena: &mut IMeshArena) -> IMesh
{
    if op == BoolOpType::None || nshapes < 2 { return imesh.clone(); }
    let shapes: Vec<Vec<usize>> = (0..nshapes).map(|s| {
        imesh.face.iter().copied().filter(|&fi| shape_fn(fi) == s).collect()
    }).collect();
    let mut out = Vec::new();
    for (s, faces) in shapes.iter().enumerate() {
        for &fi in faces {
            let c = centroid(fi, arena);
            let inside_others: Vec<bool> = shapes.iter().enumerate()
                .map(|(o, of)| o != s && point_inside_mesh(c, of, arena)).collect();
            let inside_any = inside_others.iter().any(|&b| b);
            let keep = match op {
                BoolOpType::Union => !inside_any,
                BoolOpType::Intersect => inside_others.iter().enumerate()
                    .all(|(o, &b)| o == s || b),
                BoolOpType::Difference => if s == 0 { !inside_any } else { inside_others[0] },
                BoolOpType::None => true,
            };
            if keep {
                if op == BoolOpType::Difference && s != 0 {
                    let mut flipped = arena.faces[fi].vert.clone();
                    flipped.reverse();
                    out.push(arena.add_face(flipped, arena.faces[fi].orig));
                } else {
                    out.push(fi);
                }
            }
        }
    }
    IMesh::new(out)
}
pub fn boolean_trimesh(tm: &IMesh, op: BoolOpType, nshapes: i32,
                       shape_fn: impl Fn(usize) -> i32, use_self: bool,
                       hole_tolerant: bool, arena: &mut IMeshArena) -> IMesh
{
    boolean_mesh(tm, op, nshapes, shape_fn, use_self, hole_tolerant, arena)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cube(arena: &mut IMeshArena, lo: f64, hi: f64, orig: i32) -> Vec<usize> {
        let c = [[lo,lo,lo],[hi,lo,lo],[hi,hi,lo],[lo,hi,lo],
                 [lo,lo,hi],[hi,lo,hi],[hi,hi,hi],[lo,hi,hi]];
        let v: Vec<usize> = c.iter().map(|&p| arena.add_or_find_vert(p, orig)).collect();
        // Outward quads (approx winding; parity test is winding-agnostic).
        [[0,3,2,1],[4,5,6,7],[0,1,5,4],[2,3,7,6],[0,4,7,3],[1,2,6,5]]
            .iter().map(|q| arena.add_face(q.iter().map(|&i| v[i]).collect(), orig)).collect()
    }
    #[test] fn disjoint_union_and_contained_difference() {
        let mut arena = IMeshArena::new();
        let a = cube(&mut arena, 0.0, 1.0, 0);
        let b = cube(&mut arena, 2.0, 3.0, 1);
        let shape_of = |fi: usize| if a.contains(&fi) { 0 } else { 1 };
        let all = IMesh::new([a.clone(), b.clone()].concat());
        let u = boolean_mesh(&all, BoolOpType::Union, 2, shape_of, false, false, &mut arena);
        assert_eq!(u.face_size(), 12);
        let i = boolean_mesh(&all, BoolOpType::Intersect, 2, shape_of, false, false, &mut arena);
        assert_eq!(i.face_size(), 0);
        // Small cube fully inside big cube: difference keeps big shell + flipped inner.
        let mut arena2 = IMeshArena::new();
        let big = cube(&mut arena2, 0.0, 4.0, 0);
        let small = cube(&mut arena2, 1.0, 2.0, 1);
        let shape2 = |fi: usize| if big.contains(&fi) { 0 } else { 1 };
        // Clone `big` into the combined mesh: `shape2` still borrows it.
        let all2 = IMesh::new([big.clone(), small].concat());
        let d = boolean_mesh(&all2, BoolOpType::Difference, 2, shape2, false, false, &mut arena2);
        assert_eq!(d.face_size(), 12);
    }
}
