//! Rust port of upstream Blender file `source/blender/blenkernel/intern/displist.cc`
//! (commit 7d892b4e): display lists for legacy curves/surfaces — sampling
//! splines into polylines, surface grid indexing, polygon filling and
//! bounds. Self-contained: DNA curve data is reduced to the local types
//! below and triangulation is an ear-clipping fill.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/displist.cc";
pub const ORIGINAL_LINES: u32 = 1766;
pub const STATUS: &str = "written-partial: depsgraph/modifier evaluation (BKE_displist_make_curveTypes, curve_calc_modifiers_pre/post, surface object eval), bevel/extrude generation (rotateBevelPiece, fillBevelCap, bevfac mapping), exact CDT/scanfill fill with holes, taper-object evaluation and font conversion omitted (need Depsgraph/GeometrySet/BLI scanfill+delaunay); spline sampling, surf indexing, ear-clip fill, taper interpolation and minmax implemented";

pub const DL_POLY: i16 = 0;
pub const DL_SEGM: i16 = 1;
pub const DL_SURF: i16 = 2;
pub const DL_INDEX3: i16 = 4;
pub const DL_VERTS: i16 = 7;
pub const DL_CYCL_U: i16 = 1 << 0;
pub const DL_CYCL_V: i16 = 1 << 1;
pub const DL_FRONT_CURVE: i16 = 1 << 2;
pub const DL_BACK_CURVE: i16 = 1 << 3;
pub const DL_REVERSED: i16 = 1 << 4;

pub type Vec3 = [f32; 3];

/// One display-list element (upstream `DispList`); `verts`/`nors` are
/// flat xyz triples, `index` holds triangle indices for `DL_INDEX3`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DispList {
    pub typ: i16,
    pub flag: i16,
    pub parts: i32,
    pub nr: i32,
    pub col: i16,
    pub rt: i16,
    pub verts: Vec<f32>,
    pub nors: Vec<f32>,
    pub index: Vec<i32>,
    pub charidx: i32,
    pub totindex: i32,
}
impl DispList {
    pub fn new(typ: i16, points: &[Vec3]) -> Self {
        let mut verts = Vec::with_capacity(points.len() * 3);
        for p in points { verts.extend_from_slice(p); }
        Self { typ, parts: 1, nr: points.len() as i32, verts, ..Default::default() }
    }
    pub fn point(&self, i: usize) -> Option<Vec3> {
        self.verts.get(i * 3..i * 3 + 3).map(|s| [s[0], s[1], s[2]])
    }
    pub fn points(&self) -> Vec<Vec3> {
        self.verts.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
    }
}

/// `BKE_displist_free`: drop every element (ownership does the freeing).
pub fn bke_displist_free(lb: &mut Vec<DispList>) { lb.clear(); }

/// `BKE_displist_find`: first element of the given type.
pub fn bke_displist_find(lb: &[DispList], typ: i16) -> Option<usize> {
    lb.iter().position(|dl| dl.typ == typ)
}

/// `BKE_displist_surfindex_get`: quad corner indices for grid row `a`,
/// honouring cyclic U/V exactly as upstream. Returns `(b, p1..p4)`.
pub fn bke_displist_surfindex_get(dl: &DispList, a: i32) -> Option<(i32, i32, i32, i32, i32)> {
    if dl.flag & DL_CYCL_V == 0 && a == dl.parts - 1 { return None; }
    let (b, p1, p2, mut p3, mut p4);
    if dl.flag & DL_CYCL_U != 0 {
        p1 = dl.nr * a; p2 = p1 + dl.nr - 1; p3 = p1 + dl.nr; p4 = p2 + dl.nr; b = 0;
    } else {
        p2 = dl.nr * a; p1 = p2 + 1; p4 = p2 + dl.nr; p3 = p1 + dl.nr; b = 1;
    }
    if dl.flag & DL_CYCL_V != 0 && a == dl.parts - 1 {
        p3 -= dl.nr * dl.parts; p4 -= dl.nr * dl.parts;
    }
    Some((b, p1, p2, p3, p4))
}

/// `displist_surf_indices`: triangle index buffer for a `DL_SURF` grid.
pub fn displist_surf_indices(dl: &mut DispList) {
    dl.index.clear();
    if dl.typ != DL_SURF || dl.nr < 2 || dl.parts < 2 { dl.totindex = 0; return; }
    let cols = if dl.flag & DL_CYCL_U != 0 { dl.nr } else { dl.nr - 1 };
    for a in 0..dl.parts {
        let Some((b, p1, p2, p3, p4)) = bke_displist_surfindex_get(dl, a) else { continue };
        for j in 0..cols {
            // Walk along the row from the seed quad, wrapping when cyclic.
            let off = |base: i32| -> i32 {
                if dl.flag & DL_CYCL_U != 0 {
                    let row = base - base.rem_euclid(dl.nr);
                    row + (base + j).rem_euclid(dl.nr)
                } else { base + j }
            };
            let _ = b;
            let (q1, q2, q3, q4) = (off(p1), off(p2), off(p3), off(p4));
            dl.index.extend_from_slice(&[q1, q2, q3, q2, q4, q3]);
        }
    }
    dl.totindex = dl.index.len() as i32;
}

/* ---------------- spline sampling (curve_to_displist) ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplineKind { Bezier, Nurbs, Poly }

/// Reduced `Nurb`: control points, Bezier handles (left, centre, right
/// triples when `kind == Bezier`), weights for NURBS.
#[derive(Clone, Debug)]
pub struct Nurb {
    pub kind: SplineKind,
    pub points: Vec<Vec3>,
    pub handles: Vec<(Vec3, Vec3)>, // (left, right) per Bezier point
    pub handle_vect: Vec<(bool, bool)>,
    pub weights: Vec<f32>,
    pub order: usize,
    pub resolu: i32,
    pub cyclic: bool,
    pub hide: bool,
    pub mat_nr: i16,
    pub charidx: i32,
}
impl Default for Nurb {
    fn default() -> Self {
        Self { kind: SplineKind::Poly, points: Vec::new(), handles: Vec::new(),
               handle_vect: Vec::new(), weights: Vec::new(), order: 4, resolu: 12,
               cyclic: false, hide: false, mat_nr: 0, charidx: 0 }
    }
}

fn cubic(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    [a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
     a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
     a * p0[2] + b * p1[2] + c * p2[2] + d * p3[2]]
}

fn sample_bezier(nu: &Nurb, resolution: i32) -> Vec<Vec3> {
    let n = nu.points.len();
    let res = resolution.max(1);
    let mut out = Vec::new();
    let segs = if nu.cyclic { n } else { n.saturating_sub(1) };
    for i in 0..segs {
        let j = (i + 1) % n;
        let vect = nu.handle_vect.get(i).map(|h| h.1).unwrap_or(false)
            && nu.handle_vect.get(j).map(|h| h.0).unwrap_or(false);
        if vect {
            out.push(nu.points[i]);
        } else {
            let h_out = nu.handles.get(i).map(|h| h.1).unwrap_or(nu.points[i]);
            let h_in = nu.handles.get(j).map(|h| h.0).unwrap_or(nu.points[j]);
            for s in 0..res {
                out.push(cubic(nu.points[i], h_out, h_in, nu.points[j], s as f32 / res as f32));
            }
        }
    }
    if !nu.cyclic {
        if let Some(last) = nu.points.last() { out.push(*last); }
    }
    out
}

/// Cox–de Boor basis for a clamped (or wrapped, when cyclic) B-spline.
fn bspline_basis(i: usize, k: usize, t: f32, knots: &[f32]) -> f32 {
    if k == 0 {
        return if t >= knots[i] && (t < knots[i + 1] || (t == 1.0 && knots[i + 1] == 1.0)) {
            1.0
        } else { 0.0 };
    }
    let mut v = 0.0;
    let d1 = knots[i + k] - knots[i];
    if d1 > 0.0 { v += (t - knots[i]) / d1 * bspline_basis(i, k - 1, t, knots); }
    let d2 = knots[i + k + 1] - knots[i + 1];
    if d2 > 0.0 { v += (knots[i + k + 1] - t) / d2 * bspline_basis(i + 1, k - 1, t, knots); }
    v
}

fn sample_nurbs(nu: &Nurb, resolution: i32) -> Vec<Vec3> {
    let n = nu.points.len();
    let order = nu.order.clamp(2, n.max(2));
    let deg = order - 1;
    // Clamped uniform knot vector over [0, 1].
    let inner = n.saturating_sub(order);
    let mut knots = vec![0.0f32; order];
    for i in 1..=inner { knots.push(i as f32 / (inner + 1) as f32); }
    knots.extend(std::iter::repeat(1.0).take(order));
    let segments = if nu.cyclic { n } else { (n + 1).saturating_sub(order).max(1) };
    let total = (resolution.max(1) as usize) * segments;
    let w = |i: usize| nu.weights.get(i).copied().unwrap_or(1.0).max(1e-6);
    (0..=total).map(|s| {
        let t = (s as f32 / total as f32).min(1.0);
        let (mut acc, mut wsum) = ([0.0f32; 3], 0.0f32);
        for i in 0..n {
            let b = bspline_basis(i, deg, t, &knots) * w(i);
            if b != 0.0 {
                for a in 0..3 { acc[a] += b * nu.points[i][a]; }
                wsum += b;
            }
        }
        if wsum > 0.0 { [acc[0] / wsum, acc[1] / wsum, acc[2] / wsum] } else { nu.points[0] }
    }).collect()
}

/// `curve_to_displist`: sample each spline into a DL_POLY/DL_SEGM element.
/// `resolu_ren` overrides per-spline resolution when rendering.
pub fn curve_to_displist(nurbs: &[Nurb], for_render: bool, resolu_ren: i32,
                         editmode: bool, out: &mut Vec<DispList>) {
    for nu in nurbs {
        if nu.hide && editmode { continue; }
        if nu.points.len() < 2 { continue; }
        let resolution = if for_render && resolu_ren != 0 { resolu_ren } else { nu.resolu };
        let pts = match nu.kind {
            SplineKind::Bezier => sample_bezier(nu, resolution),
            SplineKind::Nurbs => sample_nurbs(nu, resolution),
            SplineKind::Poly => nu.points.clone(),
        };
        if pts.len() < 2 { continue; }
        let typ = if nu.cyclic && pts.len() != 2 { DL_POLY } else { DL_SEGM };
        let mut dl = DispList::new(typ, &pts);
        dl.col = nu.mat_nr;
        dl.charidx = nu.charidx;
        out.push(dl);
    }
}

/* ---------------- polygon fill (BKE_displist_fill) ---------------- */

/// Z of an intersection vertex interpolated along its source edge
/// (`isect_vert_calc_z` reduced to one edge).
pub fn isect_vert_calc_z(p: [f32; 2], a: Vec3, b: Vec3) -> f32 {
    let e = [b[0] - a[0], b[1] - a[1]];
    let len_sq = e[0] * e[0] + e[1] * e[1];
    let t = if len_sq < 1e-16 { 0.5 }
            else { (((p[0] - a[0]) * e[0] + (p[1] - a[1]) * e[1]) / len_sq).clamp(0.0, 1.0) };
    a[2] + t * (b[2] - a[2])
}

fn signed_area2(pts: &[Vec3]) -> f32 {
    let n = pts.len();
    (0..n).map(|i| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        a[0] * b[1] - b[0] * a[1]
    }).sum()
}

fn tri_cross(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let (d1, d2, d3) = (tri_cross(a, b, p), tri_cross(b, c, p), tri_cross(c, a, p));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clipping triangulation of one simple polygon (XY projection);
/// returns indices into `pts`. Degenerate input yields no triangles.
pub fn triangulate_polygon(pts: &[Vec3]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 { return Vec::new(); }
    let mut ids: Vec<usize> = (0..n).collect();
    if signed_area2(pts) < 0.0 { ids.reverse(); }
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while ids.len() > 3 {
        guard += 1;
        if guard > n * n { break; }
        let m = ids.len();
        let mut clipped = false;
        for k in 0..m {
            let (ia, ib, ic) = (ids[(k + m - 1) % m], ids[k], ids[(k + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if tri_cross(a, b, c) <= 0.0 { continue; }
            let blocked = ids.iter().any(|&id| {
                id != ia && id != ib && id != ic && point_in_tri(pts[id], a, b, c)
            });
            if blocked { continue; }
            tris.push([ia, ib, ic]);
            ids.remove(k);
            clipped = true;
            break;
        }
        if !clipped { break; }
    }
    if ids.len() == 3 { tris.push([ids[0], ids[1], ids[2]]); }
    tris
}

/// `BKE_displist_fill`: group DL_POLY outlines by (charidx, col) in
/// ascending order and emit one DL_INDEX3 per group. `flip_normal`
/// reverses triangle winding.
pub fn bke_displist_fill(dispbase: &[DispList], flip_normal: bool, to: &mut Vec<DispList>) {
    let mut groups: Vec<(i32, i16)> = Vec::new();
    for dl in dispbase {
        if dl.typ == DL_POLY && !groups.contains(&(dl.charidx, dl.col)) {
            groups.push((dl.charidx, dl.col));
        }
    }
    groups.sort();
    for (charidx, col) in groups {
        let mut verts: Vec<f32> = Vec::new();
        let mut index: Vec<i32> = Vec::new();
        let mut flag_accum = 0i16;
        for dl in dispbase.iter().filter(|d| d.typ == DL_POLY && d.charidx == charidx && d.col == col) {
            let pts = dl.points();
            let base = (verts.len() / 3) as i32;
            verts.extend_from_slice(&dl.verts[..pts.len() * 3]);
            flag_accum |= dl.flag;
            for tri in triangulate_polygon(&pts) {
                let mut t = [base + tri[0] as i32, base + tri[1] as i32, base + tri[2] as i32];
                if flip_normal != (dl.flag & DL_REVERSED != 0) { t.swap(1, 2); }
                index.extend_from_slice(&t);
            }
        }
        if index.is_empty() { continue; }
        let nr = (verts.len() / 3) as i32;
        to.push(DispList { typ: DL_INDEX3, flag: flag_accum, parts: 1, nr, col,
                           verts, index: index.clone(), charidx,
                           totindex: index.len() as i32, ..Default::default() });
    }
}

/// `curve_to_filledpoly` / `bevels_to_filledpoly` reduced: fill the
/// sampled outlines of `nurbs` directly.
pub fn curve_to_filledpoly(nurbs: &[Nurb], out: &mut Vec<DispList>) {
    let mut outlines = Vec::new();
    curve_to_displist(nurbs, false, 0, false, &mut outlines);
    bke_displist_fill(&outlines, false, out);
}

/* ---------------- taper + bounds ---------------- */

/// `BKE_displist_calc_taper` reduced to its interpolation core: sample a
/// taper profile (x = position along curve, y = radius factor) at `fac`.
pub fn displist_calc_taper(profile: &[Vec3], fac: f32) -> f32 {
    if profile.is_empty() { return 1.0; }
    if profile.len() == 1 { return profile[0][1]; }
    let x = fac.clamp(0.0, 1.0);
    for w in profile.windows(2) {
        if x >= w[0][0] && x <= w[1][0] {
            let span = w[1][0] - w[0][0];
            let t = if span.abs() < 1e-8 { 0.0 } else { (x - w[0][0]) / span };
            return w[0][1] + t * (w[1][1] - w[0][1]);
        }
    }
    if x < profile[0][0] { profile[0][1] } else { profile[profile.len() - 1][1] }
}

/// `BKE_displist_minmax`: bounds over all vertices; false when empty.
pub fn bke_displist_minmax(dispbase: &[DispList], min: &mut Vec3, max: &mut Vec3) -> bool {
    let mut found = false;
    for dl in dispbase {
        for p in dl.points() {
            if !found { *min = p; *max = p; found = true; }
            for a in 0..3 { min[a] = min[a].min(p[a]); max[a] = max[a].max(p[a]); }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surfindex_and_indices() {
        let mut dl = DispList { typ: DL_SURF, nr: 3, parts: 2, ..Default::default() };
        assert_eq!(bke_displist_surfindex_get(&dl, 0), Some((1, 1, 0, 4, 3)));
        assert_eq!(bke_displist_surfindex_get(&dl, 1), None);
        dl.flag = DL_CYCL_U | DL_CYCL_V;
        assert_eq!(bke_displist_surfindex_get(&dl, 1), Some((0, 3, 5, 0, 2)));
        displist_surf_indices(&mut dl);
        assert_eq!(dl.totindex as usize, dl.index.len());
        assert!(!dl.index.is_empty());
    }
    #[test]
    fn sampling_and_fill() {
        let square = Nurb { kind: SplineKind::Poly, cyclic: true,
            points: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            ..Default::default() };
        let mut out = Vec::new();
        curve_to_displist(&[square.clone()], false, 0, false, &mut out);
        assert_eq!(out[0].typ, DL_POLY);
        let mut filled = Vec::new();
        bke_displist_fill(&out, false, &mut filled);
        assert_eq!(filled[0].index.len(), 6);
        let bez = Nurb { kind: SplineKind::Bezier, resolu: 4,
            points: vec![[0.0,0.0,0.0],[1.0,1.0,0.0]],
            handles: vec![([0.0,0.0,0.0],[0.5,0.0,0.0]),([0.5,1.0,0.0],[1.0,1.0,0.0])],
            ..Default::default() };
        let mut out2 = Vec::new();
        curve_to_displist(&[bez], false, 0, false, &mut out2);
        assert_eq!(out2[0].nr, 5);
        let (mut mn, mut mx) = ([0.0; 3], [0.0; 3]);
        assert!(bke_displist_minmax(&out, &mut mn, &mut mx));
        assert_eq!(mx, [1.0, 1.0, 0.0]);
        assert!((displist_calc_taper(&[[0.0,2.0,0.0],[1.0,0.0,0.0]], 0.5) - 1.0).abs() < 1e-6);
    }
}
