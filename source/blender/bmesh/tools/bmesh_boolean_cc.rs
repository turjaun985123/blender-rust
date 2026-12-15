//! Rust port of upstream Blender file
//! `source/blender/bmesh/tools/bmesh_boolean.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Main functions for boolean on a mesh (used by the tool and modifier).
//! Upstream this file is an adapter: it converts the `BMesh` plus a
//! caller-supplied triangulation into the exact-arithmetic
//! `meshintersect` kernel (`BLI_mesh_boolean`, GMP rationals), then
//! applies the output mesh back, reusing original verts/faces where
//! possible, keeping hidden and wire geometry, and tagging intersection
//! edges. That adapter logic is ported faithfully here over a
//! self-contained index-based mesh model.
//!
//! The kernel itself is *not* in this upstream file; where upstream
//! calls `boolean_mesh`, this port substitutes a floating-point kernel
//! of its own: triangles are split by the planes of triangles they
//! intersect, and each fragment is classified inside/outside the other
//! operand by generalized winding number. Hence `written-partial`:
//! - no exact rational arithmetic (upstream requires GMP; without it
//!   upstream returns `false` and does nothing);
//! - coplanar overlapping faces are not resolved exactly (winding
//!   number ~0.5 there; a keep/drop heuristic is used);
//! - only two operands (upstream's adapter also only exposes two,
//!   though its kernel is n-ary);
//! - loop custom-data interpolation (UVs) on new faces is omitted;
//!   material and selection are copied from the original face;
//! - candidate triangle pairs are found by an O(n^2) scan with bounding
//!   box rejection instead of a BVH.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_boolean.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 498;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

/// Boolean operation; values match `meshintersect::BoolOpType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BoolOpType {
    None = -1,
    Intersect = 0,
    #[default]
    Union = 1,
    Difference = 2,
}

impl BoolOpType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            -1 => Self::None,
            0 => Self::Intersect,
            1 => Self::Union,
            2 => Self::Difference,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub co: [f32; 3],
    pub hidden: bool,
    pub select: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
    pub select: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub hidden: bool,
    pub select: bool,
    pub mat: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> usize {
        self.verts.push(Vert { co, ..Default::default() });
        self.verts.len() - 1
    }

    pub fn add_face(&mut self, verts: &[usize], mat: i32) -> usize {
        for i in 0..verts.len() {
            self.ensure_edge(verts[i], verts[(i + 1) % verts.len()]);
        }
        self.faces.push(Face { verts: verts.to_vec(), mat, ..Default::default() });
        self.faces.len() - 1
    }

    pub fn ensure_edge(&mut self, a: usize, b: usize) -> usize {
        if let Some(i) = self
            .edges
            .iter()
            .position(|e| (e.v[0] == a && e.v[1] == b) || (e.v[0] == b && e.v[1] == a))
        {
            return i;
        }
        self.edges.push(Edge { v: [a, b], ..Default::default() });
        self.edges.len() - 1
    }

    /// Loop table: loops are `(face, corner)` flattened in face order.
    pub fn loop_count(&self) -> usize {
        self.faces.iter().map(|f| f.verts.len()).sum()
    }

    /// `(face, vert, next_vert)` for a loop index.
    pub fn loop_info(&self, loop_idx: usize) -> Option<(usize, usize, usize)> {
        let mut rest = loop_idx;
        for (fi, f) in self.faces.iter().enumerate() {
            if rest < f.verts.len() {
                return Some((fi, f.verts[rest], f.verts[(rest + 1) % f.verts.len()]));
            }
            rest -= f.verts.len();
        }
        None
    }

    /// Fan triangulation as loop-index triples (what a caller would
    /// pass as `looptris`).
    pub fn looptris(&self) -> Vec<[usize; 3]> {
        let mut tris = Vec::new();
        let mut base = 0;
        for f in &self.faces {
            for i in 1..f.verts.len().saturating_sub(1) {
                tris.push([base, base + i, base + i + 1]);
            }
            base += f.verts.len();
        }
        tris
    }

    pub fn signed_volume(&self) -> f64 {
        let mut vol = 0.0f64;
        for face in &self.faces {
            for i in 1..face.verts.len().saturating_sub(1) {
                let a = self.verts[face.verts[0]].co;
                let b = self.verts[face.verts[i]].co;
                let c = self.verts[face.verts[i + 1]].co;
                vol += (a[0] as f64 * (b[1] as f64 * c[2] as f64 - b[2] as f64 * c[1] as f64)
                    - a[1] as f64 * (b[0] as f64 * c[2] as f64 - b[2] as f64 * c[0] as f64)
                    + a[2] as f64 * (b[0] as f64 * c[1] as f64 - b[1] as f64 * c[0] as f64))
                    / 6.0;
            }
        }
        vol
    }
}

/* ------------------------------------------------------------------ */
/* Intermediate mesh (meshintersect::IMesh analogue)                   */

#[derive(Clone, Copy, Debug)]
pub struct IVert {
    pub co: [f64; 3],
    /// Index of the original mesh vert, if this is one.
    pub orig: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct IFace {
    pub verts: Vec<usize>,
    /// Index of the original mesh face this came from.
    pub orig: Option<usize>,
    /// Per-edge original edge index (`None` for triangulation diagonals
    /// and intersection edges).
    pub edge_orig: Vec<Option<usize>>,
    /// Per-edge: created by an intersection.
    pub is_intersect: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct IMesh {
    pub verts: Vec<IVert>,
    pub faces: Vec<IFace>,
}

/// Replace non-finite coordinates with 0 (`clean_float3`), so exact
/// arithmetic upstream never sees NaN/inf.
pub fn clean_float3(co: [f32; 3]) -> [f32; 3] {
    let mut cleaned = co;
    for c in cleaned.iter_mut() {
        if !c.is_finite() {
            *c = 0.0;
        }
    }
    cleaned
}

/// Build the intermediate polygonal mesh and its triangulation from the
/// mesh and caller-supplied `looptris` (`mesh_from_bm`). Vertices are
/// deduplicated by exact coordinate, as in the upstream arena; both
/// returned meshes share the same vertex indexing.
pub fn mesh_from_bm(mesh: &Mesh, looptris: &[[usize; 3]]) -> (IMesh, IMesh) {
    let mut arena: HashMap<[u64; 3], usize> = HashMap::new();
    let mut verts: Vec<IVert> = Vec::new();
    let mut vert_of: Vec<usize> = Vec::with_capacity(mesh.verts.len());
    for (i, v) in mesh.verts.iter().enumerate() {
        let co = clean_float3(v.co);
        let key = [co[0].to_bits() as u64, co[1].to_bits() as u64, co[2].to_bits() as u64];
        let idx = *arena.entry(key).or_insert_with(|| {
            verts.push(IVert { co: [co[0] as f64, co[1] as f64, co[2] as f64], orig: Some(i) });
            verts.len() - 1
        });
        vert_of.push(idx);
    }
    let edge_index = |a: usize, b: usize| -> Option<usize> {
        mesh.edges
            .iter()
            .position(|e| (e.v[0] == a && e.v[1] == b) || (e.v[0] == b && e.v[1] == a))
    };

    let mut faces = Vec::with_capacity(mesh.faces.len());
    for (fi, f) in mesh.faces.iter().enumerate() {
        let n = f.verts.len();
        faces.push(IFace {
            verts: f.verts.iter().map(|&v| vert_of[v]).collect(),
            orig: Some(fi),
            edge_orig: (0..n).map(|i| edge_index(f.verts[i], f.verts[(i + 1) % n])).collect(),
            is_intersect: vec![false; n],
        });
    }

    let mut tri_faces = Vec::with_capacity(looptris.len());
    for tri in looptris {
        let infos: Vec<(usize, usize, usize)> =
            tri.iter().filter_map(|&l| mesh.loop_info(l)).collect();
        if infos.len() != 3 {
            continue;
        }
        let orig = infos[0].0;
        let mut edge_orig = Vec::with_capacity(3);
        for j in 0..3 {
            // A real edge only if the loop's next vert is the next
            // triangle vert; otherwise it is an added diagonal.
            if infos[j].2 == infos[(j + 1) % 3].1 {
                edge_orig.push(edge_index(infos[j].1, infos[j].2));
            } else {
                edge_orig.push(None);
            }
        }
        tri_faces.push(IFace {
            verts: infos.iter().map(|&(_, v, _)| vert_of[v]).collect(),
            orig: Some(orig),
            edge_orig,
            is_intersect: vec![false; 3],
        });
    }

    (
        IMesh { verts: verts.clone(), faces },
        IMesh { verts, faces: tri_faces },
    )
}

/// True if every edge at the vert is a wire edge (no face uses it), or
/// the vert is isolated (`bmvert_attached_to_wire` / `BM_vert_is_wire`).
pub fn bmvert_attached_to_wire(mesh: &Mesh, v: usize) -> bool {
    !mesh.faces.iter().any(|f| f.verts.contains(&v))
}

/// True if any face using the vert is hidden.
pub fn bmvert_attached_to_hidden_face(mesh: &Mesh, v: usize) -> bool {
    mesh.faces.iter().any(|f| f.hidden && f.verts.contains(&v))
}

/* ------------------------------------------------------------------ */
/* Floating-point kernel (substitute for exact boolean_mesh)           */

type V3 = [f64; 3];
const EPS: f64 = 1e-10;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// Per-edge attributes carried through splitting:
/// `(original edge index, is intersection edge)`.
type EdgeAttr = (Option<usize>, bool);

#[derive(Clone, Debug)]
struct Fragment {
    pts: Vec<V3>,
    /// `edge_attr[i]` describes the edge from `pts[i]` to `pts[i + 1]`.
    edge_attr: Vec<EdgeAttr>,
    orig: Option<usize>,
    shape: i32,
}

impl Fragment {
    fn normal(&self) -> V3 {
        let mut n = [0.0; 3];
        for i in 0..self.pts.len() {
            let a = self.pts[i];
            let b = self.pts[(i + 1) % self.pts.len()];
            n = add(n, cross(a, b));
        }
        n
    }
    fn centroid(&self) -> V3 {
        let mut c = [0.0; 3];
        for p in &self.pts {
            c = add(c, *p);
        }
        scale(c, 1.0 / self.pts.len() as f64)
    }
}

/// Clip a fragment to one side of a plane (`keep_sign` = +1 keeps
/// `dot(n, p) + d >= 0`). The closing edge along the plane is marked
/// as an intersection edge only if `tag_cut` (its midpoint lies in the
/// triangle whose plane this is).
fn clip_fragment(frag: &Fragment, n: V3, d: f64, keep_sign: f64, tag_cut: bool) -> Option<Fragment> {
    // Emitted points with the attribute of the edge *into* each point.
    let mut out: Vec<(V3, EdgeAttr)> = Vec::new();
    let m = frag.pts.len();
    for i in 0..m {
        let a = frag.pts[i];
        let b = frag.pts[(i + 1) % m];
        let attr = frag.edge_attr[i];
        let da = keep_sign * (dot(n, a) + d);
        let db = keep_sign * (dot(n, b) + d);
        let a_in = da >= -EPS;
        let b_in = db >= -EPS;
        let intersect = |a: V3, b: V3, da: f64, db: f64| -> V3 {
            let t = if (da - db).abs() > 0.0 { da / (da - db) } else { 0.5 };
            add(a, scale(sub(b, a), t.clamp(0.0, 1.0)))
        };
        match (a_in, b_in) {
            (true, true) => out.push((b, attr)),
            (true, false) => out.push((intersect(a, b, da, db), attr)),
            (false, true) => {
                out.push((intersect(a, b, da, db), (None, tag_cut)));
                out.push((b, attr));
            }
            (false, false) => {}
        }
    }
    // Drop consecutive duplicates (including wrap-around).
    let mut pts: Vec<(V3, EdgeAttr)> = Vec::new();
    for item in out {
        if let Some(last) = pts.last() {
            if len(sub(item.0, last.0)) < 1e-12 {
                continue;
            }
        }
        pts.push(item);
    }
    if pts.len() > 1 && len(sub(pts[0].0, pts[pts.len() - 1].0)) < 1e-12 {
        pts.pop();
    }
    if pts.len() < 3 {
        return None;
    }
    let frag_out = Fragment {
        // Edge i (pts[i] -> pts[i+1]) takes the incoming attr of i+1.
        edge_attr: (0..pts.len()).map(|i| pts[(i + 1) % pts.len()].1).collect(),
        pts: pts.into_iter().map(|(p, _)| p).collect(),
        orig: frag.orig,
        shape: frag.shape,
    };
    if len(frag_out.normal()) < 1e-14 {
        return None;
    }
    Some(frag_out)
}

/// Segment where a triangle crosses a plane, if it spans it.
fn tri_plane_segment(tri: &[V3; 3], n: V3, d: f64) -> Option<(V3, V3)> {
    let dists: [f64; 3] = [dot(n, tri[0]) + d, dot(n, tri[1]) + d, dot(n, tri[2]) + d];
    let mut pts: Vec<V3> = Vec::new();
    for i in 0..3 {
        let (a, b) = (tri[i], tri[(i + 1) % 3]);
        let (da, db) = (dists[i], dists[(i + 1) % 3]);
        if da.abs() <= EPS {
            pts.push(a);
        }
        if (da > EPS && db < -EPS) || (da < -EPS && db > EPS) {
            let t = da / (da - db);
            pts.push(add(a, scale(sub(b, a), t)));
        }
    }
    pts.dedup_by(|a, b| len(sub(*a, *b)) < 1e-12);
    if pts.len() < 2 {
        return None;
    }
    // Farthest pair.
    let mut best = (pts[0], pts[1]);
    let mut best_d = 0.0;
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            let dd = len(sub(pts[i], pts[j]));
            if dd > best_d {
                best_d = dd;
                best = (pts[i], pts[j]);
            }
        }
    }
    if best_d < EPS {
        None
    } else {
        Some(best)
    }
}

fn tri_plane(tri: &[V3; 3]) -> (V3, f64) {
    let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
    let l = len(n);
    if l <= 0.0 {
        return ([0.0; 3], 0.0);
    }
    let n = scale(n, 1.0 / l);
    (n, -dot(n, tri[0]))
}

/// Do two triangles intersect in a segment (not just touch, and not
/// coplanar-overlap, which this kernel does not resolve)?
fn tris_intersect(a: &[V3; 3], b: &[V3; 3]) -> bool {
    let (na, da) = tri_plane(a);
    let (nb, db) = tri_plane(b);
    if len(na) == 0.0 || len(nb) == 0.0 {
        return false;
    }
    let dir = cross(na, nb);
    if len(dir) < 1e-12 {
        return false; // Parallel/coplanar.
    }
    let (Some(seg_a), Some(seg_b)) = (tri_plane_segment(a, nb, db), tri_plane_segment(b, na, da))
    else {
        return false;
    };
    let proj = |p: V3| dot(dir, p);
    let (a0, a1) = (proj(seg_a.0).min(proj(seg_a.1)), proj(seg_a.0).max(proj(seg_a.1)));
    let (b0, b1) = (proj(seg_b.0).min(proj(seg_b.1)), proj(seg_b.0).max(proj(seg_b.1)));
    a0.max(b0) < a1.min(b1) - EPS
}

/// Generalized winding number of `p` w.r.t. a triangle soup:
/// ~1 inside a closed outward mesh, ~0 outside, ~0.5 on the surface.
fn winding_number(p: V3, tris: &[[V3; 3]]) -> f64 {
    let mut sum = 0.0;
    for tri in tris {
        let a = sub(tri[0], p);
        let b = sub(tri[1], p);
        let c = sub(tri[2], p);
        let (la, lb, lc) = (len(a), len(b), len(c));
        if la < EPS || lb < EPS || lc < EPS {
            continue;
        }
        let det = dot(a, cross(b, c));
        let denom = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        sum += 2.0 * det.atan2(denom);
    }
    sum / (4.0 * std::f64::consts::PI)
}

fn bbox_overlap(a: &[V3; 3], b: &[V3; 3]) -> bool {
    for k in 0..3 {
        let (a_min, a_max) = (
            a.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min),
            a.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max),
        );
        let (b_min, b_max) = (
            b.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min),
            b.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max),
        );
        if a_max < b_min - EPS || b_max < a_min - EPS {
            return false;
        }
    }
    true
}

fn point_in_tri(p: V3, tri: &[V3; 3]) -> bool {
    // Barycentric sign test in the triangle plane (p is assumed near it).
    let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
    for i in 0..3 {
        let edge = sub(tri[(i + 1) % 3], tri[i]);
        if dot(n, cross(edge, sub(p, tri[i]))) < -1e-9 {
            return false;
        }
    }
    true
}

/// The kernel: split, classify, select. `tris` are the triangulated
/// input faces with their shape (from `shape_fn`); shapes other than
/// 0/1 are ignored, and shape 1 is folded from any positive shape.
fn boolean_kernel(
    input: &IMesh,
    shape_of_face: &[i32],
    mode: BoolOpType,
    use_self: bool,
) -> IMesh {
    struct Tri {
        pts: [V3; 3],
        orig: Option<usize>,
        shape: i32,
        edge_attr: [EdgeAttr; 3],
    }
    let mut tris: Vec<Tri> = Vec::new();
    for (fi, f) in input.faces.iter().enumerate() {
        let shape = shape_of_face.get(fi).copied().unwrap_or(-1);
        if shape < 0 || f.verts.len() != 3 {
            continue;
        }
        tris.push(Tri {
            pts: [
                input.verts[f.verts[0]].co,
                input.verts[f.verts[1]].co,
                input.verts[f.verts[2]].co,
            ],
            orig: f.orig,
            shape: if use_self { 0 } else { shape.min(1) },
            edge_attr: [
                (f.edge_orig[0], f.is_intersect[0]),
                (f.edge_orig[1], f.is_intersect[1]),
                (f.edge_orig[2], f.is_intersect[2]),
            ],
        });
    }

    // Candidate intersecting pairs -> planes to split by.
    let mut split_planes: Vec<Vec<usize>> = vec![Vec::new(); tris.len()];
    for i in 0..tris.len() {
        for j in i + 1..tris.len() {
            let same_shape = tris[i].shape == tris[j].shape;
            if same_shape && !use_self {
                continue;
            }
            if tris[i].orig.is_some() && tris[i].orig == tris[j].orig {
                continue;
            }
            if !bbox_overlap(&tris[i].pts, &tris[j].pts) {
                continue;
            }
            if tris_intersect(&tris[i].pts, &tris[j].pts) {
                split_planes[i].push(j);
                split_planes[j].push(i);
            }
        }
    }

    // Split each triangle by the planes of triangles it intersects.
    let mut fragments: Vec<Fragment> = Vec::new();
    for (i, tri) in tris.iter().enumerate() {
        let mut frags = vec![Fragment {
            pts: tri.pts.to_vec(),
            edge_attr: tri.edge_attr.to_vec(),
            orig: tri.orig,
            shape: tri.shape,
        }];
        for &j in &split_planes[i] {
            let (n, d) = tri_plane(&tris[j].pts);
            let mut next = Vec::new();
            for frag in frags {
                let signs: Vec<f64> = frag.pts.iter().map(|p| dot(n, *p) + d).collect();
                if !(signs.iter().any(|&s| s > EPS) && signs.iter().any(|&s| s < -EPS)) {
                    next.push(frag);
                    continue;
                }
                // Tag the cut as intersection only where it actually
                // crosses the other triangle: test the cut segment's
                // midpoint after clipping (approximated by the
                // fragment centroid's projection being in the tri is
                // too loose, so check both clipped pieces' new-edge
                // midpoints via a first pass with tagging on, then
                // clear tags whose midpoint is outside).
                for keep in [1.0, -1.0] {
                    if let Some(mut piece) = clip_fragment(&frag, n, d, keep, true) {
                        for (ei, attr) in piece.edge_attr.iter_mut().enumerate() {
                            if attr.1 && attr.0.is_none() {
                                let a = piece.pts[ei];
                                let b = piece.pts[(ei + 1) % piece.pts.len()];
                                let mid = scale(add(a, b), 0.5);
                                if !point_in_tri(mid, &tris[j].pts) {
                                    attr.1 = false;
                                }
                            }
                        }
                        next.push(piece);
                    }
                }
            }
            frags = next;
        }
        fragments.extend(frags);
    }

    // Classify and select.
    let shape_tris: [Vec<[V3; 3]>; 2] = [
        tris.iter().filter(|t| t.shape == 0).map(|t| t.pts).collect(),
        tris.iter().filter(|t| t.shape == 1).map(|t| t.pts).collect(),
    ];
    let mut kept: Vec<Fragment> = Vec::new();
    for mut frag in fragments {
        if mode == BoolOpType::None {
            kept.push(frag);
            continue;
        }
        let keep = if use_self {
            // Keep the outer shell: just outside the fragment along its
            // normal must be outside the solid.
            let n = frag.normal();
            let l = len(n);
            if l <= 0.0 {
                false
            } else {
                let p = add(frag.centroid(), scale(n, 1e-7 / l));
                winding_number(p, &shape_tris[0]).abs() < 0.5
            }
        } else {
            let other = &shape_tris[1 - frag.shape as usize];
            let w = winding_number(frag.centroid(), other).abs();
            let inside = w > 0.6;
            let on_surface = (w - 0.5).abs() <= 0.1;
            // On-surface fragments are usually coplanar duplicates of
            // the other operand's face: keep at most one copy (the
            // shape-0 one) where the surface bounds the result.
            match (mode, frag.shape) {
                (BoolOpType::Union, 0) => !inside,
                (BoolOpType::Union, _) => !inside && !on_surface,
                (BoolOpType::Intersect, 0) => inside || on_surface,
                (BoolOpType::Intersect, _) => inside,
                (BoolOpType::Difference, 0) => !inside && !on_surface,
                (BoolOpType::Difference, _) => {
                    if inside {
                        // Flip operand-1 fragments to face outward.
                        frag.pts.reverse();
                        frag.edge_attr.reverse();
                        // Edge i now runs pts[i] -> pts[i+1], which was
                        // edge (n-2-i) before reversal; rotate attrs so
                        // each stays with its geometric edge.
                        let m = frag.edge_attr.len();
                        if m > 1 {
                            frag.edge_attr.rotate_right(1);
                        }
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            }
        };
        if keep {
            kept.push(frag);
        }
    }

    // Assemble output, welding coincident verts on a 1e-7 grid and
    // recovering original vert indices where a point matches one.
    let quantize = |p: V3| -> [i64; 3] {
        [
            (p[0] / 1e-7).round() as i64,
            (p[1] / 1e-7).round() as i64,
            (p[2] / 1e-7).round() as i64,
        ]
    };
    let mut orig_by_key: HashMap<[i64; 3], usize> = HashMap::new();
    for v in &input.verts {
        if let Some(orig) = v.orig {
            orig_by_key.entry(quantize(v.co)).or_insert(orig);
        }
    }
    let mut out = IMesh::default();
    let mut vert_map: HashMap<[i64; 3], usize> = HashMap::new();
    for frag in kept {
        let mut verts = Vec::with_capacity(frag.pts.len());
        for p in &frag.pts {
            let key = quantize(*p);
            let idx = *vert_map.entry(key).or_insert_with(|| {
                out.verts.push(IVert { co: *p, orig: orig_by_key.get(&key).copied() });
                out.verts.len() - 1
            });
            if verts.last() != Some(&idx) {
                verts.push(idx);
            }
        }
        if verts.len() > 1 && verts.first() == verts.last() {
            verts.pop();
        }
        if verts.len() < 3 {
            continue;
        }
        // Edge attrs may no longer align if welding dropped a point;
        // truncate/pad defensively (attrs are advisory: tagging).
        let mut edge_orig: Vec<Option<usize>> =
            frag.edge_attr.iter().map(|a| a.0).collect();
        let mut is_intersect: Vec<bool> = frag.edge_attr.iter().map(|a| a.1).collect();
        edge_orig.resize(verts.len(), None);
        is_intersect.resize(verts.len(), false);
        out.faces.push(IFace { verts, orig: frag.orig, edge_orig, is_intersect });
    }
    out
}

/* ------------------------------------------------------------------ */
/* Applying output back to the mesh                                    */

/// Change `mesh` to match `m_out` (`apply_mesh_output_to_bmesh`).
/// Original verts/faces are reused where the output references them;
/// unused geometry is killed except wire edges and (with
/// `keep_hidden`) hidden geometry. Intersection edges get tagged.
/// Returns whether anything changed.
pub fn apply_mesh_output_to_bmesh(mesh: &mut Mesh, m_out: &IMesh, keep_hidden: bool) -> bool {
    let mut any_change = false;

    let keep_vert: Vec<bool> = (0..mesh.verts.len())
        .map(|v| {
            bmvert_attached_to_wire(mesh, v)
                || (keep_hidden
                    && (mesh.verts[v].hidden || bmvert_attached_to_hidden_face(mesh, v)))
        })
        .collect();
    let keep_face: Vec<bool> = mesh
        .faces
        .iter()
        .map(|f| keep_hidden && f.hidden)
        .collect();

    // Map output verts to mesh verts, reusing originals.
    let mut new_mesh = Mesh::default();
    let mut vert_remap: HashMap<usize, usize> = HashMap::new(); // old idx -> new idx
    let mut map_old_vert = |mesh: &Mesh,
                            new_mesh: &mut Mesh,
                            remap: &mut HashMap<usize, usize>,
                            old: usize|
     -> usize {
        *remap.entry(old).or_insert_with(|| {
            new_mesh.verts.push(mesh.verts[old]);
            new_mesh.verts.len() - 1
        })
    };
    let mut out_vert: Vec<usize> = Vec::with_capacity(m_out.verts.len());
    for v in &m_out.verts {
        match v.orig {
            Some(orig) if orig < mesh.verts.len() => {
                out_vert.push(map_old_vert(mesh, &mut new_mesh, &mut vert_remap, orig));
            }
            _ => {
                new_mesh.verts.push(Vert {
                    co: [v.co[0] as f32, v.co[1] as f32, v.co[2] as f32],
                    ..Default::default()
                });
                out_vert.push(new_mesh.verts.len() - 1);
                any_change = true;
            }
        }
    }

    // Existing faces by sorted vert set (either winding counts).
    let mut existing: HashMap<Vec<usize>, usize> = HashMap::new();
    for (fi, f) in mesh.faces.iter().enumerate() {
        let mut key = f.verts.clone();
        key.sort_unstable();
        existing.entry(key).or_insert(fi);
    }
    let old_edge_attr: HashMap<(usize, usize), Edge> = mesh
        .edges
        .iter()
        .map(|e| ((e.v[0].min(e.v[1]), e.v[0].max(e.v[1])), *e))
        .collect();

    let mut kept_old_faces: HashSet<usize> = HashSet::new();
    let mut intersect_pairs: HashSet<(usize, usize)> = HashSet::new();
    for f in &m_out.faces {
        let old_verts: Option<Vec<usize>> = f
            .verts
            .iter()
            .map(|&v| m_out.verts[v].orig)
            .collect();
        let reused = old_verts.as_ref().and_then(|vs| {
            let mut key = vs.clone();
            key.sort_unstable();
            existing.get(&key).copied()
        });
        if let Some(fi) = reused {
            if kept_old_faces.insert(fi) {
                let old = &mesh.faces[fi];
                let verts: Vec<usize> = old
                    .verts
                    .iter()
                    .map(|&v| map_old_vert(mesh, &mut new_mesh, &mut vert_remap, v))
                    .collect();
                new_mesh.faces.push(Face { verts, ..old.clone() });
            }
            continue;
        }
        let verts: Vec<usize> = f.verts.iter().map(|&v| out_vert[v]).collect();
        let (mat, select) = match f.orig {
            Some(fi) if fi < mesh.faces.len() => (mesh.faces[fi].mat, mesh.faces[fi].select),
            _ => (0, false),
        };
        for (i, &isect) in f.is_intersect.iter().enumerate() {
            if isect {
                let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
                intersect_pairs.insert((a.min(b), a.max(b)));
            }
        }
        new_mesh.faces.push(Face { verts, hidden: false, select, mat });
        any_change = true;
    }

    // Kept hidden faces and wire edges / kept verts.
    for (fi, f) in mesh.faces.iter().enumerate() {
        if keep_face[fi] && !kept_old_faces.contains(&fi) {
            let verts: Vec<usize> = f
                .verts
                .iter()
                .map(|&v| map_old_vert(mesh, &mut new_mesh, &mut vert_remap, v))
                .collect();
            new_mesh.faces.push(Face { verts, ..f.clone() });
        }
    }
    let mut wire_pairs: Vec<(usize, usize, Edge)> = Vec::new();
    for e in &mesh.edges {
        let in_face = mesh.faces.iter().any(|f| {
            let n = f.verts.len();
            (0..n).any(|i| {
                let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
                (a == e.v[0] && b == e.v[1]) || (a == e.v[1] && b == e.v[0])
            })
        });
        if !in_face {
            let a = map_old_vert(mesh, &mut new_mesh, &mut vert_remap, e.v[0]);
            let b = map_old_vert(mesh, &mut new_mesh, &mut vert_remap, e.v[1]);
            wire_pairs.push((a, b, *e));
        }
    }
    for (v, &keep) in keep_vert.iter().enumerate() {
        if keep {
            map_old_vert(mesh, &mut new_mesh, &mut vert_remap, v);
        }
    }
    if vert_remap.len() < mesh.verts.len()
        || new_mesh.faces.len() != mesh.faces.len()
    {
        any_change = true;
    }

    // Rebuild edges from faces (copying old edge attributes where the
    // pair existed) plus wire edges; tag intersection edges.
    let mut edge_pairs: Vec<(usize, usize)> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for f in &new_mesh.faces {
        for i in 0..f.verts.len() {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
            if seen.insert((a.min(b), a.max(b))) {
                edge_pairs.push((a, b));
            }
        }
    }
    // Reverse remap for attribute lookup.
    let rev: HashMap<usize, usize> = vert_remap.iter().map(|(&o, &n)| (n, o)).collect();
    for (a, b) in edge_pairs {
        let mut edge = Edge { v: [a, b], ..Default::default() };
        if let (Some(&oa), Some(&ob)) = (rev.get(&a), rev.get(&b)) {
            if let Some(old) = old_edge_attr.get(&(oa.min(ob), oa.max(ob))) {
                edge.select = old.select;
            }
        }
        if intersect_pairs.contains(&(a.min(b), a.max(b))) {
            edge.tag = true;
        }
        new_mesh.edges.push(edge);
    }
    for (a, b, old) in wire_pairs {
        if seen.insert((a.min(b), a.max(b))) {
            new_mesh.edges.push(Edge { v: [a, b], tag: old.tag, select: old.select });
        }
    }

    *mesh = new_mesh;
    any_change
}

/// Separate faces incident on tagged (intersection) edges by giving
/// each such face its own copies of the edge endpoints. This is the
/// `use_separate_all` step (upstream calls `BM_mesh_edgesplit`).
fn separate_intersection_edges(mesh: &mut Mesh) {
    let tagged: HashSet<(usize, usize)> = mesh
        .edges
        .iter()
        .filter(|e| e.tag)
        .map(|e| (e.v[0].min(e.v[1]), e.v[0].max(e.v[1])))
        .collect();
    if tagged.is_empty() {
        return;
    }
    let mut first_use: HashSet<(usize, usize)> = HashSet::new();
    for fi in 0..mesh.faces.len() {
        let verts = mesh.faces[fi].verts.clone();
        let n = verts.len();
        let mut replacement: HashMap<usize, usize> = HashMap::new();
        for i in 0..n {
            let (a, b) = (verts[i], verts[(i + 1) % n]);
            let key = (a.min(b), a.max(b));
            if tagged.contains(&key) && !first_use.insert(key) {
                for v in [a, b] {
                    replacement.entry(v).or_insert_with(|| {
                        let vert = mesh.verts[v];
                        mesh.verts.push(vert);
                        mesh.verts.len() - 1
                    });
                }
            }
        }
        if !replacement.is_empty() {
            for v in mesh.faces[fi].verts.iter_mut() {
                if let Some(&nv) = replacement.get(v) {
                    *v = nv;
                }
            }
        }
    }
    // Rebuild edges.
    let old: HashMap<(usize, usize), Edge> = mesh
        .edges
        .iter()
        .map(|e| ((e.v[0].min(e.v[1]), e.v[0].max(e.v[1])), *e))
        .collect();
    mesh.edges.clear();
    let faces: Vec<Vec<usize>> = mesh.faces.iter().map(|f| f.verts.clone()).collect();
    for verts in faces {
        for i in 0..verts.len() {
            let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
            let idx = mesh.ensure_edge(a, b);
            if let Some(e) = old.get(&(a.min(b), a.max(b))) {
                mesh.edges[idx].tag = e.tag;
                mesh.edges[idx].select = e.select;
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Public entry points                                                 */

fn bmesh_boolean(
    mesh: &mut Mesh,
    looptris: &[[usize; 3]],
    test_fn: &mut dyn FnMut(usize) -> i32,
    nshapes: i32,
    use_self: bool,
    use_separate_all: bool,
    keep_hidden: bool,
    hole_tolerant: bool,
    mode: BoolOpType,
) -> bool {
    let _ = (nshapes, hole_tolerant); // Winding classification tolerates holes.
    let (_polygonal, triangulated) = mesh_from_bm(mesh, looptris);
    // Shape per triangulated face, via its original face.
    let shape_of_face: Vec<i32> = triangulated
        .faces
        .iter()
        .map(|f| {
            let orig = f.orig.unwrap_or(usize::MAX);
            if use_self && mode == BoolOpType::None {
                // Unary knife: every face test_fn does not reject.
                if orig != usize::MAX && test_fn(orig) != -1 {
                    0
                } else {
                    -1
                }
            } else if orig != usize::MAX {
                let v = test_fn(orig);
                if v >= 0 {
                    v
                } else {
                    -1
                }
            } else {
                -1
            }
        })
        .collect();
    let m_out = boolean_kernel(&triangulated, &shape_of_face, mode, use_self);
    let any_change = apply_mesh_output_to_bmesh(mesh, &m_out, keep_hidden);
    if use_separate_all {
        separate_intersection_edges(mesh);
    }
    any_change
}

/// Perform the boolean operation `boolean_mode` on `mesh`
/// (`BM_mesh_boolean`). `test_fn` classifies each face: 0 = first
/// operand, 1 = second, -1 = ignore. With `use_self`, the single
/// operand is self-intersected and interior pieces removed.
/// Returns whether the mesh changed.
#[allow(clippy::too_many_arguments)]
pub fn bm_mesh_boolean(
    mesh: &mut Mesh,
    looptris: &[[usize; 3]],
    test_fn: &mut dyn FnMut(usize) -> i32,
    nshapes: i32,
    use_self: bool,
    keep_hidden: bool,
    hole_tolerant: bool,
    boolean_mode: i32,
) -> bool {
    let Some(mode) = BoolOpType::from_i32(boolean_mode) else {
        return false;
    };
    bmesh_boolean(
        mesh, looptris, test_fn, nshapes, use_self, false, keep_hidden, hole_tolerant, mode,
    )
}

/// Knife intersection (`BM_mesh_boolean_knife`): cut along
/// intersections, remove nothing.
#[allow(clippy::too_many_arguments)]
pub fn bm_mesh_boolean_knife(
    mesh: &mut Mesh,
    looptris: &[[usize; 3]],
    test_fn: &mut dyn FnMut(usize) -> i32,
    nshapes: i32,
    use_self: bool,
    use_separate_all: bool,
    hole_tolerant: bool,
    keep_hidden: bool,
) -> bool {
    bmesh_boolean(
        mesh,
        looptris,
        test_fn,
        nshapes,
        use_self,
        use_separate_all,
        keep_hidden,
        hole_tolerant,
        BoolOpType::None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two unit cubes: A = [-1,1]^3 (mat 0), B shifted +1 in x (mat 1).
    /// Overlap volume is 4; each cube volume 8.
    fn two_cubes(shift: f32) -> (Mesh, Vec<i32>) {
        let mut m = Mesh::default();
        for (mat, dx) in [(0, 0.0f32), (1, shift)] {
            let base = m.verts.len();
            for co in [
                [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
                [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
            ] {
                m.add_vert([co[0] + dx, co[1], co[2]]);
            }
            for f in [
                [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
                [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7],
            ] {
                m.add_face(&f.map(|v| v + base), mat);
            }
        }
        let shapes: Vec<i32> = m.faces.iter().map(|f| f.mat).collect();
        (m, shapes)
    }

    fn run(mode: i32) -> Mesh {
        let (mut m, shapes) = two_cubes(1.0);
        let tris = m.looptris();
        let changed = bm_mesh_boolean(&mut m, &tris, &mut |f| shapes[f], 2, false, false, false, mode);
        assert!(changed);
        m
    }

    #[test]
    fn union_intersect_difference_volumes() {
        assert!((run(1).signed_volume() - 12.0).abs() < 1e-4, "union");
        assert!((run(0).signed_volume() - 4.0).abs() < 1e-4, "intersect");
        assert!((run(2).signed_volume() - 4.0).abs() < 1e-4, "difference");
    }

    #[test]
    fn disjoint_union_keeps_both() {
        let (mut m, shapes) = two_cubes(4.0);
        let tris = m.looptris();
        bm_mesh_boolean(&mut m, &tris, &mut |f| shapes[f], 2, false, false, false, 1);
        assert!((m.signed_volume() - 16.0).abs() < 1e-4);
    }

    #[test]
    fn knife_cuts_but_keeps_everything() {
        let (mut m, shapes) = two_cubes(1.0);
        let tris = m.looptris();
        bm_mesh_boolean_knife(&mut m, &tris, &mut |f| shapes[f], 2, false, false, false, false);
        assert!((m.signed_volume() - 16.0).abs() < 1e-4);
        assert!(m.faces.len() > 12, "faces were split: {}", m.faces.len());
        assert!(m.edges.iter().any(|e| e.tag), "intersection edges tagged");
    }

    #[test]
    fn mesh_from_bm_origins() {
        let (m, _) = two_cubes(1.0);
        let tris = m.looptris();
        let (poly, tri) = mesh_from_bm(&m, &tris);
        assert_eq!(poly.faces.len(), 12);
        assert_eq!(tri.faces.len(), 24);
        // Each quad gives one diagonal with no original edge.
        let diagonals = tri
            .faces
            .iter()
            .flat_map(|f| f.edge_orig.iter())
            .filter(|e| e.is_none())
            .count();
        assert_eq!(diagonals, 24);
        assert!(poly.verts.iter().all(|v| v.orig.is_some()));
    }

    #[test]
    fn clean_and_hidden() {
        assert_eq!(clean_float3([f32::NAN, 1.0, f32::INFINITY]), [0.0, 1.0, 0.0]);
        let (mut m, shapes) = two_cubes(1.0);
        // Add a hidden far-away triangle; keep_hidden must preserve it.
        let a = m.add_vert([10.0, 0.0, 0.0]);
        let b = m.add_vert([11.0, 0.0, 0.0]);
        let c = m.add_vert([10.0, 1.0, 0.0]);
        let f = m.add_face(&[a, b, c], 0);
        m.faces[f].hidden = true;
        let tris = m.looptris();
        let mut shapes2 = shapes.clone();
        shapes2.push(-1);
        bm_mesh_boolean(&mut m, &tris, &mut |fi| shapes2[fi], 2, false, true, false, 1);
        assert!(m.faces.iter().any(|fc| fc.hidden));
    }
}
