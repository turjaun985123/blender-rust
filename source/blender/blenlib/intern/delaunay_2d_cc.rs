//! Rust port of upstream Blender file
//! `source/blender/blenlib/intern/delaunay_2d.cc` (commit 7d892b4e).
//! Write-only conversion: tests written, not run.
//!
//! 2D constrained Delaunay triangulation (`BLI_delaunay_2d.hh`):
//! input verts/edges/faces are constraints; output contains them
//! (split at intersections) plus Delaunay diagonals, optionally
//! clipped to the constrained interior with even-odd or non-zero
//! winding hole rules, with original-id tracking.
//!
//! Implementation strategy differs from upstream's incremental
//! SymEdge arrangement (`CDTArrangement`/`dc_tri` divide-and-conquer
//! plus `add_edge_constraint` walking): here vertices are merged
//! within epsilon, constraint segments are split at all mutual
//! intersections up front, a Bowyer-Watson Delaunay triangulation is
//! built, constraints are recovered by edge flipping, Delaunayhood
//! of the remaining edges is restored by Lawson flips, and regions
//! are classified by flood fill across constraint edges (parity for
//! even-odd, signed winding for non-zero). Same input/output
//! contract; different internals and complexity profile
//! (segment splitting is quadratic in constraint count).
//!
//! Omissions (hence `written-partial`):
//! - Only the `double` instantiation; upstream's exact `mpq_class`
//!   instantiation (used by the exact boolean) is not provided.
//!   Predicates are filtered f64 (`filtered_orient2d` /
//!   `filtered_incircle` style error bounds) with no exact fallback,
//!   so near-degenerate inputs may misclassify where upstream exact
//!   arithmetic would not.
//! - Epsilon snapping of a vertex onto a near edge is approximated
//!   by vertex merging + endpoint-on-segment splitting only.
//! - `CDT_CONSTRAINTS_VALID_BMESH*` face merging splits repeated
//!   vertices but does not guarantee upstream's exact diagonal
//!   choices for isolated holes inside a face.
//! - Debug drawing (`cdt_draw`, `short_se_dump`, stream operators)
//!   is not ported.

use std::collections::{HashMap, HashSet, VecDeque};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/delaunay_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3417;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Upstream `CDT_output_type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdtOutputType {
    /// `CDT_FULL`: all triangles, convex-hull boundary.
    Full,
    /// `CDT_INSIDE`: triangles enclosed by constraints.
    Inside,
    /// `CDT_INSIDE_WITH_HOLES`: even-odd hole rule.
    InsideWithHoles,
    /// `CDT_INSIDE_WITH_HOLES_NONZERO`: non-zero winding hole rule.
    InsideWithHolesNonzero,
    /// `CDT_CONSTRAINTS`: only constraints and their intersections.
    Constraints,
    /// `CDT_CONSTRAINTS_VALID_BMESH`.
    ConstraintsValidBmesh,
    /// `CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES`.
    ConstraintsValidBmeshWithHoles,
    /// `CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES_NONZERO`.
    ConstraintsValidBmeshWithHolesNonzero,
}
impl CdtOutputType {
    /// Upstream `output_uses_evenodd_holes`.
    pub fn uses_evenodd_holes(self) -> bool {
        matches!(
            self,
            Self::InsideWithHoles | Self::ConstraintsValidBmeshWithHoles
        )
    }
    /// Upstream `output_uses_nonzero_holes`.
    pub fn uses_nonzero_holes(self) -> bool {
        matches!(
            self,
            Self::InsideWithHolesNonzero | Self::ConstraintsValidBmeshWithHolesNonzero
        )
    }
}

/// Upstream `CDT_ids_needed_type` bitmask values.
pub const CDT_NO_ORIG_IDS: u32 = 0;
pub const CDT_ORIG_VERTS: u32 = 1 << 0;
pub const CDT_INTERSECTED_EDGES: u32 = 1 << 1;
pub const CDT_ORIG_EDGES: u32 = 1 << 2;
pub const CDT_ORIG_FACES: u32 = 1 << 3;
pub const CDT_CW_ORIG_FACES: u32 = 1 << 4;
pub const CDT_ONLY_ONE_ORIG: u32 = 1 << 5;

/// Upstream `CDT_input<double>`.
#[derive(Clone, Debug, Default)]
pub struct CdtInput {
    pub vert: Vec<[f64; 2]>,
    pub edge: Vec<[i32; 2]>,
    /// Face `i` is `face_vert_indices[face_offsets[i]..face_offsets[i+1]]`;
    /// upstream `OffsetIndices` (size = faces + 1). A trailing offset
    /// equal to the index count is expected; tolerated if missing.
    pub face_offsets: Vec<i32>,
    pub face_vert_indices: Vec<i32>,
    /// Nearness epsilon; 0 selects the internal 1e-8.
    pub epsilon: f64,
    pub needed_ids: u32,
}
impl CdtInput {
    pub fn faces(&self) -> Vec<&[i32]> {
        let mut out = Vec::new();
        if self.face_offsets.len() < 2 {
            return out;
        }
        for w in self.face_offsets.windows(2) {
            let (a, b) = (w[0].max(0) as usize, w[1].max(0) as usize);
            let b = b.min(self.face_vert_indices.len());
            let a = a.min(b);
            out.push(&self.face_vert_indices[a..b]);
        }
        out
    }
}

/// Upstream `CDT_result<double>`. Orig lists are populated only when
/// the corresponding `needed_ids` bit was set. `edge_orig` encoding:
/// values `< face_edge_offset` index input edges; otherwise
/// `(face + 1) * face_edge_offset + position_in_face`.
#[derive(Clone, Debug, Default)]
pub struct CdtResult {
    pub vert: Vec<[f64; 2]>,
    pub edge: Vec<[i32; 2]>,
    pub face: Vec<Vec<i32>>,
    pub vert_orig: Vec<Vec<u32>>,
    pub edge_orig: Vec<Vec<u32>>,
    pub intersected_edges_orig: Vec<[i32; 2]>,
    pub face_orig: Vec<Vec<u32>>,
    pub face_edge_offset: u32,
}

// ---------------------------------------------------------------------
// Filtered predicates (upstream `filtered_orient2d`/`filtered_incircle`
// for double, `in_line`, `math_abs`, `math_to_double`).

pub fn math_abs(v: f64) -> f64 {
    v.abs()
}
pub fn math_to_double(v: f64) -> f64 {
    v
}
/// Signed doubled area; > 0 iff `c` is left of `a -> b`.
fn orient2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
/// Sign of orient with a Shewchuk-style error bound; 0 = collinear
/// within the filter (upstream then falls back to exact arithmetic).
fn filtered_orient2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> i32 {
    let det = orient2d(a, b, c);
    let bound = (3.0 + 16.0 * f64::EPSILON)
        * f64::EPSILON
        * ((b[0] - a[0]).abs() * (c[1] - a[1]).abs()
            + (b[1] - a[1]).abs() * (c[0] - a[0]).abs());
    if det > bound {
        1
    } else if det < -bound {
        -1
    } else {
        0
    }
}
/// > 0 iff `d` is inside the circumcircle of CCW triangle `abc`.
fn incircle(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    let (adx, ady) = (a[0] - d[0], a[1] - d[1]);
    let (bdx, bdy) = (b[0] - d[0], b[1] - d[1]);
    let (cdx, cdy) = (c[0] - d[0], c[1] - d[1]);
    let abdet = adx * bdy - bdx * ady;
    let bcdet = bdx * cdy - cdx * bdy;
    let cadet = cdx * ady - adx * cdy;
    let alift = adx * adx + ady * ady;
    let blift = bdx * bdx + bdy * bdy;
    let clift = cdx * cdx + cdy * cdy;
    alift * bcdet + blift * cadet + clift * abdet
}
fn filtered_incircle(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> i32 {
    let det = incircle(a, b, c, d);
    // Conservative relative bound (upstream uses tighter constants).
    let scale = [a, b, c, d]
        .iter()
        .flat_map(|p| [(p[0] - d[0]).abs(), (p[1] - d[1]).abs()])
        .fold(0.0f64, f64::max);
    let bound = 64.0 * f64::EPSILON * scale.powi(4);
    if det > bound {
        1
    } else if det < -bound {
        -1
    } else {
        0
    }
}
/// Upstream `in_line`: `c` on segment `ab` (within filter).
fn in_line(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    filtered_orient2d(a, b, c) == 0
        && c[0] >= a[0].min(b[0]) - 1e-12
        && c[0] <= a[0].max(b[0]) + 1e-12
        && c[1] >= a[1].min(b[1]) - 1e-12
        && c[1] <= a[1].max(b[1]) + 1e-12
}
fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

// ---------------------------------------------------------------------
// Internal arrangement: merged verts + atomic constraint segments.

#[derive(Clone, Debug)]
struct Constraint {
    a: usize,
    b: usize,
    orig_ids: Vec<u32>,
    /// Net signed face-edge traversals in direction a->b (non-zero rule).
    winding: i32,
    /// Input polygon-boundary edges mapped here (even-odd rule).
    boundary_count: i32,
}

struct Workspace {
    verts: Vec<[f64; 2]>,
    vert_orig: Vec<Vec<u32>>,
    intersected: Vec<[i32; 2]>,
    eps: f64,
}
impl Workspace {
    /// Add or merge a vertex within epsilon (`add_vert` + merge logic).
    fn add_vert(&mut self, p: [f64; 2], orig: Option<u32>) -> usize {
        // Linear scan is O(n^2) worst case; upstream merges via the
        // triangulation walk. Acceptable for this port's scope, and
        // exact for the epsilon semantics.
        for (i, v) in self.verts.iter().enumerate() {
            if dist2(*v, p) <= self.eps * self.eps {
                if let Some(o) = orig {
                    if !self.vert_orig[i].contains(&o) {
                        self.vert_orig[i].push(o);
                    }
                }
                return i;
            }
        }
        self.verts.push(p);
        self.vert_orig.push(orig.into_iter().collect());
        self.intersected.push([-1, -1]);
        self.verts.len() - 1
    }
}

/// Raw (pre-split) constraint segment between merged vert indices.
#[derive(Clone)]
struct RawSeg {
    a: usize,
    b: usize,
    orig_id: u32,
    winding: i32,
    boundary: i32,
}

/// Segment intersection: returns `(t_on_ab, u_on_cd, point)` for a
/// proper crossing or an endpoint lying on the other segment.
fn seg_intersect(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
) -> Option<(f64, f64, [f64; 2])> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let denom = r[0] * s[1] - r[1] * s[0];
    let qp = [c[0] - a[0], c[1] - a[1]];
    if denom.abs() < 1e-300 {
        return None; // parallel/collinear handled by endpoint splits
    }
    let t = (qp[0] * s[1] - qp[1] * s[0]) / denom;
    let u = (qp[0] * r[1] - qp[1] * r[0]) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some((t, u, [a[0] + t * r[0], a[1] + t * r[1]]))
    } else {
        None
    }
}
fn param_on(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let r = [b[0] - a[0], b[1] - a[1]];
    let len2 = r[0] * r[0] + r[1] * r[1];
    if len2 == 0.0 {
        0.0
    } else {
        ((p[0] - a[0]) * r[0] + (p[1] - a[1]) * r[1]) / len2
    }
}

/// Split raw segments at every mutual intersection / on-segment
/// endpoint, then merge coincident atomic pieces. This replaces
/// upstream `add_edge_constraint`'s walk-and-split (`CrossData`,
/// `get_next_crossing_from_vert/edge`, `fill_crossdata_*`).
fn split_constraints(ws: &mut Workspace, raw: Vec<RawSeg>) -> Vec<Constraint> {
    // splits[i] = (param, vert index, other seg orig id)
    let mut splits: Vec<Vec<(f64, usize, u32)>> = vec![Vec::new(); raw.len()];
    for i in 0..raw.len() {
        for j in (i + 1)..raw.len() {
            let (s1, s2) = (&raw[i], &raw[j]);
            let (a, b, c, d) = (ws.verts[s1.a], ws.verts[s1.b], ws.verts[s2.a], ws.verts[s2.b]);
            if let Some((t, u, p)) = seg_intersect(a, b, c, d) {
                let v = ws.add_vert(p, None);
                if ws.intersected[v] == [-1, -1] {
                    ws.intersected[v] = [s1.orig_id as i32, s2.orig_id as i32];
                }
                splits[i].push((t, v, s2.orig_id));
                splits[j].push((u, v, s1.orig_id));
            }
            // Collinear / endpoint-on-segment cases.
            for (idx, seg, p_idx, other) in [
                (i, s1, s2.a, s2.orig_id),
                (i, s1, s2.b, s2.orig_id),
                (j, s2, s1.a, s1.orig_id),
                (j, s2, s1.b, s1.orig_id),
            ] {
                let (p, q, pt) = (ws.verts[seg.a], ws.verts[seg.b], ws.verts[p_idx]);
                if p_idx != seg.a && p_idx != seg.b && in_line(p, q, pt) {
                    splits[idx].push((param_on(p, q, pt), p_idx, other));
                }
            }
        }
    }
    let mut map: HashMap<(usize, usize), Constraint> = HashMap::new();
    let mut order: Vec<(usize, usize)> = Vec::new();
    for (i, seg) in raw.iter().enumerate() {
        let mut pts: Vec<(f64, usize)> = vec![(0.0, seg.a), (1.0, seg.b)];
        for (t, v, _) in &splits[i] {
            pts.push((t.clamp(0.0, 1.0), *v));
        }
        pts.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        pts.dedup_by(|x, y| x.1 == y.1);
        for w in pts.windows(2) {
            let (va, vb) = (w[0].1, w[1].1);
            if va == vb || dist2(ws.verts[va], ws.verts[vb]) <= ws.eps * ws.eps {
                continue;
            }
            let key = (va.min(vb), va.max(vb));
            let entry = map.entry(key).or_insert_with(|| {
                order.push(key);
                Constraint {
                    a: key.0,
                    b: key.1,
                    orig_ids: Vec::new(),
                    winding: 0,
                    boundary_count: 0,
                }
            });
            if !entry.orig_ids.contains(&seg.orig_id) {
                entry.orig_ids.push(seg.orig_id);
            }
            // Winding is directional: flip sign if this raw segment
            // runs opposite to the stored canonical direction.
            entry.winding += if va == key.0 { seg.winding } else { -seg.winding };
            entry.boundary_count += seg.boundary;
        }
    }
    order.into_iter().map(|k| map.remove(&k).unwrap()).collect()
}

// ---------------------------------------------------------------------
// Bowyer-Watson Delaunay + constraint recovery by flipping.
// (Upstream: `initial_triangulation`, `dc_tri`, `re_delaunay_triangulate`.)

type Tri = [usize; 3];

fn tri_orient(verts: &[[f64; 2]], t: Tri) -> f64 {
    orient2d(verts[t[0]], verts[t[1]], verts[t[2]])
}
fn make_ccw(verts: &[[f64; 2]], mut t: Tri) -> Option<Tri> {
    let o = tri_orient(verts, t);
    if o < 0.0 {
        t.swap(1, 2);
        Some(t)
    } else if o > 0.0 {
        Some(t)
    } else {
        None
    }
}

fn bowyer_watson(verts: &[[f64; 2]]) -> Vec<Tri> {
    let n = verts.len();
    if n < 3 {
        return Vec::new();
    }
    let (mut min, mut max) = ([f64::MAX; 2], [f64::MIN; 2]);
    for v in verts {
        for i in 0..2 {
            min[i] = min[i].min(v[i]);
            max[i] = max[i].max(v[i]);
        }
    }
    let d = ((max[0] - min[0]).max(max[1] - min[1]) * 100.0).max(1.0);
    let mid = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    let mut pts: Vec<[f64; 2]> = verts.to_vec();
    pts.push([mid[0] - 20.0 * d, mid[1] - d]);
    pts.push([mid[0], mid[1] + 20.0 * d]);
    pts.push([mid[0] + 20.0 * d, mid[1] - d]);
    let mut tris: Vec<Tri> = vec![[n, n + 1, n + 2]];
    if tri_orient(&pts, tris[0]) < 0.0 {
        tris[0].swap(1, 2);
    }
    for pi in 0..n {
        let p = pts[pi];
        let mut bad: Vec<usize> = Vec::new();
        for (ti, t) in tris.iter().enumerate() {
            if filtered_incircle(pts[t[0]], pts[t[1]], pts[t[2]], p) > 0 {
                bad.push(ti);
            }
        }
        // Boundary of the cavity: edges used once among bad triangles.
        let mut edge_count: HashMap<(usize, usize), (usize, [usize; 2])> = HashMap::new();
        for &ti in &bad {
            let t = tris[ti];
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                let key = (a.min(b), a.max(b));
                let entry = edge_count.entry(key).or_insert((0, [a, b]));
                entry.0 += 1;
            }
        }
        let bad_set: HashSet<usize> = bad.into_iter().collect();
        tris = tris
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !bad_set.contains(i))
            .map(|(_, t)| t)
            .collect();
        for (_, (count, [a, b])) in edge_count {
            if count == 1 {
                if let Some(t) = make_ccw(&pts, [a, b, pi]) {
                    tris.push(t);
                }
            }
        }
    }
    tris.into_iter()
        .filter(|t| t.iter().all(|&v| v < n))
        .collect()
}

fn edge_key(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}
fn tri_edges(t: Tri) -> [(usize, usize); 3] {
    [
        edge_key(t[0], t[1]),
        edge_key(t[1], t[2]),
        edge_key(t[2], t[0]),
    ]
}
fn has_edge(tris: &[Tri], e: (usize, usize)) -> bool {
    tris.iter().any(|t| tri_edges(*t).contains(&e))
}
/// Flip edge `e` if it is shared by two triangles forming a convex
/// quad. Returns the new diagonal.
fn flip_edge(verts: &[[f64; 2]], tris: &mut Vec<Tri>, e: (usize, usize)) -> Option<(usize, usize)> {
    let sharing: Vec<usize> = tris
        .iter()
        .enumerate()
        .filter(|(_, t)| tri_edges(**t).contains(&e))
        .map(|(i, _)| i)
        .collect();
    if sharing.len() != 2 {
        return None;
    }
    let opp = |t: Tri| *t.iter().find(|&&v| v != e.0 && v != e.1).unwrap();
    let (c, d) = (opp(tris[sharing[0]]), opp(tris[sharing[1]]));
    // Quad e.0-c-e.1-d must be strictly convex for a valid flip.
    let quad = [e.0, c, e.1, d];
    let mut signs = [0i32; 4];
    for i in 0..4 {
        signs[i] = filtered_orient2d(
            verts[quad[i]],
            verts[quad[(i + 1) % 4]],
            verts[quad[(i + 2) % 4]],
        );
    }
    if !(signs.iter().all(|&s| s > 0) || signs.iter().all(|&s| s < 0)) {
        return None;
    }
    let t1 = make_ccw(verts, [c, d, e.0])?;
    let t2 = make_ccw(verts, [d, c, e.1])?;
    tris[sharing[0]] = t1;
    tris[sharing[1]] = t2;
    Some(edge_key(c, d))
}
fn segments_properly_cross(verts: &[[f64; 2]], a: usize, b: usize, c: usize, d: usize) -> bool {
    let s1 = filtered_orient2d(verts[a], verts[b], verts[c]);
    let s2 = filtered_orient2d(verts[a], verts[b], verts[d]);
    let s3 = filtered_orient2d(verts[c], verts[d], verts[a]);
    let s4 = filtered_orient2d(verts[c], verts[d], verts[b]);
    s1 * s2 < 0 && s3 * s4 < 0
}

/// Recover every constraint segment as a triangulation edge by
/// flipping crossed edges (Anglada-style queue), then restore
/// Delaunayhood on non-constraint edges with Lawson flips.
fn enforce_constraints(verts: &[[f64; 2]], tris: &mut Vec<Tri>, constraints: &[Constraint]) {
    let constraint_set: HashSet<(usize, usize)> =
        constraints.iter().map(|c| edge_key(c.a, c.b)).collect();
    for con in constraints {
        let target = edge_key(con.a, con.b);
        if has_edge(tris, target) {
            continue;
        }
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        for t in tris.iter() {
            for e in tri_edges(*t) {
                if seen.insert(e)
                    && e.0 != con.a
                    && e.0 != con.b
                    && e.1 != con.a
                    && e.1 != con.b
                    && segments_properly_cross(verts, con.a, con.b, e.0, e.1)
                {
                    queue.push_back(e);
                }
            }
        }
        let mut guard = 0usize;
        while let Some(e) = queue.pop_front() {
            guard += 1;
            if guard > 100_000 || has_edge(tris, target) {
                break;
            }
            if !has_edge(tris, e) || constraint_set.contains(&e) {
                continue;
            }
            if !segments_properly_cross(verts, con.a, con.b, e.0, e.1) {
                continue;
            }
            match flip_edge(verts, tris, e) {
                Some(new_e) => {
                    if new_e != target
                        && segments_properly_cross(verts, con.a, con.b, new_e.0, new_e.1)
                    {
                        queue.push_back(new_e);
                    }
                }
                None => queue.push_back(e), // not yet flippable; retry later
            }
        }
    }
    // Lawson flips for Delaunayhood away from constraints.
    loop {
        let mut flipped = false;
        let edges: HashSet<(usize, usize)> =
            tris.iter().flat_map(|t| tri_edges(*t)).collect();
        for e in edges {
            if constraint_set.contains(&e) {
                continue;
            }
            let sharing: Vec<Tri> = tris
                .iter()
                .filter(|t| tri_edges(**t).contains(&e))
                .copied()
                .collect();
            if sharing.len() != 2 {
                continue;
            }
            let opp = |t: Tri| *t.iter().find(|&&v| v != e.0 && v != e.1).unwrap();
            let (c, d) = (opp(sharing[0]), opp(sharing[1]));
            // d inside circumcircle of (e.0, e.1, c) oriented CCW?
            let tri = match make_ccw(verts, [e.0, e.1, c]) {
                Some(t) => t,
                None => continue,
            };
            if filtered_incircle(verts[tri[0]], verts[tri[1]], verts[tri[2]], verts[d]) > 0
                && flip_edge(verts, tris, e).is_some()
            {
                flipped = true;
            }
        }
        if !flipped {
            break;
        }
    }
}

// ---------------------------------------------------------------------
// Region classification (upstream `detect_holes_with_fillrule_*`,
// `flood_fill_region_values`, `remove_outer_edges_until_constraints`,
// `remove_faces_in_holes`).

/// For each triangle: (parity, winding) of the region containing it,
/// flood-filled from the outside (parity 0, winding 0) across edges.
/// Crossing a constraint edge toggles parity iff its polygon-boundary
/// count is odd, and adds/subtracts its winding by direction.
fn classify_regions(
    verts: &[[f64; 2]],
    tris: &[Tri],
    constraints: &[Constraint],
) -> Vec<(i32, i32)> {
    let con_map: HashMap<(usize, usize), &Constraint> =
        constraints.iter().map(|c| (edge_key(c.a, c.b), c)).collect();
    // edge -> [(tri, opposite vert)]
    let mut edge_tris: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        for e in tri_edges(*t) {
            edge_tris.entry(e).or_default().push(i);
        }
    }
    let centroid = |t: Tri| {
        [
            (verts[t[0]][0] + verts[t[1]][0] + verts[t[2]][0]) / 3.0,
            (verts[t[0]][1] + verts[t[1]][1] + verts[t[2]][1]) / 3.0,
        ]
    };
    let mut result: Vec<Option<(i32, i32)>> = vec![None; tris.len()];
    let mut queue: VecDeque<usize> = VecDeque::new();
    // Seed: triangles on the convex hull are outside (parity/winding 0)
    // unless a constraint coincides with the hull edge, in which case
    // crossing it from outside still applies — handled by seeding a
    // virtual outside and processing hull edges first.
    for (i, t) in tris.iter().enumerate() {
        for e in tri_edges(*t) {
            if edge_tris[&e].len() == 1 {
                let (mut parity, mut winding) = (0, 0);
                if let Some(con) = con_map.get(&e) {
                    if con.boundary_count % 2 != 0 {
                        parity ^= 1;
                    }
                    // Outside is on the opposite side of the centroid.
                    let side = orient2d(verts[con.a], verts[con.b], centroid(*t));
                    winding += if side > 0.0 { con.winding } else { -con.winding };
                }
                if result[i].is_none() {
                    result[i] = Some((parity, winding));
                    queue.push_back(i);
                }
            }
        }
    }
    if queue.is_empty() && !tris.is_empty() {
        result[0] = Some((0, 0));
        queue.push_back(0);
    }
    while let Some(i) = queue.pop_front() {
        let (parity, winding) = result[i].unwrap();
        for e in tri_edges(tris[i]) {
            for &j in &edge_tris[&e] {
                if j == i || result[j].is_some() {
                    continue;
                }
                let (mut p, mut w) = (parity, winding);
                if let Some(con) = con_map.get(&e) {
                    if con.boundary_count % 2 != 0 {
                        p ^= 1;
                    }
                    // Crossing right->left of a->b adds winding.
                    let from_side = orient2d(verts[con.a], verts[con.b], centroid(tris[i]));
                    w += if from_side < 0.0 { con.winding } else { -con.winding };
                }
                result[j] = Some((p, w));
                queue.push_back(j);
            }
        }
    }
    result.into_iter().map(|r| r.unwrap_or((0, 0))).collect()
}

/// Winding number of polygon `poly` (vert indices into `verts`)
/// around point `p`; also used for face-orig labelling
/// (upstream `add_face_ids` flood fill).
fn polygon_winding(verts: &[[f64; 2]], poly: &[usize], p: [f64; 2]) -> i32 {
    let mut wn = 0;
    for i in 0..poly.len() {
        let a = verts[poly[i]];
        let b = verts[poly[(i + 1) % poly.len()]];
        if a[1] <= p[1] {
            if b[1] > p[1] && orient2d(a, b, p) > 0.0 {
                wn += 1;
            }
        } else if b[1] <= p[1] && orient2d(a, b, p) < 0.0 {
            wn -= 1;
        }
    }
    wn
}

/// Merge triangles across non-constraint edges into polygonal faces
/// (upstream `remove_non_constraint_edges[_leave_valid_bmesh]`).
/// Boundary loops are traced from directed edges whose neighbour is
/// in another region (or absent).
fn merge_faces(
    tris: &[Tri],
    keep: &[bool],
    constraint_set: &HashSet<(usize, usize)>,
    split_repeated: bool,
) -> Vec<Vec<i32>> {
    let n = tris.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut edge_tris: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        if keep[i] {
            for e in tri_edges(*t) {
                edge_tris.entry(e).or_default().push(i);
            }
        }
    }
    for (e, ts) in &edge_tris {
        if ts.len() == 2 && !constraint_set.contains(e) {
            let (ra, rb) = (find(&mut parent, ts[0]), find(&mut parent, ts[1]));
            if ra != rb {
                parent[ra] = rb;
            }
        }
    }
    // Directed boundary edges per region.
    let mut region_edges: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        if !keep[i] {
            continue;
        }
        let region = find(&mut parent, i);
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            let key = edge_key(a, b);
            let neighbour_same = edge_tris
                .get(&key)
                .map(|ts| {
                    ts.iter().any(|&j| j != i && find(&mut parent, j) == region)
                })
                .unwrap_or(false);
            if !neighbour_same {
                region_edges.entry(region).or_default().push((a, b));
            }
        }
    }
    let mut faces = Vec::new();
    for (_, edges) in region_edges {
        // Chain directed edges into loops.
        let mut by_start: HashMap<usize, Vec<usize>> = HashMap::new();
        for (idx, (a, _)) in edges.iter().enumerate() {
            by_start.entry(*a).or_default().push(idx);
        }
        let mut used = vec![false; edges.len()];
        for start in 0..edges.len() {
            if used[start] {
                continue;
            }
            let mut loop_verts = vec![edges[start].0];
            let mut cur = start;
            loop {
                used[cur] = true;
                let next_v = edges[cur].1;
                if next_v == loop_verts[0] {
                    break;
                }
                loop_verts.push(next_v);
                let next = by_start
                    .get(&next_v)
                    .and_then(|cands| cands.iter().find(|&&c| !used[c]).copied());
                match next {
                    Some(nx) => cur = nx,
                    None => break,
                }
            }
            if loop_verts.len() >= 3 {
                if split_repeated {
                    faces.extend(split_repeated_verts(loop_verts));
                } else {
                    faces.push(loop_verts.into_iter().map(|v| v as i32).collect());
                }
            }
        }
    }
    faces
}
/// Split a loop at repeated vertices into simple sub-loops
/// (valid-BMesh requirement: no vertex twice in one face).
fn split_repeated_verts(loop_verts: Vec<usize>) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let mut stack: Vec<Vec<usize>> = vec![loop_verts];
    while let Some(l) = stack.pop() {
        let mut seen: HashMap<usize, usize> = HashMap::new();
        let mut split_at = None;
        for (i, v) in l.iter().enumerate() {
            if let Some(&j) = seen.get(v) {
                split_at = Some((j, i));
                break;
            }
            seen.insert(*v, i);
        }
        match split_at {
            None => {
                if l.len() >= 3 {
                    out.push(l.into_iter().map(|v| v as i32).collect());
                }
            }
            Some((j, i)) => {
                let inner: Vec<usize> = l[j..i].to_vec();
                let mut outer: Vec<usize> = l[..j].to_vec();
                outer.extend_from_slice(&l[i..]);
                if inner.len() >= 3 {
                    stack.push(inner);
                }
                if outer.len() >= 3 {
                    stack.push(outer);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------
// Main entry (upstream `delaunay_calc` / `delaunay_2d_calc`,
// `add_input_verts`, `add_edge_constraints`, `add_face_constraints`,
// `prepare_cdt_for_output`, `get_cdt_output`).

/// Upstream `delaunay_2d_calc` for `double` coordinates.
pub fn delaunay_2d_calc(input: &CdtInput, output_type: CdtOutputType) -> CdtResult {
    let eps = if input.epsilon == 0.0 { 1e-8 } else { input.epsilon.abs() };
    let faces_in = input.faces();
    let max_face_len = faces_in.iter().map(|f| f.len()).max().unwrap_or(0) as u32;
    let face_edge_offset = (input.edge.len() as u32).max(max_face_len);

    let mut ws = Workspace {
        verts: Vec::new(),
        vert_orig: Vec::new(),
        intersected: Vec::new(),
        eps,
    };
    // add_input_verts: merge duplicates within epsilon.
    let mut input_to_merged: Vec<usize> = Vec::with_capacity(input.vert.len());
    for (i, v) in input.vert.iter().enumerate() {
        input_to_merged.push(ws.add_vert(*v, Some(i as u32)));
    }
    let resolve = |idx: i32| -> Option<usize> {
        if idx < 0 || idx as usize >= input_to_merged.len() {
            None
        } else {
            Some(input_to_merged[idx as usize])
        }
    };
    // Raw constraint segments: loose edges, then face edges.
    let mut raw: Vec<RawSeg> = Vec::new();
    for (i, e) in input.edge.iter().enumerate() {
        if let (Some(a), Some(b)) = (resolve(e[0]), resolve(e[1])) {
            if a != b {
                raw.push(RawSeg {
                    a,
                    b,
                    orig_id: i as u32,
                    winding: 0,
                    boundary: 0,
                });
            }
        }
    }
    let mut face_polys: Vec<Vec<usize>> = Vec::new();
    let mut valid_faces = 0usize;
    for (f, face) in faces_in.iter().enumerate() {
        let poly: Vec<usize> = face.iter().filter_map(|&i| resolve(i)).collect();
        // Drop consecutive duplicates (incl. wrap) from merging.
        let mut clean: Vec<usize> = Vec::new();
        for v in poly {
            if clean.last() != Some(&v) {
                clean.push(v);
            }
        }
        if clean.len() > 1 && clean.first() == clean.last() {
            clean.pop();
        }
        if clean.len() >= 3 {
            valid_faces += 1;
        }
        for pos in 0..clean.len() {
            let (a, b) = (clean[pos], clean[(pos + 1) % clean.len()]);
            if a != b {
                raw.push(RawSeg {
                    a,
                    b,
                    orig_id: (f as u32 + 1) * face_edge_offset + pos as u32,
                    winding: 1,
                    boundary: 1,
                });
            }
        }
        face_polys.push(clean);
    }
    let constraints = split_constraints(&mut ws, raw);
    let verts = ws.verts.clone();

    let mut output_type = output_type;
    if valid_faces == 0
        && !matches!(
            output_type,
            CdtOutputType::Full | CdtOutputType::Inside | CdtOutputType::Constraints
        )
    {
        output_type = CdtOutputType::Inside;
    }

    let mut tris = bowyer_watson(&verts);
    enforce_constraints(&verts, &mut tris, &constraints);
    let constraint_set: HashSet<(usize, usize)> =
        constraints.iter().map(|c| edge_key(c.a, c.b)).collect();
    let regions = classify_regions(&verts, &tris, &constraints);

    // Which triangles survive prepare_cdt_for_output.
    let keep: Vec<bool> = tris
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (parity, winding) = regions[i];
            match output_type {
                CdtOutputType::Full
                | CdtOutputType::Constraints
                | CdtOutputType::ConstraintsValidBmesh => true,
                CdtOutputType::Inside => {
                    // Enclosed by constraints: not reachable from the
                    // hull without crossing one. With input faces,
                    // centroid-in-face is the direct test.
                    if valid_faces > 0 {
                        let c = centroid_of(&verts, *t);
                        face_polys
                            .iter()
                            .any(|p| p.len() >= 3 && polygon_winding(&verts, p, c) != 0)
                    } else {
                        parity != 0 || winding != 0
                    }
                }
                CdtOutputType::InsideWithHoles
                | CdtOutputType::ConstraintsValidBmeshWithHoles => parity != 0,
                CdtOutputType::InsideWithHolesNonzero
                | CdtOutputType::ConstraintsValidBmeshWithHolesNonzero => winding != 0,
            }
        })
        .collect();

    // Faces.
    let (faces, face_tris): (Vec<Vec<i32>>, Vec<Option<usize>>) = match output_type {
        CdtOutputType::Constraints => (
            merge_faces(&tris, &keep, &constraint_set, false),
            Vec::new(),
        ),
        CdtOutputType::ConstraintsValidBmesh
        | CdtOutputType::ConstraintsValidBmeshWithHoles
        | CdtOutputType::ConstraintsValidBmeshWithHolesNonzero => (
            merge_faces(&tris, &keep, &constraint_set, true),
            Vec::new(),
        ),
        _ => {
            let mut fs = Vec::new();
            let mut fts = Vec::new();
            for (i, t) in tris.iter().enumerate() {
                if keep[i] {
                    fs.push(vec![t[0] as i32, t[1] as i32, t[2] as i32]);
                    fts.push(Some(i));
                }
            }
            (fs, fts)
        }
    };

    // Edges: triangulation edges of kept triangles (all for Full /
    // Constraints modes), plus every atomic constraint segment so
    // wire edges survive even outside kept faces.
    let con_by_key: HashMap<(usize, usize), &Constraint> =
        constraints.iter().map(|c| (edge_key(c.a, c.b), c)).collect();
    let mut edge_keys: Vec<(usize, usize)> = Vec::new();
    let mut edge_seen: HashSet<(usize, usize)> = HashSet::new();
    for (i, t) in tris.iter().enumerate() {
        let include = match output_type {
            CdtOutputType::Full | CdtOutputType::Constraints => true,
            CdtOutputType::ConstraintsValidBmesh
            | CdtOutputType::ConstraintsValidBmeshWithHoles
            | CdtOutputType::ConstraintsValidBmeshWithHolesNonzero => {
                // Only edges bounding output faces: constraint or hull.
                keep[i]
            }
            _ => keep[i],
        };
        if include {
            for e in tri_edges(*t) {
                let is_boundary = matches!(
                    output_type,
                    CdtOutputType::ConstraintsValidBmesh
                        | CdtOutputType::ConstraintsValidBmeshWithHoles
                        | CdtOutputType::ConstraintsValidBmeshWithHolesNonzero
                ) && !constraint_set.contains(&e)
                    && tris.iter().filter(|t2| tri_edges(**t2).contains(&e)).count() == 2;
                if !is_boundary && edge_seen.insert(e) {
                    edge_keys.push(e);
                }
            }
        }
    }
    for c in &constraints {
        let e = edge_key(c.a, c.b);
        if edge_seen.insert(e) {
            edge_keys.push(e);
        }
    }

    let only_one = input.needed_ids & CDT_ONLY_ONE_ORIG != 0;
    let truncate = |mut v: Vec<u32>| {
        if only_one {
            v.truncate(1);
        }
        v
    };
    let mut result = CdtResult {
        vert: verts,
        edge: edge_keys.iter().map(|e| [e.0 as i32, e.1 as i32]).collect(),
        face: faces,
        face_edge_offset,
        ..Default::default()
    };
    if input.needed_ids & CDT_ORIG_VERTS != 0 {
        result.vert_orig = ws.vert_orig.iter().map(|v| truncate(v.clone())).collect();
    }
    if input.needed_ids & CDT_INTERSECTED_EDGES != 0 {
        result.intersected_edges_orig = ws.intersected.clone();
    }
    if input.needed_ids & CDT_ORIG_EDGES != 0 {
        result.edge_orig = edge_keys
            .iter()
            .map(|e| {
                truncate(
                    con_by_key
                        .get(e)
                        .map(|c| c.orig_ids.clone())
                        .unwrap_or_default(),
                )
            })
            .collect();
    }
    if input.needed_ids & CDT_ORIG_FACES != 0 {
        let cw = input.needed_ids & CDT_CW_ORIG_FACES != 0;
        result.face_orig = result
            .face
            .iter()
            .enumerate()
            .map(|(fi, face)| {
                let _ = face_tris.get(fi);
                let c = face_centroid(&result.vert, face);
                let mut ids = Vec::new();
                for (f, poly) in face_polys.iter().enumerate() {
                    if poly.len() < 3 {
                        continue;
                    }
                    let wn = polygon_winding(&result.vert, poly, c);
                    if wn > 0 || (cw && wn < 0) {
                        ids.push(f as u32);
                    }
                }
                truncate(ids)
            })
            .collect();
    }
    result
}
fn centroid_of(verts: &[[f64; 2]], t: Tri) -> [f64; 2] {
    [
        (verts[t[0]][0] + verts[t[1]][0] + verts[t[2]][0]) / 3.0,
        (verts[t[0]][1] + verts[t[1]][1] + verts[t[2]][1]) / 3.0,
    ]
}
fn face_centroid(verts: &[[f64; 2]], face: &[i32]) -> [f64; 2] {
    if face.is_empty() {
        return [0.0, 0.0];
    }
    let mut c = [0.0, 0.0];
    for &v in face {
        c[0] += verts[v as usize][0];
        c[1] += verts[v as usize][1];
    }
    [c[0] / face.len() as f64, c[1] / face.len() as f64]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_input() -> CdtInput {
        CdtInput {
            vert: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            edge: vec![],
            face_offsets: vec![0, 4],
            face_vert_indices: vec![0, 1, 2, 3],
            epsilon: 0.0,
            needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES,
        }
    }
    fn area(result: &CdtResult) -> f64 {
        result
            .face
            .iter()
            .map(|f| {
                let mut a = 0.0;
                for i in 0..f.len() {
                    let p = result.vert[f[i] as usize];
                    let q = result.vert[f[(i + 1) % f.len()] as usize];
                    a += p[0] * q[1] - q[0] * p[1];
                }
                a.abs() / 2.0
            })
            .sum()
    }

    #[test]
    fn square_inside_two_triangles_unit_area() {
        let r = delaunay_2d_calc(&square_input(), CdtOutputType::Inside);
        assert_eq!(r.face.len(), 2);
        assert!((area(&r) - 1.0).abs() < 1e-9);
        assert!(r.face_orig.iter().all(|ids| ids == &vec![0]));
        // Boundary edges carry encoded face-edge ids.
        assert!(r.edge_orig.iter().flatten().any(|&id| id >= r.face_edge_offset));
    }

    #[test]
    fn crossing_edges_split_at_intersection() {
        let input = CdtInput {
            vert: vec![[0.0, 0.0], [2.0, 2.0], [0.0, 2.0], [2.0, 0.0]],
            edge: vec![[0, 1], [2, 3]],
            face_offsets: vec![0],
            face_vert_indices: vec![],
            epsilon: 0.0,
            needed_ids: CDT_INTERSECTED_EDGES | CDT_ORIG_EDGES,
        };
        let r = delaunay_2d_calc(&input, CdtOutputType::Full);
        assert_eq!(r.vert.len(), 5); // crossing point added
        assert!(r.vert.iter().any(|v| (v[0] - 1.0).abs() < 1e-9 && (v[1] - 1.0).abs() < 1e-9));
        assert!(r.intersected_edges_orig.iter().any(|e| *e == [0, 1] || *e == [1, 0]));
        // Both diagonals present as split constraint pieces.
        let pieces = r.edge_orig.iter().filter(|ids| !ids.is_empty()).count();
        assert_eq!(pieces, 4);
    }

    #[test]
    fn nested_squares_evenodd_hole_nonzero_filled() {
        // Outer CCW square + inner CCW square: even-odd makes a hole,
        // non-zero (same winding) fills it.
        let mut input = square_input();
        input.vert = vec![
            [0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0],
            [1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0],
        ];
        input.face_offsets = vec![0, 4, 8];
        input.face_vert_indices = vec![0, 1, 2, 3, 4, 5, 6, 7];
        let eo = delaunay_2d_calc(&input, CdtOutputType::InsideWithHoles);
        assert!((area(&eo) - 12.0).abs() < 1e-9, "even-odd area {}", area(&eo));
        let nz = delaunay_2d_calc(&input, CdtOutputType::InsideWithHolesNonzero);
        assert!((area(&nz) - 16.0).abs() < 1e-9, "nonzero area {}", area(&nz));
    }

    #[test]
    fn constraints_output_merges_to_polygon() {
        let r = delaunay_2d_calc(&square_input(), CdtOutputType::Constraints);
        assert_eq!(r.face.len(), 1);
        assert_eq!(r.face[0].len(), 4);
        assert!((area(&r) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn duplicate_verts_merge_with_orig_ids() {
        let mut input = square_input();
        input.vert.push([0.0, 0.0]); // duplicate of vert 0
        let r = delaunay_2d_calc(&input, CdtOutputType::Full);
        assert_eq!(r.vert.len(), 4);
        assert!(r.vert_orig.iter().any(|ids| ids.contains(&0) && ids.contains(&4)));
    }

    #[test]
    fn points_only_full_is_convex_hull_triangulation() {
        let input = CdtInput {
            vert: vec![[0.0, 0.0], [2.0, 0.0], [1.0, 1.0], [0.0, 2.0], [2.0, 2.0]],
            ..Default::default()
        };
        let r = delaunay_2d_calc(&input, CdtOutputType::Full);
        assert!((area(&r) - 4.0).abs() < 1e-9);
        assert!(r.face.iter().all(|f| f.len() == 3));
    }
}
