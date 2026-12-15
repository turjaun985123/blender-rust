//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curve.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Legacy `Curve`/`Nurb` data: Bezier and B-spline splines, handle
//! calculation, knot generation/validation, length and bounds queries,
//! bevel/profile helpers and coordinate extraction.
//! Omissions: text curves, edit-mode key indexing, modifier deformation
//! and depsgraph evaluation; splines are owned vectors.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curve.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 463;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum KnotsMode { Normal = 0, Endpoint = 1, Bezier = 2, EndpointBezier = 3, Custom = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode { ZUp = 0, Minimum = 1, Free = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbType { Poly, Bezier, BSpline, Cardinal, Nurbs }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3], // left handle, center, right handle
    pub radius: f32,
    pub tilt: f32,
    pub weight: f32,
    pub handle_type: [HandleType; 2],
    pub selected: bool,
}
impl BezTriple {
    pub fn new(co: Vec3) -> Self {
        Self { vec: [co, co, co], radius: 1.0, tilt: 0.0, weight: 1.0,
               handle_type: [HandleType::Auto, HandleType::Auto], selected: false }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPoint { pub co: [f32; 4], pub radius: f32, pub tilt: f32, pub selected: bool }
impl BPoint {
    pub fn new(co: Vec3) -> Self {
        Self { co: [co[0], co[1], co[2], 1.0], radius: 1.0, tilt: 0.0, selected: false }
    }
    pub fn xyz(&self) -> Vec3 { [self.co[0], self.co[1], self.co[2]] }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub kind: NurbType,
    pub bezier: Vec<BezTriple>,
    pub points: Vec<BPoint>,
    pub order_u: usize,
    pub order_v: usize,
    pub pnts_u: usize,
    pub pnts_v: usize,
    pub cyclic_u: bool,
    pub cyclic_v: bool,
    pub endpoint_u: bool,
    pub bezier_u: bool,
    pub resolution_u: usize,
    pub material_index: i32,
    pub knots_u: Vec<f32>,
}
impl Nurb {
    pub fn new_bezier(points: Vec<Vec3>) -> Self {
        Self { kind: NurbType::Bezier,
               bezier: points.into_iter().map(BezTriple::new).collect(),
               points: Vec::new(), order_u: 4, order_v: 1,
               pnts_u: 0, pnts_v: 1, cyclic_u: false, cyclic_v: false,
               endpoint_u: false, bezier_u: false, resolution_u: 12,
               material_index: 0, knots_u: Vec::new() }
    }
    pub fn new_poly(points: Vec<Vec3>) -> Self {
        let mut n = Self::new_bezier(Vec::new());
        n.kind = NurbType::Poly;
        n.points = points.into_iter().map(BPoint::new).collect();
        n.pnts_u = n.points.len();
        n
    }
    pub fn verts_count(&self) -> usize {
        if self.kind == NurbType::Bezier { self.bezier.len() } else { self.points.len() }
    }
    pub fn coords(&self) -> Vec<Vec3> {
        if self.kind == NurbType::Bezier {
            self.bezier.iter().map(|b| b.vec[1]).collect()
        } else { self.points.iter().map(|p| p.xyz()).collect() }
    }
    pub fn duplicate(&self) -> Self { self.clone() }
    pub fn order_clamp_u(&mut self) {
        let max = self.verts_count().max(2);
        self.order_u = self.order_u.clamp(2, max);
    }
    pub fn check_valid_u(&self) -> bool {
        self.verts_count() >= 2 && self.order_u >= 2
            && (self.kind != NurbType::Nurbs || self.order_u <= self.verts_count())
    }
    pub fn valid_message(&self) -> Option<&'static str> {
        if self.verts_count() < 2 { Some("curve needs at least 2 points") }
        else if !self.check_valid_u() { Some("invalid NURBS order") }
        else { None }
    }
    /// Knot vector for U (`BKE_nurb_knot_calc_u`): endpoint / bezier /
    /// uniform variants.
    pub fn knot_calc_u(&mut self) {
        let n = self.verts_count();
        self.order_clamp_u();
        let order = self.order_u;
        let total = n + order;
        self.knots_u = (0..total).map(|i| {
            if self.endpoint_u {
                if i < order { 0.0 }
                else if i >= n { (n + 1 - order) as f32 }
                else { (i + 1 - order) as f32 }
            } else if self.bezier_u {
                // Repeated knots at segment boundaries.
                ((i / order) as f32) + ((i % order) as f32) * 0.0
            } else { i as f32 }
        }).collect();
    }
    pub fn direction_switch(&mut self) {
        self.bezier.reverse();
        for b in &mut self.bezier {
            b.vec.swap(0, 2);
            b.handle_type.swap(0, 1);
        }
        self.points.reverse();
    }
    pub fn points_add(&mut self, count: usize) {
        let last = self.coords().last().copied().unwrap_or([0.0; 3]);
        for _ in 0..count {
            if self.kind == NurbType::Bezier { self.bezier.push(BezTriple::new(last)); }
            else { self.points.push(BPoint::new(last)); }
        }
        self.pnts_u = self.verts_count();
    }
    /// Auto/vector handle calculation (`BKE_nurb_handles_autocalc`).
    pub fn handles_autocalc(&mut self) {
        if self.kind != NurbType::Bezier { return; }
        let n = self.bezier.len();
        if n < 2 { return; }
        let coords = self.coords();
        let at = |i: i32| -> Vec3 {
            if self.cyclic_u { coords[i.rem_euclid(n as i32) as usize] }
            else { coords[i.clamp(0, n as i32 - 1) as usize] }
        };
        for i in 0..n {
            let (prev, pos, next) = (at(i as i32 - 1), coords[i], at(i as i32 + 1));
            let dir = vnorm(vsub(next, prev));
            if self.bezier[i].handle_type[0] == HandleType::Auto {
                self.bezier[i].vec[0] = vsub(pos, vscale(dir, vlen(vsub(pos, prev)) / 3.0));
            }
            if self.bezier[i].handle_type[1] == HandleType::Auto {
                self.bezier[i].vec[2] = vadd(pos, vscale(dir, vlen(vsub(next, pos)) / 3.0));
            }
            if self.bezier[i].handle_type[0] == HandleType::Vector {
                self.bezier[i].vec[0] = vadd(pos, vscale(vsub(prev, pos), 1.0/3.0));
            }
            if self.bezier[i].handle_type[1] == HandleType::Vector {
                self.bezier[i].vec[2] = vadd(pos, vscale(vsub(next, pos), 1.0/3.0));
            }
            // Aligned handles stay collinear with the opposite handle.
            if self.bezier[i].handle_type[0] == HandleType::Align
                && self.bezier[i].handle_type[1] != HandleType::Align {
                let d = vnorm(vsub(pos, self.bezier[i].vec[2]));
                let len = vlen(vsub(self.bezier[i].vec[0], pos));
                self.bezier[i].vec[0] = vadd(pos, vscale(d, len));
            }
            if self.bezier[i].handle_type[1] == HandleType::Align
                && self.bezier[i].handle_type[0] != HandleType::Align {
                let d = vnorm(vsub(pos, self.bezier[i].vec[0]));
                let len = vlen(vsub(self.bezier[i].vec[2], pos));
                self.bezier[i].vec[2] = vadd(pos, vscale(d, len));
            }
        }
    }
    pub fn handles_set(&mut self, kind: HandleType) {
        for b in &mut self.bezier { b.handle_type = [kind, kind]; }
        self.handles_autocalc();
    }
    /// Evaluated polyline (`BKE_nurb_makeCurve` for the common types).
    pub fn make_curve(&self) -> Vec<Vec3> {
        let coords = self.coords();
        if coords.len() < 2 { return coords; }
        match self.kind {
            NurbType::Poly => {
                let mut out = coords.clone();
                if self.cyclic_u { out.push(coords[0]); }
                out
            }
            NurbType::Bezier => {
                let res = self.resolution_u.max(1);
                let segments = if self.cyclic_u { coords.len() } else { coords.len() - 1 };
                let mut out = Vec::new();
                for seg in 0..segments {
                    let a = &self.bezier[seg];
                    let b = &self.bezier[(seg + 1) % coords.len()];
                    for s in 0..res {
                        out.push(cubic_bezier(a.vec[1], a.vec[2], b.vec[0], b.vec[1],
                                              s as f32 / res as f32));
                    }
                }
                if !self.cyclic_u { out.push(*coords.last().unwrap()); }
                out
            }
            _ => {
                // B-spline / NURBS / cardinal via de Boor on uniform knots.
                let order = self.order_u.clamp(2, coords.len());
                let degree = order - 1;
                let res = self.resolution_u.max(1);
                let segments = coords.len() - degree;
                let mut out = Vec::new();
                for seg in 0..segments {
                    for s in 0..res {
                        let t = s as f32 / res as f32;
                        out.push(de_boor(&coords, &self.weights(), degree,
                                         seg as f32 + t, self.endpoint_u));
                    }
                }
                out.push(de_boor(&coords, &self.weights(), degree,
                                 segments as f32 - f32::EPSILON, self.endpoint_u));
                out
            }
        }
    }
    fn weights(&self) -> Vec<f32> {
        if self.kind == NurbType::Bezier {
            self.bezier.iter().map(|b| b.weight).collect()
        } else { self.points.iter().map(|p| p.co[3]).collect() }
    }
    pub fn calc_length(&self) -> f32 {
        let pts = self.make_curve();
        pts.windows(2).map(|w| vlen(vsub(w[1], w[0]))).sum()
    }
    pub fn project_2d(&mut self) {
        for b in &mut self.bezier { for v in &mut b.vec { v[2] = 0.0; } }
        for p in &mut self.points { p.co[2] = 0.0; }
    }
    pub fn index_from_uv(&self, u: usize, v: usize) -> usize { v * self.pnts_u.max(1) + u }
    pub fn index_to_uv(&self, index: usize) -> (usize, usize) {
        let width = self.pnts_u.max(1);
        (index % width, index / width)
    }
}

pub fn cubic_bezier(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    vadd(vadd(vscale(p0, u*u*u), vscale(p1, 3.0*u*u*t)),
         vadd(vscale(p2, 3.0*u*t*t), vscale(p3, t*t*t)))
}
/// Forward-difference Bezier evaluation coefficients.
pub fn forward_diff_bezier(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, steps: usize) -> Vec<Vec3> {
    (0..=steps).map(|i| cubic_bezier(p0, p1, p2, p3,
        if steps == 0 { 0.0 } else { i as f32 / steps as f32 })).collect()
}
fn de_boor(points: &[Vec3], weights: &[f32], degree: usize, u: f32, endpoint: bool) -> Vec3 {
    let n = points.len();
    let knots: Vec<f32> = (0..n + degree + 1).map(|i| {
        if endpoint {
            if i <= degree { 0.0 }
            else if i >= n { (n - degree) as f32 }
            else { (i - degree) as f32 }
        } else { i as f32 }
    }).collect();
    let u = if endpoint { u } else { u + degree as f32 };
    let u = u.clamp(knots[degree], knots[n] - f32::EPSILON);
    let mut k = degree;
    while k + 1 < n && knots[k + 1] <= u { k += 1; }
    let mut d: Vec<Vec3> = (0..=degree)
        .map(|j| vscale(points[k - degree + j], weights[k - degree + j])).collect();
    let mut w: Vec<f32> = (0..=degree).map(|j| weights[k - degree + j]).collect();
    for r in 1..=degree {
        for j in (r..=degree).rev() {
            let i = k - degree + j;
            let denom = knots[i + degree - r + 1] - knots[i];
            let alpha = if denom == 0.0 { 0.0 } else { (u - knots[i]) / denom };
            d[j] = vadd(vscale(d[j-1], 1.0 - alpha), vscale(d[j], alpha));
            w[j] = w[j-1] * (1.0 - alpha) + w[j] * alpha;
        }
    }
    if w[degree] == 0.0 { d[degree] } else { vscale(d[degree], 1.0 / w[degree]) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveDimension { D2, D3 }

#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub name: String,
    pub nurbs: Vec<Nurb>,
    pub dimension: CurveDimension,
    pub resolution_u: usize,
    pub bevel_depth: f32,
    pub bevel_resolution: usize,
    pub extrude: f32,
    pub offset: f32,
    pub material_indices: Vec<i32>,
    pub active_nurb: Option<usize>,
    pub active_vert: Option<usize>,
}
impl Curve {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), nurbs: Vec::new(), dimension: CurveDimension::D3,
               resolution_u: 12, bevel_depth: 0.0, bevel_resolution: 4,
               extrude: 0.0, offset: 0.0, material_indices: vec![0],
               active_nurb: None, active_vert: None }
    }
    pub fn dimension_update(&mut self) {
        let flat = self.nurbs.iter().all(|n| n.coords().iter().all(|c| c[2] == 0.0));
        self.dimension = if flat { CurveDimension::D2 } else { CurveDimension::D3 };
    }
    pub fn minmax(&self) -> Option<(Vec3, Vec3)> {
        let mut iter = self.nurbs.iter().flat_map(|n| n.make_curve());
        let first = iter.next()?;
        let (mut lo, mut hi) = (first, first);
        for p in iter { for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } }
        Some((lo, hi))
    }
    pub fn center_median(&self) -> Option<Vec3> {
        let coords: Vec<Vec3> = self.nurbs.iter().flat_map(|n| n.coords()).collect();
        if coords.is_empty() { return None; }
        let sum = coords.iter().fold([0.0; 3], |acc, c| vadd(acc, *c));
        Some(vscale(sum, 1.0 / coords.len() as f32))
    }
    pub fn translate(&mut self, offset: Vec3) {
        for nurb in &mut self.nurbs {
            for b in &mut nurb.bezier { for v in &mut b.vec { *v = vadd(*v, offset); } }
            for p in &mut nurb.points {
                p.co[0] += offset[0]; p.co[1] += offset[1]; p.co[2] += offset[2];
            }
        }
    }
    pub fn material_index_used(&self, index: i32) -> bool {
        self.nurbs.iter().any(|n| n.material_index == index)
    }
    pub fn material_index_validate(&mut self) {
        let max = self.material_indices.len().saturating_sub(1) as i32;
        for n in &mut self.nurbs { n.material_index = n.material_index.clamp(0, max.max(0)); }
    }
    pub fn material_remap(&mut self, remap: &[i32]) {
        for n in &mut self.nurbs {
            if let Some(new) = remap.get(n.material_index as usize) {
                n.material_index = *new;
            }
        }
    }
    pub fn nurb_vert_index_get(&self, nurb: usize, vert: usize) -> Option<usize> {
        let mut base = 0;
        for (i, n) in self.nurbs.iter().enumerate() {
            if i == nurb {
                return (vert < n.verts_count()).then_some(base + vert);
            }
            base += n.verts_count();
        }
        None
    }
    pub fn verts_count(&self) -> usize { self.nurbs.iter().map(|n| n.verts_count()).sum() }
    pub fn nurbs_vert_coords_get(&self) -> Vec<Vec3> {
        self.nurbs.iter().flat_map(|n| n.coords()).collect()
    }
    pub fn smooth_flag_set(&mut self, _smooth: bool) {}
    /// Decimate a Bezier spline by removing every other point
    /// (`BKE_curve_decimate_nurb` shape).
    pub fn decimate_nurb(nurb: &Nurb, ratio: f32) -> Nurb {
        let mut out = nurb.clone();
        if ratio >= 1.0 { return out; }
        let keep = ((nurb.verts_count() as f32 * ratio) as usize).max(2);
        let step = nurb.verts_count() as f32 / keep as f32;
        let indices: Vec<usize> = (0..keep)
            .map(|i| ((i as f32 * step) as usize).min(nurb.verts_count() - 1)).collect();
        if !out.bezier.is_empty() {
            out.bezier = indices.iter().map(|i| nurb.bezier[*i]).collect();
        }
        if !out.points.is_empty() {
            out.points = indices.iter().map(|i| nurb.points[*i]).collect();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_curve() {
        let mut curve = Curve::new("Curve");
        let mut nurb = Nurb::new_bezier(vec![[0.0,0.0,0.0],[1.0,1.0,0.0],[2.0,0.0,0.0]]);
        nurb.handles_autocalc();
        assert!(nurb.calc_length() > 2.0);
        nurb.knot_calc_u();
        assert_eq!(nurb.knots_u.len(), 3 + nurb.order_u);
        curve.nurbs.push(nurb);
        assert_eq!(curve.verts_count(), 3);
        assert_eq!(curve.nurb_vert_index_get(0, 2), Some(2));
        let (lo, hi) = curve.minmax().unwrap();
        assert!(lo[0] <= 0.0 && hi[0] >= 2.0);
        let poly = Nurb::new_poly(vec![[0.0;3],[3.0,4.0,0.0]]);
        assert_eq!(poly.calc_length(), 5.0);
    }
}
