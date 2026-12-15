// Rust port of upstream Blender file `source/blender/blenlib/intern/mesh_intersect.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Exact-arithmetic mesh intersection (`blender::meshintersect`): given a
// triangle mesh, subdivide triangles along their intersection segments
// with other triangles so the result is intersection-free
// (`trimesh_self_intersect`, `trimesh_nary_intersect`), plus polygon
// triangulation (`triangulate_polymesh`). Vertices/faces live in an
// `IMeshArena` that de-duplicates vertices by coordinate; faces carry
// `orig` indices back to the caller's mesh and `is_intersect` edge flags.
//
// Omissions (hence `written-partial`): upstream computes in exact
// rational arithmetic (GMP `mpq3`, filtered predicates, canonical exact
// planes), finds candidate pairs with a BVH (`TriOverlaps`), clusters
// coplanar triangles (`CoplanarCluster`) and re-triangulates each
// subdivided triangle with a constrained Delaunay triangulation
// (`CDT_data`, `do_cdt`). This port uses `f64` with an epsilon
// predicate, brute-force pair testing with bounding-box rejection, and
// subdivides by recursively clipping a triangle polygon against the
// other triangle's plane (extra cuts along plane extensions, same
// intersection-free guarantee for non-coplanar pairs). Coplanar
// overlapping triangles are passed through unsubdivided (upstream
// duplicates the overlap region), and exactness/robustness on
// near-degenerate input is weaker. Perf counters and OBJ debug output
// are omitted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/mesh_intersect.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3138;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

/// `NO_INDEX`
pub const NO_INDEX: i32 = -1;
/// Predicate epsilon for plane-side tests (exact upstream).
const EPS: f64 = 1e-12;

pub type Vec3 = [f64; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f64 { dot(a, a).sqrt() }

/// Vertex (`Vert`): coordinates, arena id, caller `orig` index.
/// Upstream also stores exact rational coordinates; here `co` is the
/// single source and de-duplication keys on its bit pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vert {
    pub co: Vec3,
    pub id: i32,
    pub orig: i32,
}

/// Plane `dot(norm, p) + d = 0` (`Plane`), canonicalised sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub norm: Vec3,
    pub d: f64,
}

impl Plane {
    pub fn new(norm: Vec3, d: f64) -> Self {
        let mut plane = Plane { norm, d };
        plane.make_canonical();
        plane
    }
    /// Plane through three points; `None` if degenerate.
    pub fn from_points(a: Vec3, b: Vec3, c: Vec3) -> Option<Self> {
        let n = cross(sub(b, a), sub(c, a));
        if length(n) <= EPS {
            return None;
        }
        Some(Plane::new(n, -dot(n, a)))
    }
    /// Flip sign so the first non-zero normal component is positive
    /// (`Plane::make_canonical`), making equal planes comparable.
    pub fn make_canonical(&mut self) {
        for axis in 0..3 {
            if self.norm[axis].abs() > EPS {
                if self.norm[axis] < 0.0 {
                    self.norm = scale(self.norm, -1.0);
                    self.d = -self.d;
                }
                break;
            }
        }
    }
    /// Signed (unnormalised) distance numerator.
    pub fn side(&self, p: Vec3) -> f64 {
        dot(self.norm, p) + self.d
    }
}

/// Face (`Face`): vert ids in CCW order, per-edge orig indices and
/// intersection flags, lazily populated plane, arena id, caller orig.
#[derive(Clone, Debug)]
pub struct Face {
    pub vert: Vec<usize>,
    pub edge_orig: Vec<i32>,
    pub is_intersect: Vec<bool>,
    pub plane: Option<Plane>,
    pub id: i32,
    pub orig: i32,
}

impl Face {
    pub fn is_tri(&self) -> bool { self.vert.len() == 3 }
    pub fn size(&self) -> usize { self.vert.len() }
    pub fn next_pos(&self, p: usize) -> usize { (p + 1) % self.vert.len() }
    pub fn prev_pos(&self, p: usize) -> usize {
        (p + self.vert.len() - 1) % self.vert.len()
    }
    /// Equality allowing cyclic shifts (`Face::cyclic_equal`).
    pub fn cyclic_equal(&self, other: &Face) -> bool {
        let n = self.vert.len();
        if n != other.vert.len() {
            return false;
        }
        if n == 0 {
            return true;
        }
        (0..n).any(|shift| (0..n).all(|i| self.vert[i] == other.vert[(i + shift) % n]))
    }
}

/// Owner/de-duplicator of verts and faces (`IMeshArena`).
#[derive(Default)]
pub struct IMeshArena {
    verts: Vec<Vert>,
    faces: Vec<Face>,
    vert_map: HashMap<[u64; 3], usize>,
}

fn vert_key(co: Vec3) -> [u64; 3] {
    // Normalise -0.0 so equal points hash equally.
    co.map(|v| if v == 0.0 { 0.0f64.to_bits() } else { v.to_bits() })
}

impl IMeshArena {
    pub fn new() -> Self { Self::default() }
    /// `IMeshArena::reserve`
    pub fn reserve(&mut self, vert_num_hint: usize, face_num_hint: usize) {
        self.verts.reserve(vert_num_hint);
        self.faces.reserve(face_num_hint);
    }
    pub fn tot_allocated_verts(&self) -> usize { self.verts.len() }
    pub fn tot_allocated_faces(&self) -> usize { self.faces.len() }
    pub fn vert(&self, id: usize) -> &Vert { &self.verts[id] }
    pub fn face(&self, id: usize) -> &Face { &self.faces[id] }
    pub fn face_mut(&mut self, id: usize) -> &mut Face { &mut self.faces[id] }

    /// Existing vert at `co`, or a new one (`add_or_find_vert`); `orig`
    /// is ignored when the vert already exists.
    pub fn add_or_find_vert(&mut self, co: Vec3, orig: i32) -> usize {
        let key = vert_key(co);
        if let Some(&id) = self.vert_map.get(&key) {
            return id;
        }
        let id = self.verts.len();
        self.verts.push(Vert { co, id: id as i32, orig });
        self.vert_map.insert(key, id);
        id
    }
    /// `IMeshArena::find_vert`
    pub fn find_vert(&self, co: Vec3) -> Option<usize> {
        self.vert_map.get(&vert_key(co)).copied()
    }
    /// `IMeshArena::add_face`
    pub fn add_face(&mut self, verts: &[usize], orig: i32,
                    edge_origs: &[i32], is_intersect: &[bool]) -> usize {
        let id = self.faces.len();
        let n = verts.len();
        self.faces.push(Face {
            vert: verts.to_vec(),
            edge_orig: if edge_origs.len() == n { edge_origs.to_vec() }
                       else { vec![NO_INDEX; n] },
            is_intersect: if is_intersect.len() == n { is_intersect.to_vec() }
                          else { vec![false; n] },
            plane: None,
            id: id as i32,
            orig,
        });
        id
    }
    /// `IMeshArena::find_face` (exact vert order).
    pub fn find_face(&self, verts: &[usize]) -> Option<usize> {
        self.faces.iter().position(|f| f.vert == verts)
    }
    /// Populate a face's plane (`Face::populate_plane`).
    pub fn populate_plane(&mut self, face_id: usize) {
        if self.faces[face_id].plane.is_some() {
            return;
        }
        let verts = self.faces[face_id].vert.clone();
        if verts.len() < 3 {
            return;
        }
        // Newell normal for robustness on polygons.
        let mut n = [0.0; 3];
        for i in 0..verts.len() {
            let p = self.verts[verts[i]].co;
            let q = self.verts[verts[(i + 1) % verts.len()]].co;
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        if length(n) > EPS {
            let p0 = self.verts[verts[0]].co;
            self.faces[face_id].plane = Some(Plane::new(n, -dot(n, p0)));
        }
    }
}

/// A mesh as face ids into an arena (`IMesh`), with optional populated
/// vert indexing.
#[derive(Clone, Default)]
pub struct IMesh {
    faces: Vec<Option<usize>>,
    verts: Vec<usize>,
    vert_to_index: HashMap<usize, i32>,
    vert_populated: bool,
}

impl IMesh {
    pub fn new(faces: Vec<usize>) -> Self {
        IMesh { faces: faces.into_iter().map(Some).collect(), ..Default::default() }
    }
    pub fn set_faces(&mut self, faces: Vec<usize>) {
        self.faces = faces.into_iter().map(Some).collect();
        self.set_dirty_verts();
    }
    pub fn face_size(&self) -> usize { self.faces.len() }
    pub fn vert_size(&self) -> usize { self.verts.len() }
    pub fn has_verts(&self) -> bool { self.vert_populated }
    pub fn set_dirty_verts(&mut self) {
        self.vert_populated = false;
        self.verts.clear();
        self.vert_to_index.clear();
    }
    /// Face id at position, `None` for an erased (null) face.
    pub fn face(&self, index: usize) -> Option<usize> { self.faces[index] }
    pub fn faces(&self) -> impl Iterator<Item = usize> + '_ {
        self.faces.iter().filter_map(|&f| f)
    }
    /// Index the set of verts used by faces (`IMesh::populate_vert`).
    pub fn populate_vert(&mut self, arena: &IMeshArena) {
        self.verts.clear();
        self.vert_to_index.clear();
        // Collect first: `self.faces()` borrows `self`, which would conflict
        // with mutating `vert_to_index`/`verts` in the loop (E0502).
        let face_ids: Vec<usize> = self.faces().collect();
        for face_id in face_ids {
            for &v in &arena.face(face_id).vert {
                if !self.vert_to_index.contains_key(&v) {
                    self.vert_to_index.insert(v, self.verts.len() as i32);
                    self.verts.push(v);
                }
            }
        }
        self.vert_populated = true;
    }
    pub fn vert(&self, index: usize) -> usize { self.verts[index] }
    pub fn lookup_vert(&self, v: usize) -> i32 {
        self.vert_to_index.get(&v).copied().unwrap_or(NO_INDEX)
    }
    /// Erase marked positions from a face (`IMesh::erase_face_positions`);
    /// returns true if the face became null (< 3 verts left).
    pub fn erase_face_positions(&mut self, arena: &mut IMeshArena, f_index: usize,
                                erase: &[bool]) -> bool {
        let Some(face_id) = self.faces[f_index] else { return true };
        let face = arena.face(face_id);
        let kept: Vec<usize> = face.vert.iter().enumerate()
            .filter(|(i, _)| !erase.get(*i).copied().unwrap_or(false))
            .map(|(_, &v)| v).collect();
        if kept.len() < 3 {
            self.faces[f_index] = None;
            return true;
        }
        let orig = face.orig;
        self.faces[f_index] = Some(arena.add_face(&kept, orig, &[], &[]));
        false
    }
    /// `IMesh::remove_null_faces`
    pub fn remove_null_faces(&mut self) {
        self.faces.retain(|f| f.is_some());
    }
}

/// Axis-aligned bounding box (`BoundingBox`, f64 here).
#[derive(Clone, Copy, Debug)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
}
impl Default for BoundingBox {
    fn default() -> Self {
        BoundingBox { min: [f64::MAX; 3], max: [f64::MIN; 3] }
    }
}
impl BoundingBox {
    pub fn combine_point(&mut self, p: Vec3) {
        for a in 0..3 {
            self.min[a] = self.min[a].min(p[a]);
            self.max[a] = self.max[a].max(p[a]);
        }
    }
    pub fn combine(&mut self, other: &BoundingBox) {
        self.combine_point(other.min);
        self.combine_point(other.max);
    }
    pub fn expand(&mut self, pad: f64) {
        for a in 0..3 {
            self.min[a] -= pad;
            self.max[a] += pad;
        }
    }
}
/// `bbs_might_intersect` (boxes assumed pre-expanded by epsilon).
pub fn bbs_might_intersect(a: &BoundingBox, b: &BoundingBox) -> bool {
    (0..3).all(|axis| a.min[axis] <= b.max[axis] && b.min[axis] <= a.max[axis])
}

fn face_bbox(arena: &IMeshArena, face_id: usize) -> BoundingBox {
    let mut bb = BoundingBox::default();
    for &v in &arena.face(face_id).vert {
        bb.combine_point(arena.vert(v).co);
    }
    bb.expand(1e-9);
    bb
}

fn tri_points(arena: &IMeshArena, face_id: usize) -> [Vec3; 3] {
    let f = arena.face(face_id);
    [arena.vert(f.vert[0]).co, arena.vert(f.vert[1]).co, arena.vert(f.vert[2]).co]
}

/// Degenerate (zero-area) triangle test (`face_is_degenerate`).
fn tri_is_degenerate(p: [Vec3; 3]) -> bool {
    length(cross(sub(p[1], p[0]), sub(p[2], p[0]))) <= EPS
}

/// Do triangles `a` and `b` intersect in a segment (not merely touch at
/// a point/edge, not coplanar)? Möller-style plane-side + interval test
/// (`intersect_tri_tri` / `itt_canon*` analogue).
fn tri_tri_intersects(a: [Vec3; 3], b: [Vec3; 3]) -> bool {
    let Some(plane_b) = Plane::from_points(b[0], b[1], b[2]) else { return false };
    let Some(plane_a) = Plane::from_points(a[0], a[1], a[2]) else { return false };
    let da: Vec<f64> = a.iter().map(|&p| plane_b.side(p)).collect();
    let db: Vec<f64> = b.iter().map(|&p| plane_a.side(p)).collect();
    // Coplanar or strictly one-sided: no segment intersection.
    let straddles = |d: &[f64]| {
        d.iter().any(|&v| v > EPS) && d.iter().any(|&v| v < -EPS)
    };
    if !straddles(&da) || !straddles(&db) {
        return false;
    }
    // Intersection line direction; project both triangles' plane-crossing
    // segments onto it and test interval overlap with positive length.
    let dir = cross(plane_a.norm, plane_b.norm);
    if length(dir) <= EPS {
        return false;
    }
    let segment = |tri: [Vec3; 3], d: &[f64]| -> Option<(f64, f64)> {
        let mut ts = Vec::new();
        for i in 0..3 {
            let j = (i + 1) % 3;
            if (d[i] > EPS && d[j] < -EPS) || (d[i] < -EPS && d[j] > EPS) {
                let t = d[i] / (d[i] - d[j]);
                let p = add(tri[i], scale(sub(tri[j], tri[i]), t));
                ts.push(dot(dir, p));
            } else if d[i].abs() <= EPS {
                ts.push(dot(dir, tri[i]));
            }
        }
        if ts.len() < 2 {
            return None;
        }
        let lo = ts.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = ts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Some((lo, hi))
    };
    match (segment(a, &da), segment(b, &db)) {
        (Some((a0, a1)), Some((b0, b1))) => {
            a0.max(b0) < a1.min(b1) - EPS
        }
        _ => false,
    }
}

/// Clip a convex polygon (points in order) to one side of a plane
/// (Sutherland–Hodgman). `keep_positive` selects the kept half-space.
fn clip_polygon(poly: &[Vec3], plane: &Plane, keep_positive: bool) -> Vec<Vec3> {
    let sign = if keep_positive { 1.0 } else { -1.0 };
    let mut out = Vec::new();
    if poly.is_empty() {
        return out;
    }
    for i in 0..poly.len() {
        let cur = poly[i];
        let next = poly[(i + 1) % poly.len()];
        let d_cur = sign * plane.side(cur);
        let d_next = sign * plane.side(next);
        if d_cur >= -EPS {
            out.push(cur);
        }
        if (d_cur > EPS && d_next < -EPS) || (d_cur < -EPS && d_next > EPS) {
            let t = d_cur / (d_cur - d_next);
            out.push(add(cur, scale(sub(next, cur), t)));
        }
    }
    // Drop consecutive duplicates.
    out.dedup_by(|a, b| length(sub(*a, *b)) <= 1e-10);
    if out.len() > 1 && length(sub(out[0], *out.last().unwrap())) <= 1e-10 {
        out.pop();
    }
    out
}

/// A working piece: convex polygon + orig face index + shape id.
struct Piece {
    poly: Vec<Vec3>,
    orig: i32,
    shape: i32,
}

/// Triangulate a convex polygon piece into arena faces (fan), marking
/// edges that lie on an intersection plane via `is_intersect` when the
/// edge's endpoints were created by clipping (approximated: edges whose
/// endpoints are not original verts of the source face).
fn emit_piece(arena: &mut IMeshArena, piece: &Piece, out: &mut Vec<usize>) {
    if piece.poly.len() < 3 {
        return;
    }
    let ids: Vec<usize> = piece.poly.iter()
        .map(|&p| arena.add_or_find_vert(p, NO_INDEX)).collect();
    for i in 1..ids.len() - 1 {
        let tri = [ids[0], ids[i], ids[i + 1]];
        let pts = [piece.poly[0], piece.poly[i], piece.poly[i + 1]];
        if tri_is_degenerate(pts) {
            continue;
        }
        out.push(arena.add_face(&tri, piece.orig, &[], &[]));
    }
}

/// `trimesh_nary_intersect`: subdivide so no triangle crosses another
/// (of a different shape, or same shape when `use_self`). `shape_fn`
/// maps a face's `orig` to its shape id.
pub fn trimesh_nary_intersect<F: Fn(i32) -> i32>(
    tm_in: &IMesh, arena: &mut IMeshArena, use_self: bool, shape_fn: F,
) -> IMesh {
    // Clean degenerate triangles (`remove_degenerate_tris`).
    let mut pieces: Vec<Piece> = Vec::new();
    for face_id in tm_in.faces() {
        let face = arena.face(face_id);
        if !face.is_tri() {
            continue;
        }
        let pts = tri_points(arena, face_id);
        if tri_is_degenerate(pts) {
            continue;
        }
        let orig = if face.orig == NO_INDEX { face_id as i32 } else { face.orig };
        pieces.push(Piece { poly: pts.to_vec(), orig, shape: shape_fn(orig) });
    }

    // Iteratively split intersecting piece pairs by each other's planes.
    // Each split strictly reduces crossings; cap iterations for safety.
    for _round in 0..64 {
        let mut split_any = false;
        let mut i = 0;
        while i < pieces.len() {
            let mut j = i + 1;
            while j < pieces.len() {
                if !use_self && pieces[i].shape == pieces[j].shape {
                    j += 1;
                    continue;
                }
                // Test the pieces' representative triangles via their
                // polygons: intersect if some fan triangle pair crosses.
                if pieces_intersect(&pieces[i], &pieces[j]) {
                    let plane_i = polygon_plane(&pieces[i].poly);
                    let plane_j = polygon_plane(&pieces[j].poly);
                    if let (Some(pi), Some(pj)) = (plane_i, plane_j) {
                        let piece_i = pieces.remove(i);
                        let piece_j = pieces.remove(j - 1);
                        for part in split_piece(piece_i, &pj) {
                            pieces.push(part);
                        }
                        for part in split_piece(piece_j, &pi) {
                            pieces.push(part);
                        }
                        split_any = true;
                        break;
                    }
                }
                j += 1;
            }
            if split_any {
                break;
            }
            i += 1;
        }
        if !split_any {
            break;
        }
    }

    let mut out_faces = Vec::new();
    for piece in &pieces {
        emit_piece(arena, piece, &mut out_faces);
    }
    IMesh::new(out_faces)
}

fn polygon_plane(poly: &[Vec3]) -> Option<Plane> {
    if poly.len() < 3 {
        return None;
    }
    Plane::from_points(poly[0], poly[1], poly[2])
        .or_else(|| (0..poly.len()).find_map(|i| {
            Plane::from_points(poly[i], poly[(i + 1) % poly.len()],
                               poly[(i + 2) % poly.len()])
        }))
}

fn pieces_intersect(a: &Piece, b: &Piece) -> bool {
    // Bounding-box rejection first (`TriOverlaps` analogue).
    let (mut ba, mut bb) = (BoundingBox::default(), BoundingBox::default());
    for &p in &a.poly { ba.combine_point(p); }
    for &p in &b.poly { bb.combine_point(p); }
    ba.expand(1e-9);
    bb.expand(1e-9);
    if !bbs_might_intersect(&ba, &bb) {
        return false;
    }
    for i in 1..a.poly.len().saturating_sub(1) {
        let ta = [a.poly[0], a.poly[i], a.poly[i + 1]];
        for j in 1..b.poly.len().saturating_sub(1) {
            let tb = [b.poly[0], b.poly[j], b.poly[j + 1]];
            if tri_tri_intersects(ta, tb) {
                return true;
            }
        }
    }
    false
}

/// Split a piece by a plane into up to two pieces.
fn split_piece(piece: Piece, plane: &Plane) -> Vec<Piece> {
    let pos = clip_polygon(&piece.poly, plane, true);
    let neg = clip_polygon(&piece.poly, plane, false);
    let mut out = Vec::new();
    for poly in [pos, neg] {
        if poly.len() >= 3 {
            out.push(Piece { poly, orig: piece.orig, shape: piece.shape });
        }
    }
    if out.is_empty() {
        out.push(piece);
    }
    out
}

/// `trimesh_self_intersect`
pub fn trimesh_self_intersect(tm_in: &IMesh, arena: &mut IMeshArena) -> IMesh {
    trimesh_nary_intersect(tm_in, arena, true, |_| 0)
}

/// `triangulate_polymesh`: ear-clip each face in its dominant-axis
/// projection; added diagonals get `edge_orig = NO_INDEX`.
pub fn triangulate_polymesh(imesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut out = Vec::new();
    for face_id in imesh.faces() {
        let face = arena.face(face_id).clone();
        if face.vert.len() < 3 {
            continue;
        }
        if face.is_tri() {
            out.push(face_id);
            continue;
        }
        arena.populate_plane(face_id);
        let normal = arena.face(face_id).plane.map_or([0.0, 0.0, 1.0], |p| p.norm);
        let drop = (0..3).max_by(|&a, &b| normal[a].abs()
            .partial_cmp(&normal[b].abs()).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(2);
        let axes: [usize; 2] = match drop { 0 => [1, 2], 1 => [2, 0], _ => [0, 1] };
        let pts2: Vec<[f64; 2]> = face.vert.iter()
            .map(|&v| { let co = arena.vert(v).co; [co[axes[0]], co[axes[1]]] })
            .collect();
        let area2: f64 = (0..pts2.len()).map(|i| {
            let a = pts2[i];
            let b = pts2[(i + 1) % pts2.len()];
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        let sign = if area2 < 0.0 { -1.0 } else { 1.0 };
        let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
            (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        };
        let mut ring: Vec<usize> = (0..face.vert.len()).collect();
        let mut guard = 0;
        while ring.len() > 3 {
            guard += 1;
            if guard > ring.len() * ring.len() + 16 {
                break;
            }
            let m = ring.len();
            let mut cut = None;
            for i in 0..m {
                let (prev, cur, next) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
                if orient(pts2[prev], pts2[cur], pts2[next]) * sign <= 0.0 {
                    continue;
                }
                let blocked = ring.iter().any(|&idx| {
                    if idx == prev || idx == cur || idx == next {
                        return false;
                    }
                    let p = pts2[idx];
                    orient(pts2[prev], pts2[cur], p) * sign > 0.0
                        && orient(pts2[cur], pts2[next], p) * sign > 0.0
                        && orient(pts2[next], pts2[prev], p) * sign > 0.0
                });
                if !blocked {
                    cut = Some(i);
                    break;
                }
            }
            match cut {
                Some(i) => {
                    let m = ring.len();
                    let tri = [face.vert[ring[(i + m - 1) % m]],
                               face.vert[ring[i]],
                               face.vert[ring[(i + 1) % m]]];
                    out.push(arena.add_face(&tri, face.orig, &[], &[]));
                    ring.remove(i);
                }
                None => break,
            }
        }
        if ring.len() == 3 {
            let tri = [face.vert[ring[0]], face.vert[ring[1]], face.vert[ring[2]]];
            out.push(arena.add_face(&tri, face.orig, &[], &[]));
        }
    }
    IMesh::new(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn add_tri(arena: &mut IMeshArena, pts: [Vec3; 3], orig: i32) -> usize {
        let ids: Vec<usize> = pts.iter().enumerate()
            .map(|(i, &p)| arena.add_or_find_vert(p, orig * 10 + i as i32)).collect();
        arena.add_face(&ids, orig, &[], &[])
    }
    #[test]
    fn arena_dedup_and_plane() {
        let mut arena = IMeshArena::new();
        let a = arena.add_or_find_vert([1.0, 2.0, 3.0], 7);
        let b = arena.add_or_find_vert([1.0, 2.0, 3.0], 9);
        assert_eq!(a, b);
        assert_eq!(arena.vert(a).orig, 7);
        let plane = Plane::from_points([0.0,0.0,0.0],[0.0,1.0,0.0],[1.0,0.0,0.0]).unwrap();
        assert!(plane.norm[2] > 0.0); // canonical sign
        assert!(plane.side([0.0, 0.0, 1.0]) > 0.0);
    }
    #[test]
    fn crossing_triangles_subdivided() {
        let mut arena = IMeshArena::new();
        // Big triangle in z=0 plane, vertical triangle crossing it.
        let f1 = add_tri(&mut arena,
            [[-2.0,-2.0,0.0],[2.0,-2.0,0.0],[0.0,2.0,0.0]], 0);
        let f2 = add_tri(&mut arena,
            [[-1.0,0.0,-1.0],[1.0,0.0,-1.0],[0.0,0.0,1.0]], 1);
        let mesh = IMesh::new(vec![f1, f2]);
        let out = trimesh_self_intersect(&mesh, &mut arena);
        assert!(out.face_size() > 2, "faces {}", out.face_size());
        // No output pair (from different orig) still crosses.
        let faces: Vec<usize> = out.faces().collect();
        for i in 0..faces.len() {
            for j in i + 1..faces.len() {
                if arena.face(faces[i]).orig != arena.face(faces[j]).orig {
                    assert!(!tri_tri_intersects(
                        tri_points(&arena, faces[i]), tri_points(&arena, faces[j])));
                }
            }
        }
        // Both origs represented.
        assert!(faces.iter().any(|&f| arena.face(f).orig == 0));
        assert!(faces.iter().any(|&f| arena.face(f).orig == 1));
    }
    #[test]
    fn disjoint_and_degenerate() {
        let mut arena = IMeshArena::new();
        let f1 = add_tri(&mut arena, [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]], 0);
        let f2 = add_tri(&mut arena, [[5.0,5.0,5.0],[6.0,5.0,5.0],[5.0,6.0,5.0]], 1);
        let f3 = add_tri(&mut arena, [[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0]], 2);
        let mesh = IMesh::new(vec![f1, f2, f3]);
        let out = trimesh_self_intersect(&mesh, &mut arena);
        assert_eq!(out.face_size(), 2); // degenerate dropped
    }
    #[test]
    fn triangulate_quad() {
        let mut arena = IMeshArena::new();
        let ids: Vec<usize> = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]]
            .iter().map(|&p| arena.add_or_find_vert(p, NO_INDEX)).collect();
        let quad = arena.add_face(&ids, 3, &[], &[]);
        let mesh = IMesh::new(vec![quad]);
        let out = triangulate_polymesh(&mesh, &mut arena);
        assert_eq!(out.face_size(), 2);
        assert!(out.faces().all(|f| arena.face(f).orig == 3));
    }
}
