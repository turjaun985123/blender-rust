//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/editmesh_bvh.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Spatial queries over edit-mesh looptris: ray cast (plain and
//! face-filtered), closest vertex, closest face, and triangle
//! overlap pairs (two trees and self), with optional cage coordinates
//! and select/hidden face filtering at build time.
//! Omissions: the kdop BVH itself is replaced by a linear scan over
//! the included triangles (same results, no acceleration structure);
//! ray radius uses barycentric tolerance instead of the epsilon
//! ray-triangle test; overlap is AABB-level, where upstream reports
//! BVH node overlaps that callers refine themselves.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/editmesh_bvh.cc";
pub const ORIGINAL_LINES: u32 = 586;
pub const STATUS: &str = "written-partial";

pub type Float3 = [f32; 3];

pub const BMBVH_RESPECT_SELECT: i32 = 1 << 0;
pub const BMBVH_RESPECT_HIDDEN: i32 = 1 << 1;
pub const BMBVH_RETURN_ORIG: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BMVert {
    pub co: Float3,
    pub no: Float3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BMFace {
    pub no: Float3,
    pub select: bool,
    pub hidden: bool,
}

/// Local BMesh stand-in; looptris reference verts and their face.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub faces: Vec<BMFace>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoopTri {
    pub verts: [usize; 3],
    pub face: usize,
}

/// `BMBVHTree`: included looptri indices plus query context.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BmBvhTree {
    pub bm: BMesh,
    pub looptris: Vec<LoopTri>,
    /// Indices into `looptris` that passed the build filter.
    pub included: Vec<usize>,
    pub cos_cage: Option<Vec<Float3>>,
    pub flag: i32,
}

fn bm_face_is_select(face: &BMFace) -> bool {
    face.select
}
fn bm_face_is_not_hidden(face: &BMFace) -> bool {
    !face.hidden
}

/// Build with an explicit per-face test. The test result is cached
/// per consecutive run of looptris of the same face, as upstream.
/// `flag` must not contain the respect bits when a test is given.
pub fn bke_bmbvh_new_ex(
    bm: BMesh,
    looptris: Vec<LoopTri>,
    flag: i32,
    cos_cage: Option<Vec<Float3>>,
    test_fn: Option<&dyn Fn(&BMFace) -> bool>,
) -> BmBvhTree {
    if test_fn.is_some() {
        debug_assert_eq!(flag & (BMBVH_RESPECT_SELECT | BMBVH_RESPECT_HIDDEN), 0);
    }
    let mut included = Vec::new();
    let mut prev_face: Option<usize> = None;
    let mut prev_result = false;
    for (i, ltri) in looptris.iter().enumerate() {
        let keep = match test_fn {
            None => true,
            Some(test) => {
                if prev_face != Some(ltri.face) {
                    prev_result = test(&bm.faces[ltri.face]);
                    prev_face = Some(ltri.face);
                }
                prev_result
            }
        };
        if keep {
            included.push(i);
        }
    }
    BmBvhTree { bm, looptris, included, cos_cage, flag }
}

/// Build honouring `BMBVH_RESPECT_SELECT` / `BMBVH_RESPECT_HIDDEN`
/// (select wins when both are set); the respect bits are stripped
/// from the stored flag.
pub fn bke_bmbvh_new(
    bm: BMesh,
    looptris: Vec<LoopTri>,
    flag: i32,
    cos_cage: Option<Vec<Float3>>,
) -> BmBvhTree {
    let test: Option<&dyn Fn(&BMFace) -> bool> = if flag & BMBVH_RESPECT_SELECT != 0 {
        Some(&bm_face_is_select)
    } else if flag & BMBVH_RESPECT_HIDDEN != 0 {
        Some(&bm_face_is_not_hidden)
    } else {
        None
    };
    let flag = flag & !(BMBVH_RESPECT_SELECT | BMBVH_RESPECT_HIDDEN);
    bke_bmbvh_new_ex(bm, looptris, flag, cos_cage, test)
}

/// `BKE_bmbvh_new_from_editmesh` with the edit mesh's looptris.
pub fn bke_bmbvh_new_from_editmesh(
    bm: BMesh,
    editmesh_looptris: Vec<LoopTri>,
    flag: i32,
    cos_cage: Option<Vec<Float3>>,
) -> BmBvhTree {
    bke_bmbvh_new(bm, editmesh_looptris, flag, cos_cage)
}

impl BmBvhTree {
    fn tri_cos(&self, ltri: &LoopTri) -> [Float3; 3] {
        match &self.cos_cage {
            Some(cage) => std::array::from_fn(|i| cage[ltri.verts[i]]),
            None => std::array::from_fn(|i| self.bm.verts[ltri.verts[i]].co),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RayHit {
    pub face: usize,
    pub tri_index: usize,
    pub dist: f32,
    pub hit_co: Float3,
    pub cage_hit_co: Float3,
    pub normal: Float3,
    pub uv: [f32; 2],
}

fn ray_cast_impl(
    tree: &BmBvhTree,
    origin: Float3,
    dir: Float3,
    radius: f32,
    max_dist: f32,
    filter: Option<&dyn Fn(&BMFace) -> bool>,
) -> Option<RayHit> {
    let mut best: Option<RayHit> = None;
    let mut best_dist = max_dist;
    for &index in &tree.included {
        let ltri = &tree.looptris[index];
        if let Some(filter) = filter {
            if !filter(&tree.bm.faces[ltri.face]) {
                continue;
            }
        }
        let cos = tree.tri_cos(ltri);
        if let Some((dist, uv)) = ray_tri(origin, dir, cos, radius) {
            if dist < best_dist {
                best_dist = dist;
                let cage_hit = add(origin, scale(dir, dist));
                let hit_co = if tree.flag & BMBVH_RETURN_ORIG != 0 {
                    // Barycentric interpolation of original coords.
                    let orig: [Float3; 3] =
                        std::array::from_fn(|i| tree.bm.verts[ltri.verts[i]].co);
                    interp_uv(orig, uv)
                } else {
                    cage_hit
                };
                best = Some(RayHit {
                    face: ltri.face,
                    tri_index: index,
                    dist,
                    hit_co,
                    cage_hit_co: cage_hit,
                    normal: tree.bm.faces[ltri.face].no,
                    uv,
                });
            }
        }
    }
    // Upstream: a hit exactly at the initial distance is no hit.
    best.filter(|hit| hit.dist != max_dist)
}

/// Closest ray hit within `max_dist` (upstream `*r_dist` in/out).
pub fn bke_bmbvh_ray_cast(
    tree: &BmBvhTree,
    origin: Float3,
    dir: Float3,
    radius: f32,
    max_dist: f32,
) -> Option<RayHit> {
    ray_cast_impl(tree, origin, dir, radius, max_dist, None)
}

/// Ray cast with an extra per-face filter.
pub fn bke_bmbvh_ray_cast_filter(
    tree: &BmBvhTree,
    origin: Float3,
    dir: Float3,
    radius: f32,
    max_dist: f32,
    filter: &dyn Fn(&BMFace) -> bool,
) -> Option<RayHit> {
    ray_cast_impl(tree, origin, dir, radius, max_dist, Some(filter))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClosestVert {
    pub vert: usize,
    pub co: Float3,
    pub normal: Float3,
    pub dist_sq: f32,
}

/// Closest vertex of any included triangle, strictly within
/// `dist_max`.
pub fn bke_bmbvh_find_vert_closest(
    tree: &BmBvhTree,
    co: Float3,
    dist_max: f32,
) -> Option<ClosestVert> {
    let dist_max_sq = dist_max * dist_max;
    let mut best: Option<ClosestVert> = None;
    for &index in &tree.included {
        let ltri = &tree.looptris[index];
        let cos = tree.tri_cos(ltri);
        for i in 0..3 {
            let dist_sq = dist_squared(co, cos[i]);
            let better = best.map_or(true, |b| dist_sq < b.dist_sq);
            if better && dist_sq < dist_max_sq {
                best = Some(ClosestVert {
                    vert: ltri.verts[i],
                    co: cos[i],
                    normal: tree.bm.verts[ltri.verts[i]].no,
                    dist_sq,
                });
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClosestFace {
    pub face: usize,
    pub tri_index: usize,
    pub co: Float3,
    pub normal: Float3,
    pub dist_sq: f32,
}

/// Closest point on any included triangle, strictly within
/// `dist_max`.
pub fn bke_bmbvh_find_face_closest(
    tree: &BmBvhTree,
    co: Float3,
    dist_max: f32,
) -> Option<ClosestFace> {
    let dist_max_sq = dist_max * dist_max;
    let mut best: Option<ClosestFace> = None;
    for &index in &tree.included {
        let ltri = &tree.looptris[index];
        let cos = tree.tri_cos(ltri);
        let closest = closest_point_tri(co, cos);
        let dist_sq = dist_squared(co, closest);
        let better = best.map_or(true, |b| dist_sq < b.dist_sq);
        if better && dist_sq < dist_max_sq {
            best = Some(ClosestFace {
                face: ltri.face,
                tri_index: index,
                co: closest,
                normal: tree.bm.faces[ltri.face].no,
                dist_sq,
            });
        }
    }
    best
}

fn tri_aabb(cos: [Float3; 3]) -> (Float3, Float3) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for c in cos {
        for axis in 0..3 {
            min[axis] = min[axis].min(c[axis]);
            max[axis] = max[axis].max(c[axis]);
        }
    }
    (min, max)
}

fn aabb_overlap(a: (Float3, Float3), b: (Float3, Float3)) -> bool {
    (0..3).all(|axis| a.0[axis] <= b.1[axis] && b.0[axis] <= a.1[axis])
}

/// Overlapping triangle index pairs between two trees. When
/// `epsilon` is positive the second tree's boxes grow by it
/// (upstream epsilon handling for self-overlap).
pub fn bke_bmbvh_overlap(
    tree_a: &BmBvhTree,
    tree_b: &BmBvhTree,
    epsilon: f32,
) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for &index_a in &tree_a.included {
        let aabb_a = tri_aabb(tree_a.tri_cos(&tree_a.looptris[index_a]));
        for &index_b in &tree_b.included {
            let (mut min, mut max) = tri_aabb(tree_b.tri_cos(&tree_b.looptris[index_b]));
            if epsilon > 0.0 {
                for axis in 0..3 {
                    min[axis] -= epsilon;
                    max[axis] += epsilon;
                }
            }
            if aabb_overlap(aabb_a, (min, max)) {
                pairs.push((index_a, index_b));
            }
        }
    }
    pairs
}

/// Self-overlap: pairs of distinct triangles of the same tree,
/// each unordered pair once, excluding triangles of the same face
/// when they only share the face (upstream skips same-face pairs
/// via its callback for `index_a == index_b` and adjacency is the
/// caller's concern; here identical indices are excluded).
pub fn bke_bmbvh_overlap_self(tree: &BmBvhTree, epsilon: f32) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (pos_a, &index_a) in tree.included.iter().enumerate() {
        let aabb_a = tri_aabb(tree.tri_cos(&tree.looptris[index_a]));
        for &index_b in &tree.included[pos_a + 1..] {
            let (mut min, mut max) = tri_aabb(tree.tri_cos(&tree.looptris[index_b]));
            if epsilon > 0.0 {
                for axis in 0..3 {
                    min[axis] -= epsilon;
                    max[axis] += epsilon;
                }
            }
            if aabb_overlap(aabb_a, (min, max)) {
                pairs.push((index_a, index_b));
            }
        }
    }
    pairs
}

/* ------------------------------------------------------------------ */
/* Geometry helpers                                                    */

fn sub(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Float3, s: f32) -> Float3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dist_squared(a: Float3, b: Float3) -> f32 {
    dot(sub(a, b), sub(a, b))
}
fn interp_uv(cos: [Float3; 3], uv: [f32; 2]) -> Float3 {
    let w = 1.0 - uv[0] - uv[1];
    add(
        add(scale(cos[0], w), scale(cos[1], uv[0])),
        scale(cos[2], uv[1]),
    )
}

/// Möller–Trumbore; `radius > 0` widens the barycentric acceptance
/// (approximation of the epsilon test). Returns `(dist, [u, v])`
/// with `dist` along the (assumed normalized) direction.
fn ray_tri(origin: Float3, dir: Float3, cos: [Float3; 3], radius: f32) -> Option<(f32, [f32; 2])> {
    let e1 = sub(cos[1], cos[0]);
    let e2 = sub(cos[2], cos[0]);
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let t = sub(origin, cos[0]);
    let u = dot(t, p) * inv_det;
    let q = cross(t, e1);
    let v = dot(dir, q) * inv_det;
    let tol = if radius > 0.0 { radius } else { 0.0 };
    if u < -tol || v < -tol || u + v > 1.0 + tol {
        return None;
    }
    let dist = dot(e2, q) * inv_det;
    if dist < 0.0 {
        return None;
    }
    Some((dist, [u, v]))
}

/// Closest point on a triangle (Ericson's region tests).
fn closest_point_tri(p: Float3, cos: [Float3; 3]) -> Float3 {
    let (a, b, c) = (cos[0], cos[1], cos[2]);
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_tree(flag: i32) -> BmBvhTree {
        let bm = BMesh {
            verts: vec![
                BMVert { co: [0.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [1.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [1.0, 1.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [0.0, 1.0, 0.0], no: [0.0, 0.0, 1.0] },
            ],
            faces: vec![BMFace { no: [0.0, 0.0, 1.0], select: true, hidden: false }],
        };
        let looptris = vec![
            LoopTri { verts: [0, 1, 2], face: 0 },
            LoopTri { verts: [0, 2, 3], face: 0 },
        ];
        bke_bmbvh_new(bm, looptris, flag, None)
    }

    #[test]
    fn ray_cast_hits_and_misses() {
        let tree = quad_tree(0);
        let hit = bke_bmbvh_ray_cast(&tree, [0.25, 0.25, 1.0], [0.0, 0.0, -1.0], 0.0, f32::MAX)
            .unwrap();
        assert_eq!(hit.face, 0);
        assert!((hit.dist - 1.0).abs() < 1e-6);
        assert!(bke_bmbvh_ray_cast(&tree, [2.0, 2.0, 1.0], [0.0, 0.0, -1.0], 0.0, f32::MAX)
            .is_none());
        // Max distance clips the hit.
        assert!(bke_bmbvh_ray_cast(&tree, [0.25, 0.25, 1.0], [0.0, 0.0, -1.0], 0.0, 0.5)
            .is_none());
    }

    #[test]
    fn respect_hidden_excludes() {
        let mut tree = quad_tree(BMBVH_RESPECT_HIDDEN);
        assert_eq!(tree.included.len(), 2);
        tree.bm.faces[0].hidden = true;
        let tree = bke_bmbvh_new(tree.bm.clone(), tree.looptris.clone(), BMBVH_RESPECT_HIDDEN, None);
        assert!(tree.included.is_empty());
    }

    #[test]
    fn closest_vert_and_face() {
        let tree = quad_tree(0);
        let vert = bke_bmbvh_find_vert_closest(&tree, [0.9, 0.1, 0.5], 10.0).unwrap();
        assert_eq!(vert.vert, 1);
        let face = bke_bmbvh_find_face_closest(&tree, [0.5, 0.5, 2.0], 10.0).unwrap();
        assert_eq!(face.co, [0.5, 0.5, 0.0]);
        assert!(bke_bmbvh_find_face_closest(&tree, [0.5, 0.5, 2.0], 1.0).is_none());
    }

    #[test]
    fn overlap_self() {
        let tree = quad_tree(0);
        assert_eq!(bke_bmbvh_overlap_self(&tree, 0.0), vec![(0, 1)]);
    }
}
