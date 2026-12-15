// Legacy curve data and operations: Nurb/BezTriple/BPoint storage,
// bounds, length, knots, curve/face evaluation, bevel lists, handle
// calculation, direction switching, validation, type conversion,
// transforms and material indices.
//
// Named omissions: DNA ID lifecycle and blend file read/write,
// edit-font/edit-nurb key-index structures, depsgraph geometry
// evaluation and batch-cache callbacks, bevel-list self-intersection
// sorting, the F-curve tridiagonal handle solver, and full NURBS
// surface face generation (a basis-weighted grid is provided).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve.cc";
pub const ORIGINAL_LINES: u32 = 5552;
pub const STATUS: &str = "written-partial: DNA ID lifecycle/blend IO, edit-font/key-index, depsgraph eval/batch-cache, bevel self-intersection sorting, F-curve tridiagonal solver and full surface faces omitted; curve data, evaluation, handles, bevel lists, validation, conversion, bounds/transform/material logic implemented";

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const CU_POLY: i16 = 0;
pub const CU_BEZIER: i16 = 1;
pub const CU_NURBS: i16 = 4;
pub const CU_NURB_CYCLIC: i16 = 1;
pub const CU_NURB_ENDPOINT: i16 = 2;
pub const CU_NURB_BEZIER: i16 = 4;
pub const CU_NURB_CUSTOM: i16 = 8;
pub const CU_3D: u32 = 1 << 0;
pub const CU_FRONT: u32 = 1 << 1;
pub const CU_BACK: u32 = 1 << 2;
pub const CU_TWIST_Z_UP: i16 = 0;
pub const CU_TWIST_MINIMUM: i16 = 3;
pub const CU_TWIST_TANGENT: i16 = 4;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_AUTO_ANIM: u8 = 4;
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;
pub const FLAG_SELECT: u8 = 1;
pub const TEXSPACE_AUTO: u32 = 1;
pub const TEXSPACE_AUTO_EVALUATED: u32 = 2;

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 { [0.0; 3] } else { scale(a, 1.0 / len) }
}
fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3],
    pub h1: u8,
    pub h2: u8,
    pub f1: u8,
    pub f2: u8,
    pub f3: u8,
    pub radius: f32,
    pub tilt: f32,
    pub weight: f32,
    pub mat_nr: i16,
}

impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], h1: HD_AUTO, h2: HD_AUTO,
            f1: 0, f2: 0, f3: 0, radius: 1.0, tilt: 0.0, weight: 1.0, mat_nr: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4], // xyz + weight
    pub f1: u8,
    pub radius: f32,
    pub tilt: f32,
    pub mat_nr: i16,
}

impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0, 0.0, 0.0, 1.0], f1: 0, radius: 1.0, tilt: 0.0, mat_nr: 0 }
    }
}
impl BPoint {
    pub fn co(&self) -> Vec3 { [self.vec[0], self.vec[1], self.vec[2]] }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub curve_type: i16,
    pub flag: i16,
    pub flagu: i16,
    pub flagv: i16,
    pub pntsv: usize,
    pub resolu: i32,
    pub resolv: i32,
    pub orderu: i16,
    pub orderv: i16,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>,
    pub knotsv: Vec<f32>,
    pub mat_nr: i16,
    pub charidx: i16,
}

impl Default for Nurb {
    fn default() -> Self {
        Self {
            curve_type: CU_BEZIER, flag: 0, flagu: 0, flagv: 0, pntsv: 1,
            resolu: 12, resolv: 4, orderu: 4, orderv: 4,
            bezt: Vec::new(), bp: Vec::new(), knotsu: Vec::new(), knotsv: Vec::new(),
            mat_nr: 0, charidx: 0,
        }
    }
}

impl Nurb {
    pub fn pntsu(&self) -> usize {
        if self.curve_type == CU_BEZIER {
            self.bezt.len()
        } else {
            self.bp.len() / self.pntsv.max(1)
        }
    }
    pub fn cyclic_u(&self) -> bool { self.flagu & CU_NURB_CYCLIC != 0 }
    pub fn cyclic_v(&self) -> bool { self.flagv & CU_NURB_CYCLIC != 0 }
    pub fn point_co(&self, index: usize) -> Option<Vec3> {
        if self.curve_type == CU_BEZIER {
            self.bezt.get(index).map(|b| b.vec[1])
        } else {
            self.bp.get(index).map(BPoint::co)
        }
    }
    pub fn verts_count(&self, with_handles: bool) -> usize {
        if self.curve_type == CU_BEZIER {
            self.bezt.len() * if with_handles { 3 } else { 1 }
        } else {
            self.bp.len()
        }
    }
    pub fn project_2d(&mut self) {
        for b in &mut self.bezt {
            for v in &mut b.vec { v[2] = 0.0; }
        }
        for p in &mut self.bp { p.vec[2] = 0.0; }
    }
    /// Resize the U point arrays, preserving existing points.
    pub fn copy_resized(&self, pntsu: usize, pntsv: usize) -> Nurb {
        let mut out = self.clone();
        out.pntsv = pntsv.max(1);
        if self.curve_type == CU_BEZIER {
            out.bezt.resize(pntsu, BezTriple::default());
        } else {
            out.bp.resize(pntsu * out.pntsv, BPoint::default());
        }
        out
    }
    pub fn index_from_uv(&self, u: usize, v: usize) -> usize {
        v * self.pntsu() + u
    }
    pub fn index_to_uv(&self, index: usize) -> (usize, usize) {
        let u = self.pntsu().max(1);
        (index % u, index / u)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { CurvesLegacy, Font, Surface }

#[derive(Clone, Debug)]
pub struct Curve {
    pub name: String,
    pub ob_type: ObjectType,
    pub flag: u32,
    pub twist_mode: i16,
    pub resolu: i32,
    pub resolv: i32,
    pub offset: f32,
    pub text: String,
    pub nurbs: Vec<Nurb>,
    pub edit_nurbs: Option<Vec<Nurb>>,
    pub materials: Vec<Option<String>>,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
    pub texspace_flag: u32,
    pub active_nurb: Option<usize>,
    pub active_vert: Option<(usize, usize)>, // (nurb, point)
}

impl Curve {
    pub fn new(name: &str, ob_type: ObjectType) -> Self {
        let mut curve = Self {
            name: name.to_owned(), ob_type, flag: 0,
            twist_mode: CU_TWIST_MINIMUM, resolu: 12, resolv: 4,
            offset: 1.0, text: String::new(), nurbs: Vec::new(),
            edit_nurbs: None, materials: Vec::new(),
            texspace_location: [0.0; 3], texspace_size: [1.0; 3],
            texspace_flag: TEXSPACE_AUTO, active_nurb: None, active_vert: None,
        };
        match ob_type {
            ObjectType::Font => {
                curve.flag |= CU_FRONT | CU_BACK;
                curve.text = "Text".to_owned();
            }
            ObjectType::Surface => {
                curve.flag |= CU_3D;
                curve.resolu = 4;
                curve.resolv = 4;
            }
            ObjectType::CurvesLegacy => {}
        }
        curve
    }
    pub fn is_2d(&self) -> bool { self.flag & CU_3D == 0 }
    pub fn nurbs_get(&mut self) -> &mut Vec<Nurb> {
        match &mut self.edit_nurbs {
            Some(edit) => edit,
            None => &mut self.nurbs,
        }
    }
    pub fn nurbs_get_read(&self) -> &[Nurb] {
        self.edit_nurbs.as_deref().unwrap_or(&self.nurbs)
    }
    pub fn dimension_update(&mut self) {
        let is_2d = self.is_2d();
        for nu in self.nurbs_get() {
            if is_2d {
                nu.project_2d();
            }
            if nu.curve_type == CU_BEZIER {
                handles_calc(nu);
            }
        }
    }
    pub fn type_test(&self) -> ObjectType { self.ob_type }
}

pub fn nurb_list_index_get_co(nurbs: &[Nurb], index: usize) -> Option<Vec3> {
    let mut remaining = index;
    for nu in nurbs {
        let count = nu.verts_count(false);
        if remaining < count {
            return nu.point_co(remaining);
        }
        remaining -= count;
    }
    None
}
pub fn nurb_list_verts_count(nurbs: &[Nurb]) -> usize {
    nurbs.iter().map(|nu| nu.verts_count(true)).sum()
}
pub fn nurb_list_verts_count_without_handles(nurbs: &[Nurb]) -> usize {
    nurbs.iter().map(|nu| nu.verts_count(false)).sum()
}

pub fn nurb_minmax(nu: &Nurb, use_radius: bool) -> Option<(Vec3, Vec3)> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let mut found = false;
    let mut include = |co: Vec3, radius: f32| {
        found = true;
        let r = if use_radius { radius } else { 0.0 };
        for a in 0..3 {
            min[a] = min[a].min(co[a] - r);
            max[a] = max[a].max(co[a] + r);
        }
    };
    if nu.curve_type == CU_BEZIER {
        for b in &nu.bezt {
            for v in &b.vec { include(*v, b.radius); }
        }
    } else {
        for p in &nu.bp { include(p.co(), p.radius); }
    }
    found.then_some((min, max))
}

pub fn curve_minmax(curve: &Curve, use_radius: bool) -> Option<(Vec3, Vec3)> {
    let mut result: Option<(Vec3, Vec3)> = None;
    for nu in curve.nurbs_get_read() {
        if let Some((min, max)) = nurb_minmax(nu, use_radius) {
            result = Some(match result {
                None => (min, max),
                Some((mut lo, mut hi)) => {
                    for a in 0..3 {
                        lo[a] = lo[a].min(min[a]);
                        hi[a] = hi[a].max(max[a]);
                    }
                    (lo, hi)
                }
            });
        }
    }
    result
}

pub fn curve_center_median(curve: &Curve) -> Option<Vec3> {
    let mut sum = [0.0; 3];
    let mut count = 0usize;
    for nu in curve.nurbs_get_read() {
        for i in 0..nu.verts_count(false) {
            if let Some(co) = nu.point_co(i) {
                sum = add(sum, co);
                count += 1;
            }
        }
    }
    (count > 0).then(|| scale(sum, 1.0 / count as f32))
}

impl Curve {
    pub fn texspace_calc(&mut self) {
        if self.texspace_flag & TEXSPACE_AUTO == 0 {
            return;
        }
        let (min, max) = curve_minmax(self, true)
            .unwrap_or(([-f32::MAX; 3], [f32::MAX; 3]));
        for a in 0..3 {
            self.texspace_location[a] = (min[a] + max[a]) / 2.0;
            let mut size = (max[a] - min[a]) / 2.0;
            if size == 0.0 {
                size = 1.0;
            } else if size.abs() < 0.00001 {
                size = size.signum() * 0.00001;
            }
            self.texspace_size[a] = size;
        }
        self.texspace_flag |= TEXSPACE_AUTO_EVALUATED;
    }
    pub fn texspace_ensure(&mut self) {
        if self.texspace_flag & TEXSPACE_AUTO != 0
            && self.texspace_flag & TEXSPACE_AUTO_EVALUATED == 0 {
            self.texspace_calc();
        }
    }
}

// ---- Knots and basis ----

pub fn calc_knots(pnts: usize, order: i16, flag: i16) -> Vec<f32> {
    let order = order.max(1) as usize;
    let total = pnts + order + if flag & CU_NURB_CYCLIC != 0 { order - 1 } else { 0 };
    let mut knots = vec![0.0f32; total];
    if flag & CU_NURB_CUSTOM != 0 {
        // Custom knots are user data; default to a uniform sequence.
        for (i, k) in knots.iter_mut().enumerate() { *k = i as f32; }
        return knots;
    }
    let bezier = flag & CU_NURB_BEZIER != 0;
    let endpoint = flag & CU_NURB_ENDPOINT != 0;
    let repeat_inner = if bezier { order - 1 } else { 1 }.max(1);
    let head = if endpoint {
        order - usize::from(flag & CU_NURB_CYCLIC != 0)
    } else if bezier {
        2.min(repeat_inner)
    } else { 1 };
    let tail = if flag & CU_NURB_CYCLIC != 0 {
        2 * order - 1
    } else if endpoint { order } else { 0 };
    let offset = usize::from(endpoint && flag & CU_NURB_CYCLIC != 0);
    let mut current = 0.0f32;
    if offset == 1 {
        knots[0] = 0.0;
        current = 1.0;
    }
    let mut r = head as i32;
    let body_end = total.saturating_sub(tail);
    for slot in knots.iter_mut().take(body_end).skip(offset) {
        *slot = current;
        r -= 1;
        if r == 0 {
            current += 1.0;
            r = repeat_inner as i32;
        }
    }
    if tail > 0 && total >= tail {
        let start = total - tail;
        for i in 0..tail {
            knots[start + i] = current + (knots[i] - knots[0]);
        }
    }
    knots
}

impl Nurb {
    pub fn knot_calc_u(&mut self) {
        if self.flagu & CU_NURB_CUSTOM == 0 || self.knotsu.is_empty() {
            self.knotsu = calc_knots(self.pntsu(), self.orderu, self.flagu);
        }
    }
    pub fn knot_calc_v(&mut self) {
        if self.flagv & CU_NURB_CUSTOM == 0 || self.knotsv.is_empty() {
            self.knotsv = calc_knots(self.pntsv, self.orderv, self.flagv);
        }
    }
}

/// De Boor basis weights at `parameter`; returns (weights, start).
pub fn basis_nurb(knots: &[f32], order: usize, parameter: f32) -> (Vec<f32>, usize) {
    let degree = order.saturating_sub(1);
    // Find the knot span.
    let mut span = degree;
    while span + 1 < knots.len() && knots[span + 1] <= parameter {
        span += 1;
    }
    if span + degree >= knots.len() {
        span = knots.len().saturating_sub(degree + 1);
    }
    let mut weights = vec![0.0f32; order];
    if order == 0 || knots.is_empty() {
        return (weights, 0);
    }
    weights[0] = 1.0;
    let mut left = vec![0.0f32; order];
    let mut right = vec![0.0f32; order];
    for j in 1..=degree {
        left[j] = parameter - knots[span + 1 - j];
        right[j] = knots[span + j] - parameter;
        let mut saved = 0.0f32;
        for r in 0..j {
            let denom = right[r + 1] + left[j - r];
            let temp = if denom == 0.0 { 0.0 } else { weights[r] / denom };
            weights[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        weights[j] = saved;
    }
    (weights, span - degree)
}

fn bezier_point(p: [Vec3; 4], t: f32) -> Vec3 {
    let s = 1.0 - t;
    let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    let mut out = [0.0; 3];
    for i in 0..4 { out = add(out, scale(p[i], w[i])); }
    out
}

/// Evaluated curve points (with radius/tilt interpolated alongside).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvalPoint {
    pub co: Vec3,
    pub radius: f32,
    pub tilt: f32,
}

pub fn nurb_make_curve(nu: &Nurb, resolution: i32) -> Vec<EvalPoint> {
    let resolu = if resolution > 0 { resolution } else { nu.resolu }.max(1) as usize;
    let n = nu.pntsu();
    if n == 0 { return Vec::new(); }
    let cyclic = nu.cyclic_u();
    match nu.curve_type {
        CU_BEZIER => {
            if n == 1 {
                let b = nu.bezt[0];
                return vec![EvalPoint { co: b.vec[1], radius: b.radius, tilt: b.tilt }];
            }
            let segments = if cyclic { n } else { n - 1 };
            let mut out = Vec::with_capacity(segments * resolu + 1);
            for i in 0..segments {
                let next = (i + 1) % n;
                let (a, b) = (nu.bezt[i], nu.bezt[next]);
                let control = [a.vec[1], a.vec[2], b.vec[0], b.vec[1]];
                for s in 0..resolu {
                    let t = s as f32 / resolu as f32;
                    out.push(EvalPoint {
                        co: bezier_point(control, t),
                        radius: a.radius + (b.radius - a.radius) * t,
                        tilt: a.tilt + (b.tilt - a.tilt) * t,
                    });
                }
            }
            if !cyclic {
                let b = nu.bezt[n - 1];
                out.push(EvalPoint { co: b.vec[1], radius: b.radius, tilt: b.tilt });
            }
            out
        }
        CU_NURBS => {
            let order = nu.orderu.max(2) as usize;
            let knots = if nu.knotsu.len() >= n + order {
                nu.knotsu.clone()
            } else {
                calc_knots(n, nu.orderu, nu.flagu)
            };
            let degree = order - 1;
            let wrapped = n + if cyclic { degree } else { 0 };
            let spans: Vec<usize> = (degree..wrapped)
                .filter(|&s| knots.get(s + 1).zip(knots.get(s))
                    .is_some_and(|(b, a)| b > a))
                .collect();
            let mut out = Vec::new();
            let eval_at = |parameter: f32, span: usize| -> EvalPoint {
                // Basis for this span via de Boor on the full knots.
                let mut weights = vec![0.0f32; order];
                weights[0] = 1.0;
                let mut left = vec![0.0f32; order];
                let mut right = vec![0.0f32; order];
                for j in 1..=degree {
                    left[j] = parameter - knots[span + 1 - j];
                    right[j] = knots[span + j] - parameter;
                    let mut saved = 0.0f32;
                    for r in 0..j {
                        let denom = right[r + 1] + left[j - r];
                        let temp = if denom == 0.0 { 0.0 } else { weights[r] / denom };
                        weights[r] = saved + right[r + 1] * temp;
                        saved = left[j - r] * temp;
                    }
                    weights[j] = saved;
                }
                let start = span - degree;
                let (mut co, mut radius, mut tilt, mut wsum) =
                    ([0.0; 3], 0.0f32, 0.0f32, 0.0f32);
                for (j, &w) in weights.iter().enumerate() {
                    let p = nu.bp[(start + j) % n];
                    let weight = w * p.vec[3];
                    co = add(co, scale(p.co(), weight));
                    radius += p.radius * weight;
                    tilt += p.tilt * weight;
                    wsum += weight;
                }
                if wsum != 0.0 {
                    co = scale(co, 1.0 / wsum);
                    radius /= wsum;
                    tilt /= wsum;
                }
                EvalPoint { co, radius, tilt }
            };
            for &span in &spans {
                let step = (knots[span + 1] - knots[span]) / resolu as f32;
                for s in 0..resolu {
                    out.push(eval_at(knots[span] + s as f32 * step, span));
                }
            }
            if !cyclic {
                if let Some(&span) = spans.last() {
                    out.push(eval_at(knots[wrapped], span));
                }
            }
            if out.is_empty() {
                out = nu.bp.iter().map(|p| EvalPoint {
                    co: p.co(), radius: p.radius, tilt: p.tilt,
                }).collect();
            }
            out
        }
        _ => {
            // Poly: control points are the evaluated points.
            nu.bp.iter().take(n).map(|p| EvalPoint {
                co: p.co(), radius: p.radius, tilt: p.tilt,
            }).collect()
        }
    }
}

/// Basis-weighted surface grid (U x V), row-major.
pub fn nurb_make_faces(nu: &Nurb, resolu: usize, resolv: usize) -> Vec<Vec3> {
    let (nu_u, nu_v) = (nu.pntsu(), nu.pntsv);
    if nu_u == 0 || nu_v == 0 || nu.bp.len() < nu_u * nu_v {
        return Vec::new();
    }
    let knots_u = calc_knots(nu_u, nu.orderu, nu.flagu);
    let knots_v = calc_knots(nu_v, nu.orderv, nu.flagv);
    let (order_u, order_v) = (nu.orderu.max(2) as usize, nu.orderv.max(2) as usize);
    let range = |knots: &[f32], order: usize| {
        (knots[order - 1], knots[knots.len() - order])
    };
    let (u0, u1) = range(&knots_u, order_u);
    let (v0, v1) = range(&knots_v, order_v);
    let mut out = Vec::with_capacity(resolu * resolv);
    for iv in 0..resolv {
        let v = if resolv > 1 { v0 + (v1 - v0) * iv as f32 / (resolv - 1) as f32 } else { v0 };
        let (wv, sv) = basis_nurb(&knots_v, order_v, v);
        for iu in 0..resolu {
            let u = if resolu > 1 { u0 + (u1 - u0) * iu as f32 / (resolu - 1) as f32 } else { u0 };
            let (wu, su) = basis_nurb(&knots_u, order_u, u);
            let (mut co, mut wsum) = ([0.0; 3], 0.0f32);
            for (j, &weight_v) in wv.iter().enumerate() {
                for (i, &weight_u) in wu.iter().enumerate() {
                    let p = nu.bp[((sv + j) % nu_v) * nu_u + (su + i) % nu_u];
                    let weight = weight_u * weight_v * p.vec[3];
                    co = add(co, scale(p.co(), weight));
                    wsum += weight;
                }
            }
            out.push(if wsum != 0.0 { scale(co, 1.0 / wsum) } else { co });
        }
    }
    out
}

pub fn nurb_calc_length(nu: &Nurb, resolution: i32) -> f32 {
    let points = nurb_make_curve(nu, resolution);
    let mut total: f32 = points.windows(2)
        .map(|w| length(sub(w[1].co, w[0].co)))
        .sum();
    if nu.cyclic_u() && points.len() > 1 {
        total += length(sub(points[0].co, points[points.len() - 1].co));
    }
    total
}

// ---- Forward differences and axis sampling ----

pub fn calc_coords_axis_len(bezt_len: usize, resolu: usize, cyclic: bool,
    _axis: bool) -> usize {
    if bezt_len == 0 { return 0; }
    let segments = if cyclic { bezt_len } else { bezt_len - 1 };
    segments * resolu.max(1) + usize::from(!cyclic)
}

/// One coordinate axis of the evaluated Bezier curve.
pub fn calc_coords_axis(bezt: &[BezTriple], resolu: usize, cyclic: bool,
    axis: usize) -> Vec<f32> {
    let resolu = resolu.max(1);
    let n = bezt.len();
    if n == 0 { return Vec::new(); }
    let segments = if cyclic { n } else { n - 1 };
    let mut out = Vec::with_capacity(segments * resolu + 1);
    for i in 0..segments {
        let next = (i + 1) % n;
        let control = [bezt[i].vec[1], bezt[i].vec[2],
            bezt[next].vec[0], bezt[next].vec[1]];
        let mut segment = vec![[0.0; 3]; resolu];
        forward_diff_bezier(control, &mut segment);
        out.extend(segment.iter().map(|p| p[axis.min(2)]));
    }
    if !cyclic {
        out.push(bezt[n - 1].vec[1][axis.min(2)]);
    }
    out
}

pub fn forward_diff_bezier(control: [Vec3; 4], result: &mut [Vec3]) {
    if result.is_empty() { return; }
    let inv = 1.0 / result.len() as f32;
    let rt1 = scale(sub(control[1], control[0]), 3.0 * inv);
    let rt2 = scale(add(sub(control[0], scale(control[1], 2.0)), control[2]),
        3.0 * inv * inv);
    let rt3 = scale(add(sub(control[3], control[0]),
        scale(sub(control[1], control[2]), 3.0)), inv * inv * inv);
    let (mut q0, mut q1) = (control[0], add(add(rt1, rt2), rt3));
    let (mut q2, q3) = (add(scale(rt2, 2.0), scale(rt3, 6.0)), scale(rt3, 6.0));
    for slot in result.iter_mut() {
        *slot = q0;
        q0 = add(q0, q1);
        q1 = add(q1, q2);
        q2 = add(q2, q3);
    }
}

pub fn forward_diff_tangent_bezier(control: [Vec3; 4], result: &mut [Vec3]) {
    // Derivative control polygon is quadratic; sample it directly.
    if result.is_empty() { return; }
    let d = [
        scale(sub(control[1], control[0]), 3.0),
        scale(sub(control[2], control[1]), 3.0),
        scale(sub(control[3], control[2]), 3.0),
    ];
    let result_len = result.len();
    for (i, slot) in result.iter_mut().enumerate() {
        let t = i as f32 / result_len as f32;
        let s = 1.0 - t;
        *slot = add(add(scale(d[0], s * s), scale(d[1], 2.0 * s * t)),
            scale(d[2], t * t));
    }
}

/// Correct the middle points of a 2D Bezier segment so it does not
/// fold back over itself (used for F-curve-like segments).
pub fn correct_bezpart(v1: [f32; 2], v2: &mut [f32; 2], v3: &mut [f32; 2],
    v4: [f32; 2]) {
    let dx = v4[0] - v1[0];
    if dx == 0.0 { return; }
    // Keep handle x within the segment's x range, preserving the
    // relative position where possible.
    let (lo, hi) = if dx > 0.0 { (v1[0], v4[0]) } else { (v4[0], v1[0]) };
    for v in [&mut *v2, &mut *v3] {
        v[0] = v[0].clamp(lo, hi);
    }
    if v2[0] > v3[0] && dx > 0.0 {
        let mid = (v2[0] + v3[0]) / 2.0;
        v2[0] = mid;
        v3[0] = mid;
    }
}

// ---- Bevel lists ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevPoint {
    pub co: Vec3,
    pub tangent: Vec3,
    pub normal: Vec3,
    pub binormal: Vec3,
    pub radius: f32,
    pub tilt: f32,
    pub sin: f32,
    pub cos: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BevList {
    pub points: Vec<BevPoint>,
    pub cyclic: bool,
    pub mat_nr: i16,
    pub charidx: i16,
}

fn rotate_around_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    add(add(scale(v, cos), scale(cross(axis, v), sin)),
        scale(axis, dot(axis, v) * (1.0 - cos)))
}

fn initial_normal(tangent: Vec3, twist_mode: i16) -> Vec3 {
    if twist_mode == CU_TWIST_TANGENT {
        // Any normal perpendicular to the tangent.
        let helper = if tangent[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        normalize(cross(helper, tangent))
    } else if tangent[0].abs() + tangent[1].abs() < 1.0e-4 {
        [1.0, 0.0, 0.0]
    } else {
        normalize([tangent[1], -tangent[0], 0.0])
    }
}

/// Build a bevel list for one Nurb: evaluated points with tangents
/// and normals (Z-up, minimum-twist or tangent mode), tilt applied.
pub fn bevel_list_make(nu: &Nurb, twist_mode: i16, smooth_iter: usize) -> BevList {
    let evaluated = nurb_make_curve(nu, nu.resolu);
    let n = evaluated.len();
    let cyclic = nu.cyclic_u();
    let mut points: Vec<BevPoint> = evaluated.iter().map(|e| BevPoint {
        co: e.co, tangent: [0.0, 0.0, 1.0], normal: [1.0, 0.0, 0.0],
        binormal: [0.0, 1.0, 0.0], radius: e.radius, tilt: e.tilt,
        sin: e.tilt.sin(), cos: e.tilt.cos(),
    }).collect();
    if n == 0 {
        return BevList { points, cyclic, mat_nr: nu.mat_nr, charidx: nu.charidx };
    }
    // Tangents from neighbouring evaluated points.
    for i in 0..n {
        let prev = if i > 0 { points[i - 1].co }
            else if cyclic { points[n - 1].co } else { points[i].co };
        let next = if i + 1 < n { points[i + 1].co }
            else if cyclic { points[0].co } else { points[i].co };
        let dir = sub(next, prev);
        points[i].tangent = if length(dir) > 0.0 {
            normalize(dir)
        } else if i > 0 {
            points[i - 1].tangent
        } else {
            [0.0, 0.0, 1.0]
        };
    }
    // Normals.
    if twist_mode == CU_TWIST_MINIMUM && n > 1 {
        points[0].normal = initial_normal(points[0].tangent, CU_TWIST_Z_UP);
        for i in 1..n {
            let (prev_t, cur_t) = (points[i - 1].tangent, points[i].tangent);
            let axis = cross(prev_t, cur_t);
            points[i].normal = if length(axis) > 1.0e-9 {
                let angle = dot(prev_t, cur_t).clamp(-1.0, 1.0).acos();
                normalize(rotate_around_axis(points[i - 1].normal,
                    normalize(axis), angle))
            } else {
                points[i - 1].normal
            };
        }
        if cyclic {
            // Spread closure mismatch.
            let last_t = points[n - 1].tangent;
            let first_t = points[0].tangent;
            let axis = cross(last_t, first_t);
            let uncorrected = if length(axis) > 1.0e-9 {
                let angle = dot(last_t, first_t).clamp(-1.0, 1.0).acos();
                normalize(rotate_around_axis(points[n - 1].normal,
                    normalize(axis), angle))
            } else {
                points[n - 1].normal
            };
            let correction = dot(cross(points[0].normal, uncorrected), first_t)
                .atan2(dot(points[0].normal, uncorrected));
            let step = correction / n as f32;
            for (i, p) in points.iter_mut().enumerate() {
                p.normal = rotate_around_axis(p.normal, p.tangent, step * i as f32);
            }
        }
    } else {
        for p in &mut points {
            p.normal = initial_normal(p.tangent, twist_mode);
        }
    }
    // Smooth normals, then apply tilt and finish the frame.
    for _ in 0..smooth_iter {
        let normals: Vec<Vec3> = points.iter().map(|p| p.normal).collect();
        for i in 0..n {
            let prev = normals[if i > 0 { i - 1 } else if cyclic { n - 1 } else { i }];
            let next = normals[if i + 1 < n { i + 1 } else if cyclic { 0 } else { i }];
            let averaged = add(add(prev, scale(normals[i], 2.0)), next);
            // Re-orthogonalise against the tangent.
            let t = points[i].tangent;
            let ortho = sub(averaged, scale(t, dot(averaged, t)));
            if length(ortho) > 1.0e-9 {
                points[i].normal = normalize(ortho);
            }
        }
    }
    for p in &mut points {
        if p.tilt != 0.0 {
            p.normal = normalize(rotate_around_axis(p.normal, p.tangent, p.tilt));
        }
        p.binormal = normalize(cross(p.tangent, p.normal));
        p.normal = normalize(cross(p.binormal, p.tangent));
    }
    BevList { points, cyclic, mat_nr: nu.mat_nr, charidx: nu.charidx }
}

pub fn curve_bevel_list_make(curve: &Curve) -> Vec<BevList> {
    curve.nurbs_get_read().iter()
        .map(|nu| bevel_list_make(nu, curve.twist_mode, 0))
        .collect()
}

// ---- Handles ----

fn auto_handle(position: Vec3, prev: Vec3, next: Vec3) -> (Vec3, Vec3) {
    let prev_diff = sub(position, prev);
    let next_diff = sub(next, position);
    let mut prev_len = length(prev_diff);
    let mut next_len = length(next_diff);
    if prev_len == 0.0 { prev_len = 1.0; }
    if next_len == 0.0 { next_len = 1.0; }
    let dir = add(scale(next_diff, 1.0 / next_len), scale(prev_diff, 1.0 / prev_len));
    let len = length(dir) * 2.5614;
    if len == 0.0 {
        return (position, position);
    }
    let left_len = prev_len.min(next_len * 5.0);
    let right_len = next_len.min(prev_len * 5.0);
    (
        add(position, scale(dir, -(left_len / len))),
        add(position, scale(dir, right_len / len)),
    )
}

/// Calculate one point's handles from its type and neighbours.
pub fn handle_calc_point(bezt: &mut BezTriple, prev: Vec3, next: Vec3) {
    let position = bezt.vec[1];
    if bezt.h1 == HD_AUTO || bezt.h1 == HD_AUTO_ANIM
        || bezt.h2 == HD_AUTO || bezt.h2 == HD_AUTO_ANIM {
        let (left, right) = auto_handle(position, prev, next);
        if matches!(bezt.h1, HD_AUTO | HD_AUTO_ANIM) { bezt.vec[0] = left; }
        if matches!(bezt.h2, HD_AUTO | HD_AUTO_ANIM) { bezt.vec[2] = right; }
    }
    if bezt.h1 == HD_VECT {
        bezt.vec[0] = mix(position, prev, 1.0 / 3.0);
    }
    if bezt.h2 == HD_VECT {
        bezt.vec[2] = mix(position, next, 1.0 / 3.0);
    }
    // One aligned handle follows the other.
    let align = |other: Vec3, aligned: Vec3| -> Vec3 {
        let len = length(sub(aligned, position));
        let dir = normalize(sub(other, position));
        if dir == [0.0; 3] { aligned } else { sub(position, scale(dir, len)) }
    };
    if matches!(bezt.h1, HD_ALIGN | HD_ALIGN_DOUBLESIDE)
        && !matches!(bezt.h2, HD_ALIGN | HD_ALIGN_DOUBLESIDE) {
        bezt.vec[0] = align(bezt.vec[2], bezt.vec[0]);
    } else if !matches!(bezt.h1, HD_ALIGN | HD_ALIGN_DOUBLESIDE)
        && matches!(bezt.h2, HD_ALIGN | HD_ALIGN_DOUBLESIDE) {
        bezt.vec[2] = align(bezt.vec[0], bezt.vec[2]);
    }
}

pub fn handles_calc(nu: &mut Nurb) {
    let n = nu.bezt.len();
    if n <= 1 || nu.curve_type != CU_BEZIER { return; }
    let cyclic = nu.cyclic_u();
    let positions: Vec<Vec3> = nu.bezt.iter().map(|b| b.vec[1]).collect();
    for i in 0..n {
        let prev = if i > 0 { positions[i - 1] }
            else if cyclic { positions[n - 1] }
            else { sub(scale(positions[0], 2.0), positions[1]) };
        let next = if i + 1 < n { positions[i + 1] }
            else if cyclic { positions[0] }
            else { sub(scale(positions[n - 1], 2.0), positions[n - 2]) };
        handle_calc_point(&mut nu.bezt[i], prev, next);
    }
}

/// Which handle parts would change if recalculated (selection flags).
pub fn bezt_handle_test_calc_flag(bezt: &BezTriple) -> u8 {
    let mut flag = 0u8;
    if matches!(bezt.h1, HD_AUTO | HD_AUTO_ANIM | HD_VECT) { flag |= 1; }
    if matches!(bezt.h2, HD_AUTO | HD_AUTO_ANIM | HD_VECT) { flag |= 2; }
    flag
}

pub fn handles_autocalc(nu: &mut Nurb, flag: u8) {
    for b in &mut nu.bezt {
        if b.f2 & flag != 0 {
            if b.h1 == HD_FREE { b.h1 = HD_AUTO; }
            if b.h2 == HD_FREE { b.h2 = HD_AUTO; }
        }
    }
    handles_calc(nu);
}

pub fn handles_set(nu: &mut Nurb, handle_type: u8, only_selected: bool) {
    for b in &mut nu.bezt {
        if !only_selected || b.f2 & FLAG_SELECT != 0 {
            b.h1 = handle_type;
            b.h2 = handle_type;
        }
    }
    handles_calc(nu);
}

pub fn nurb_list_flag_set(nurbs: &mut [Nurb], flag: u8, set: bool) {
    for nu in nurbs {
        for b in &mut nu.bezt {
            if set { b.f2 |= flag; } else { b.f2 &= !flag; }
        }
        for p in &mut nu.bp {
            if set { p.f1 |= flag; } else { p.f1 &= !flag; }
        }
    }
}

// ---- Direction switch ----

pub fn nurb_direction_switch(nu: &mut Nurb) {
    if nu.curve_type == CU_BEZIER {
        nu.bezt.reverse();
        for b in &mut nu.bezt {
            b.vec.swap(0, 2);
            std::mem::swap(&mut b.h1, &mut b.h2);
            std::mem::swap(&mut b.f1, &mut b.f3);
        }
    } else if nu.pntsv <= 1 {
        nu.bp.reverse();
    } else {
        // Surface: reverse U within each V row.
        let (u, v) = (nu.pntsu(), nu.pntsv);
        for row in 0..v {
            nu.bp[row * u..(row + 1) * u].reverse();
        }
    }
    if !nu.knotsu.is_empty() {
        let max = *nu.knotsu.last().unwrap_or(&0.0);
        nu.knotsu = nu.knotsu.iter().rev().map(|k| max - k).collect();
    }
}

// ---- Vertex coordinates ----

pub fn nurbs_vert_coords_get(nurbs: &[Nurb]) -> Vec<Vec3> {
    let mut out = Vec::new();
    for nu in nurbs {
        for i in 0..nu.verts_count(false) {
            if let Some(co) = nu.point_co(i) {
                out.push(co);
            }
        }
    }
    out
}

pub fn nurbs_vert_coords_apply(nurbs: &mut [Nurb], coords: &[Vec3],
    matrix: Option<&Mat4>) {
    let mut index = 0usize;
    for nu in nurbs.iter_mut() {
        if nu.curve_type == CU_BEZIER {
            for b in &mut nu.bezt {
                if let Some(&co) = coords.get(index) {
                    let delta = sub(co, b.vec[1]);
                    b.vec[1] = co;
                    b.vec[0] = add(b.vec[0], delta);
                    b.vec[2] = add(b.vec[2], delta);
                }
                index += 1;
            }
        } else {
            for p in &mut nu.bp {
                if let Some(&co) = coords.get(index) {
                    p.vec[0] = co[0];
                    p.vec[1] = co[1];
                    p.vec[2] = co[2];
                }
                index += 1;
            }
        }
    }
    if let Some(m) = matrix {
        transform_nurbs(nurbs, m);
    }
}

pub fn transform_nurbs(nurbs: &mut [Nurb], m: &Mat4) {
    let apply = |v: Vec3| -> Vec3 {
        let mut out = [0.0; 3];
        for i in 0..3 {
            out[i] = m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2] + m[i][3];
        }
        out
    };
    for nu in nurbs {
        for b in &mut nu.bezt {
            for v in &mut b.vec { *v = apply(*v); }
        }
        for p in &mut nu.bp {
            let co = apply(p.co());
            p.vec[0] = co[0];
            p.vec[1] = co[1];
            p.vec[2] = co[2];
        }
    }
}

impl Curve {
    pub fn transform(&mut self, m: &Mat4) {
        transform_nurbs(self.nurbs_get(), m);
    }
    pub fn translate(&mut self, offset: Vec3) {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        m[0][3] = offset[0];
        m[1][3] = offset[1];
        m[2][3] = offset[2];
        self.transform(&m);
    }
}

// ---- Validation ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbsValidation {
    Valid,
    AtLeastTwoPointsRequired,
    MorePointsThanOrderRequired,
    MorePointsForBezierRequired(usize),
    MoreRowsForBezierRequired(usize),
}

pub fn nurb_check_valid(pnts: usize, order: i16, flag: i16, curve_type: i16,
    is_surf: bool) -> NurbsValidation {
    if pnts <= 1 {
        return NurbsValidation::AtLeastTwoPointsRequired;
    }
    if curve_type == CU_NURBS {
        if (pnts as i16) < order {
            return NurbsValidation::MorePointsThanOrderRequired;
        }
        if flag & CU_NURB_BEZIER != 0 {
            let mut needed = 0usize;
            if flag & CU_NURB_CYCLIC != 0 {
                let remainder = pnts % (order as usize - 1);
                if remainder > 0 {
                    needed = order as usize - 1 - remainder;
                }
            } else if flag & CU_NURB_ENDPOINT == 0 && (pnts as i16) <= order {
                needed = order as usize + 1 - pnts;
            }
            if needed > 0 {
                return if is_surf {
                    NurbsValidation::MoreRowsForBezierRequired(needed)
                } else {
                    NurbsValidation::MorePointsForBezierRequired(needed)
                };
            }
        }
    }
    NurbsValidation::Valid
}

pub fn nurb_valid_message(pnts: usize, order: i16, flag: i16, curve_type: i16,
    is_surf: bool, dir: usize) -> Option<String> {
    match nurb_check_valid(pnts, order, flag, curve_type, is_surf) {
        NurbsValidation::Valid => None,
        NurbsValidation::AtLeastTwoPointsRequired => {
            // Curves have pntsv == 1, which is fine in V.
            if dir == 1 { None } else { Some("At least two points required".to_owned()) }
        }
        NurbsValidation::MorePointsThanOrderRequired => {
            Some("Must have more control points than Order".to_owned())
        }
        NurbsValidation::MoreRowsForBezierRequired(n) => {
            Some(format!("{n} more {} row(s) needed for Bézier",
                if dir == 0 { "U" } else { "V" }))
        }
        NurbsValidation::MorePointsForBezierRequired(n) => {
            Some(format!("{n} more point(s) needed for Bézier"))
        }
    }
}

impl Nurb {
    pub fn check_valid_u(&self) -> bool {
        nurb_check_valid(self.pntsu(), self.orderu, self.flagu,
            self.curve_type, self.pntsv > 1) == NurbsValidation::Valid
    }
    pub fn check_valid_v(&self) -> bool {
        nurb_check_valid(self.pntsv, self.orderv, self.flagv,
            self.curve_type, self.pntsv > 1) == NurbsValidation::Valid
    }
    pub fn check_valid_uv(&self) -> bool {
        self.check_valid_u() && (self.pntsv <= 1 || self.check_valid_v())
    }
    pub fn order_clamp_u(&mut self) -> bool {
        if (self.pntsu() as i16) < self.orderu {
            self.orderu = 2.max(self.pntsu() as i16);
            true
        } else { false }
    }
    pub fn order_clamp_v(&mut self) -> bool {
        if (self.pntsv as i16) < self.orderv {
            self.orderv = 2.max(self.pntsv as i16);
            true
        } else { false }
    }
}

/// Convert between poly/bezier/nurbs, preserving point positions,
/// radius, tilt and (for bezier) handles when `use_handles`.
pub fn nurb_type_convert(nu: &mut Nurb, new_type: i16, use_handles: bool)
    -> Result<(), &'static str> {
    if nu.curve_type == new_type {
        return Ok(());
    }
    if nu.pntsv > 1 && new_type == CU_BEZIER {
        return Err("Cannot convert surface to Bezier");
    }
    // Collect common point data first.
    struct PointData { co: Vec3, radius: f32, tilt: f32, weight: f32,
        handle_left: Vec3, handle_right: Vec3 }
    let points: Vec<PointData> = if nu.curve_type == CU_BEZIER {
        nu.bezt.iter().map(|b| PointData {
            co: b.vec[1], radius: b.radius, tilt: b.tilt, weight: b.weight,
            handle_left: b.vec[0], handle_right: b.vec[2],
        }).collect()
    } else {
        nu.bp.iter().map(|p| PointData {
            co: p.co(), radius: p.radius, tilt: p.tilt, weight: p.vec[3],
            handle_left: p.co(), handle_right: p.co(),
        }).collect()
    };
    match new_type {
        CU_BEZIER => {
            nu.bezt = points.iter().map(|p| BezTriple {
                vec: [p.handle_left, p.co, p.handle_right],
                radius: p.radius, tilt: p.tilt, weight: p.weight,
                ..Default::default()
            }).collect();
            nu.bp = Vec::new();
            nu.curve_type = CU_BEZIER;
            if !use_handles {
                handles_calc(nu);
            }
        }
        CU_POLY | CU_NURBS => {
            nu.bp = points.iter().map(|p| BPoint {
                vec: [p.co[0], p.co[1], p.co[2], p.weight],
                radius: p.radius, tilt: p.tilt, ..Default::default()
            }).collect();
            nu.bezt = Vec::new();
            nu.curve_type = new_type;
            if new_type == CU_NURBS {
                nu.orderu = nu.orderu.clamp(2, 6);
                nu.knot_calc_u();
            }
        }
        _ => return Err("Unknown curve type"),
    }
    Ok(())
}

// ---- Active element and materials ----

impl Curve {
    pub fn nurb_active_set(&mut self, index: Option<usize>) {
        self.active_nurb = index.filter(|&i| i < self.nurbs_get_read().len());
    }
    pub fn nurb_active_get(&self) -> Option<usize> { self.active_nurb }
    pub fn vert_active_set(&mut self, nurb: usize, vert: usize) {
        self.active_nurb = Some(nurb);
        self.active_vert = Some((nurb, vert));
    }
    pub fn vert_active_get(&self) -> Option<(usize, usize)> { self.active_vert }
    pub fn vert_active_validate(&mut self) {
        if let Some((nurb, vert)) = self.active_vert {
            let valid = self.nurbs_get_read().get(nurb)
                .is_some_and(|nu| vert < nu.verts_count(false));
            if !valid {
                self.active_vert = None;
            }
        }
        if let Some(nurb) = self.active_nurb {
            if nurb >= self.nurbs_get_read().len() {
                self.active_nurb = None;
            }
        }
    }

    pub fn material_index_max(&self) -> Option<usize> {
        self.nurbs_get_read().iter().map(|nu| nu.mat_nr.max(0) as usize).max()
    }
    pub fn material_index_used(&self, index: usize) -> bool {
        self.nurbs_get_read().iter().any(|nu| nu.mat_nr as usize == index)
            || self.nurbs_get_read().iter().any(|nu| {
                nu.bezt.iter().any(|b| b.mat_nr as usize == index)
                    || nu.bp.iter().any(|p| p.mat_nr as usize == index)
            })
    }
    pub fn material_index_remove(&mut self, index: usize) {
        if index < self.materials.len() {
            self.materials.remove(index);
        }
        for nu in self.nurbs_get() {
            let adjust = |mat_nr: &mut i16| {
                if *mat_nr as usize == index {
                    *mat_nr = 0;
                } else if *mat_nr as usize > index {
                    *mat_nr -= 1;
                }
            };
            adjust(&mut nu.mat_nr);
            for b in &mut nu.bezt { adjust(&mut b.mat_nr); }
            for p in &mut nu.bp { adjust(&mut p.mat_nr); }
        }
    }
    pub fn material_index_clear(&mut self) {
        for nu in self.nurbs_get() {
            nu.mat_nr = 0;
            for b in &mut nu.bezt { b.mat_nr = 0; }
            for p in &mut nu.bp { p.mat_nr = 0; }
        }
    }
    pub fn material_index_validate(&mut self) -> bool {
        let count = self.materials.len().max(1);
        let mut changed = false;
        for nu in self.nurbs_get() {
            let clamp = |mat_nr: &mut i16, changed: &mut bool| {
                if *mat_nr < 0 || *mat_nr as usize >= count {
                    *mat_nr = 0;
                    *changed = true;
                }
            };
            clamp(&mut nu.mat_nr, &mut changed);
            for b in &mut nu.bezt { clamp(&mut b.mat_nr, &mut changed); }
            for p in &mut nu.bp { clamp(&mut p.mat_nr, &mut changed); }
        }
        changed
    }
    pub fn material_remap(&mut self, remap: &[usize]) {
        for nu in self.nurbs_get() {
            let apply = |mat_nr: &mut i16| {
                if let Some(&new) = remap.get((*mat_nr).max(0) as usize) {
                    *mat_nr = new as i16;
                }
            };
            apply(&mut nu.mat_nr);
            for b in &mut nu.bezt { apply(&mut b.mat_nr); }
            for p in &mut nu.bp { apply(&mut p.mat_nr); }
        }
    }
    pub fn smooth_flag_set(&mut self, use_smooth: bool) {
        for nu in self.nurbs_get() {
            if use_smooth { nu.flag |= 1; } else { nu.flag &= !1; }
        }
    }
}

/// Rectangle of a text box (x, y, width, height in curve space).
pub fn rect_from_textbox(textbox: [f32; 4]) -> [f32; 4] {
    [textbox[0], textbox[1], textbox[0] + textbox[2], textbox[1] + textbox[3]]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bezier_nurb() -> Nurb {
        let mut nu = Nurb { curve_type: CU_BEZIER, resolu: 4, ..Default::default() };
        nu.bezt = vec![
            BezTriple { vec: [[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
                ..Default::default() },
            BezTriple { vec: [[2.0, 1.0, 0.0], [3.0, 0.0, 0.0], [4.0, 0.0, 0.0]],
                ..Default::default() },
        ];
        nu
    }
    #[test]
    fn evaluation_and_length() {
        let nu = bezier_nurb();
        let points = nurb_make_curve(&nu, 4);
        assert_eq!(points.len(), 5);
        assert_eq!(points[0].co, [0.0, 0.0, 0.0]);
        assert_eq!(points[4].co, [3.0, 0.0, 0.0]);
        assert!(nurb_calc_length(&nu, 16) > 3.0);
        assert_eq!(calc_coords_axis_len(2, 4, false, true), 5);
        assert_eq!(calc_coords_axis(&nu.bezt, 4, false, 0).len(), 5);
    }
    #[test]
    fn handles_and_direction() {
        let mut nu = bezier_nurb();
        handles_calc(&mut nu);
        // Auto handles exist on both sides.
        assert!(nu.bezt[0].vec[2] != nu.bezt[0].vec[1]);
        let first = nu.bezt[0].vec[1];
        nurb_direction_switch(&mut nu);
        assert_eq!(nu.bezt[1].vec[1], first);
        assert_eq!(nu.bezt[0].vec[1], [3.0, 0.0, 0.0]);
    }
    #[test]
    fn validation_and_conversion() {
        assert_eq!(nurb_check_valid(1, 4, 0, CU_NURBS, false),
            NurbsValidation::AtLeastTwoPointsRequired);
        assert_eq!(nurb_check_valid(3, 4, 0, CU_NURBS, false),
            NurbsValidation::MorePointsThanOrderRequired);
        assert!(nurb_valid_message(4, 4, CU_NURB_ENDPOINT, CU_NURBS, false, 0).is_none());
        let mut nu = bezier_nurb();
        nurb_type_convert(&mut nu, CU_POLY, false).expect("convert");
        assert_eq!(nu.bp.len(), 2);
        assert_eq!(nu.bp[1].co(), [3.0, 0.0, 0.0]);
        nurb_type_convert(&mut nu, CU_BEZIER, false).expect("back");
        assert_eq!(nu.bezt.len(), 2);
    }
    #[test]
    fn curve_bounds_materials_bevel() {
        let mut curve = Curve::new("Curve", ObjectType::CurvesLegacy);
        curve.nurbs.push(bezier_nurb());
        curve.materials = vec![Some("A".to_owned()), Some("B".to_owned())];
        curve.nurbs[0].mat_nr = 1;
        let (min, max) = curve_minmax(&curve, false).expect("bounds");
        assert_eq!(min[0], -1.0);
        assert_eq!(max[0], 4.0);
        assert!(curve.material_index_used(1));
        curve.material_index_remove(0);
        assert_eq!(curve.nurbs[0].mat_nr, 0);
        let bevel = curve_bevel_list_make(&curve);
        assert_eq!(bevel.len(), 1);
        assert_eq!(bevel[0].points.len(), 5);
        for p in &bevel[0].points {
            assert!(dot(p.tangent, p.normal).abs() < 1e-5);
        }
        curve.translate([10.0, 0.0, 0.0]);
        assert_eq!(curve.nurbs[0].bezt[0].vec[1][0], 10.0);
    }
    #[test]
    fn nurbs_curve_and_knots() {
        let mut nu = Nurb { curve_type: CU_NURBS, orderu: 4,
            flagu: CU_NURB_ENDPOINT, resolu: 4, ..Default::default() };
        nu.bp = (0..4).map(|i| BPoint {
            vec: [i as f32, (i % 2) as f32, 0.0, 1.0], ..Default::default()
        }).collect();
        nu.knot_calc_u();
        assert_eq!(nu.knotsu, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        let points = nurb_make_curve(&nu, 4);
        assert_eq!(points.len(), 5);
        assert_eq!(points[0].co, [0.0, 0.0, 0.0]);
        assert_eq!(points[4].co, [3.0, 1.0, 0.0]);
        assert!(nu.check_valid_u());
    }
}
