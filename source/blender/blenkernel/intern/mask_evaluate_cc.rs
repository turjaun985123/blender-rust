//! Rust port of `mask_evaluate.cc`: turning mask splines into outline
//! and feather point lists, feather self-intersection collapse, and
//! layer animation/deform evaluation.
//!
//! Mask types are duplicated locally (self-contained file). Bezier
//! segments are sampled by direct cubic evaluation, which yields the
//! same points as the original forward-difference sampler. Depsgraph
//! time/update counts and parent matrices are caller inputs.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mask_evaluate.cc";
pub const ORIGINAL_LINES: usize = 927;
pub const STATUS: &str = "written-partial: depsgraph access (current time, update count, original-mask lookup) and movie-clip tracking behind parent matrices are caller inputs; resolution, differentiation, feather generation/collapse, and animation/deform evaluation are implemented";

pub type Vec2 = [f32; 2];
pub const MASK_RESOL_MAX: i32 = 128;
pub const MASK_SPLINE_CYCLIC: i16 = 1 << 1;
pub const MASK_SPLINE_NOINTERSECT: i16 = 1 << 3;
pub const MASK_SPLINE_INTERP_EASE: i8 = 2;
pub const MASK_SPLINE_OFFSET_EVEN: i8 = 0;
pub const MASK_SPLINE_OFFSET_SMOOTH: i8 = 1;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub weight: f32,
    pub radius: f32,
    pub h1: u8,
    pub h2: u8,
    pub f1: u8,
}

impl BezTriple {
    pub fn at(co: Vec2) -> Self {
        BezTriple {
            vec: [[co[0], co[1], 0.0]; 3],
            ..Default::default()
        }
    }
    pub fn co(&self) -> Vec2 {
        [self.vec[1][0], self.vec[1][1]]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskSplinePointUw {
    pub u: f32,
    pub w: f32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskSplinePoint {
    pub bezt: BezTriple,
    pub uw: Vec<MaskSplinePointUw>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskSpline {
    pub flag: i16,
    pub offset_mode: i8,
    pub weight_interp: i8,
    pub points: Vec<MaskSplinePoint>,
    pub points_deform: Vec<MaskSplinePoint>,
}

impl MaskSpline {
    pub fn is_cyclic(&self) -> bool {
        self.flag & MASK_SPLINE_CYCLIC != 0
    }
    pub fn active_points(&self) -> &[MaskSplinePoint] {
        if self.points_deform.is_empty() {
            &self.points
        } else {
            &self.points_deform
        }
    }
    pub fn next_index(&self, index: usize) -> Option<usize> {
        let tot = self.points.len();
        if index >= tot {
            return None;
        }
        if index == tot - 1 {
            self.is_cyclic().then_some(0)
        } else {
            Some(index + 1)
        }
    }
    pub fn prev_index(&self, index: usize) -> Option<usize> {
        let tot = self.points.len();
        if index >= tot {
            return None;
        }
        if index == 0 {
            self.is_cyclic().then_some(tot - 1)
        } else {
            Some(index - 1)
        }
    }
    pub fn ensure_deform(&mut self) {
        if self.points_deform.len() != self.points.len() {
            self.points_deform = vec![MaskSplinePoint::default(); self.points.len()];
        }
    }

    pub fn segment_co(&self, index: usize, u: f32) -> Vec2 {
        let points = self.active_points();
        let Some(point) = points.get(index) else { return [0.0, 0.0] };
        let Some(next) = self.next_index(index) else { return point.bezt.co() };
        cubic_bezier(
            point.bezt.co(),
            [point.bezt.vec[2][0], point.bezt.vec[2][1]],
            [points[next].bezt.vec[0][0], points[next].bezt.vec[0][1]],
            points[next].bezt.co(),
            u,
        )
    }

    pub fn point_normal(&self, index: usize, u: f32) -> Vec2 {
        let points = self.active_points();
        let Some(point) = points.get(index) else { return [0.0, 0.0] };
        let du = 0.05f32;
        let prev = self.prev_index(index);
        let next = self.next_index(index);
        if u - du < 0.0 && prev.is_none() {
            return orthogonal(sub(self.segment_co(index, u + du), point.bezt.co()));
        }
        if u + du > 1.0 && next.is_none() {
            return orthogonal(sub(point.bezt.co(), self.segment_co(index, u - du)));
        }
        let prev_co = if u - du < 0.0 {
            self.segment_co(prev.unwrap(), 1.0 + (u - du))
        } else {
            self.segment_co(index, u - du)
        };
        let co = self.segment_co(index, u);
        let next_co = if u + du > 1.0 {
            self.segment_co(next.unwrap(), u + du - 1.0)
        } else {
            self.segment_co(index, u + du)
        };
        orthogonal(add(normalize(sub(co, prev_co)), normalize(sub(next_co, co))))
    }

    fn interp_weight(&self, index: usize, next: usize, u: f32) -> f32 {
        let points = self.active_points();
        points[index].bezt.weight * (1.0 - u) + points[next].bezt.weight * u
    }

    pub fn point_weight_scalar(&self, index: usize, u: f32) -> f32 {
        let points = self.active_points();
        let Some(point) = points.get(index) else { return 0.0 };
        let Some(next) = self.next_index(index) else { return point.bezt.weight };
        if u <= 0.0 {
            point.bezt.weight
        } else if u >= 1.0 {
            points[next].bezt.weight
        } else {
            self.interp_weight(index, next, u)
        }
    }

    pub fn point_weight(&self, index: usize, u: f32) -> f32 {
        let points = self.active_points();
        let Some(point) = points.get(index) else { return 0.0 };
        let Some(next) = self.next_index(index) else { return point.bezt.weight };
        if u <= 0.0 {
            return point.bezt.weight;
        }
        if u >= 1.0 {
            return points[next].bezt.weight;
        }
        let tot_uw = point.uw.len();
        let (mut cur_u, mut cur_w, mut next_u, mut next_w) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..=tot_uw {
            if i == 0 {
                cur_u = 0.0;
                cur_w = 1.0;
            } else {
                cur_u = point.uw[i - 1].u;
                cur_w = point.uw[i - 1].w;
            }
            if i == tot_uw {
                next_u = 1.0;
                next_w = 1.0;
            } else {
                next_u = point.uw[i].u;
                next_w = point.uw[i].w;
            }
            if u >= cur_u && u <= next_u {
                break;
            }
        }
        let fac = (u - cur_u) / (next_u - cur_u);
        cur_w *= self.interp_weight(index, next, cur_u);
        next_w *= self.interp_weight(index, next, next_u);
        if self.weight_interp == MASK_SPLINE_INTERP_EASE {
            cur_w + (next_w - cur_w) * (3.0 * fac * fac - 2.0 * fac * fac * fac)
        } else {
            (1.0 - fac) * cur_w + fac * next_w
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskLayerShapeElem {
    pub point: [Vec2; 3],
    pub weight: f32,
    pub radius: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskLayerShape {
    pub data: Vec<MaskLayerShapeElem>,
    pub frame: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskLayer {
    pub name: String,
    pub splines: Vec<MaskSpline>,
    pub shapes: Vec<MaskLayerShape>,
}

impl MaskLayer {
    pub fn totvert(&self) -> usize {
        self.splines.iter().map(|s| s.points.len()).sum()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mask {
    pub layers: Vec<MaskLayer>,
    pub last_update: u64,
}

// 2D helpers.
pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn dot(a: Vec2, b: Vec2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn len(a: Vec2) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: Vec2) -> Vec2 {
    let l = len(a);
    if l > 0.0 {
        [a[0] / l, a[1] / l]
    } else {
        [0.0, 0.0]
    }
}
pub fn orthogonal(vec: Vec2) -> Vec2 {
    normalize([-vec[1], vec[0]])
}
pub fn cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, u: f32) -> Vec2 {
    let v = 1.0 - u;
    let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    [
        a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
        a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
    ]
}
pub fn dist_ensure(point: Vec2, center: Vec2, dist: f32) -> Vec2 {
    let dir = sub(point, center);
    let l = len(dir);
    if l == 0.0 {
        return point;
    }
    [center[0] + dir[0] / l * dist, center[1] + dir[1] / l * dist]
}
fn len3(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

// ---------------------------------------------------------------------
// Resolution and differentiation
// ---------------------------------------------------------------------

/// `BKE_mask_spline_resolution`.
pub fn spline_resolution(spline: &MaskSpline, width: i32, height: i32) -> i32 {
    let max_segment = if width != 0 && height != 0 {
        1.0 / width.max(height) as f32
    } else {
        0.01
    };
    let mut resol = 1i32;
    for i in 0..spline.points.len() {
        let Some(next) = spline.next_index(i) else { break };
        let curr = &spline.points[i].bezt;
        let next_bezt = &spline.points[next].bezt;
        let length = len3(curr.vec[1], curr.vec[2])
            + len3(curr.vec[2], next_bezt.vec[0])
            + len3(next_bezt.vec[0], next_bezt.vec[1]);
        let cur_resol = (length / max_segment) as i32;
        resol = resol.max(cur_resol);
        if resol >= MASK_RESOL_MAX {
            break;
        }
    }
    resol.clamp(1, MASK_RESOL_MAX)
}

/// `BKE_mask_spline_feather_resolution`.
pub fn spline_feather_resolution(spline: &MaskSpline, width: i32, height: i32) -> u32 {
    let mut resol = spline_resolution(spline, width, height);
    if resol >= MASK_RESOL_MAX {
        return MASK_RESOL_MAX as u32;
    }
    let mut max_jump = 0.0f32;
    for point in &spline.points {
        let (mut prev_u, mut prev_w) = (0.0f32, point.bezt.weight);
        for uw in &point.uw {
            let w_diff = uw.w - prev_w;
            let u_diff = uw.u - prev_u;
            if u_diff > f32::EPSILON {
                max_jump = max_jump.max((w_diff / u_diff).abs());
            }
            prev_u = uw.u;
            prev_w = uw.w;
        }
    }
    resol += (max_jump / 0.005) as i32;
    resol.clamp(1, MASK_RESOL_MAX) as u32
}

/// `BKE_mask_spline_differentiate_calc_total`.
pub fn differentiate_calc_total(spline: &MaskSpline, resol: u32) -> usize {
    if spline.is_cyclic() {
        spline.points.len() * resol as usize
    } else if spline.points.is_empty() {
        1
    } else {
        (spline.points.len() - 1) * resol as usize + 1
    }
}

/// Segment start indices in differentiation order.
fn segment_starts(spline: &MaskSpline) -> Vec<usize> {
    let tot = spline.points.len();
    if tot <= 1 {
        return Vec::new();
    }
    if spline.is_cyclic() {
        (0..tot).collect()
    } else {
        (0..tot - 1).collect()
    }
}

/// `BKE_mask_spline_differentiate_with_resolution`.
pub fn differentiate_with_resolution(spline: &MaskSpline, resol: u32) -> Vec<Vec2> {
    if spline.points.len() <= 1 || resol == 0 {
        return Vec::new();
    }
    let points = spline.active_points();
    let mut out = Vec::with_capacity(differentiate_calc_total(spline, resol));
    for start in segment_starts(spline) {
        let next = spline.next_index(start).expect("segment start has next");
        for j in 0..resol {
            let u = j as f32 / resol as f32;
            out.push(cubic_bezier(
                points[start].bezt.co(),
                [points[start].bezt.vec[2][0], points[start].bezt.vec[2][1]],
                [points[next].bezt.vec[0][0], points[next].bezt.vec[0][1]],
                points[next].bezt.co(),
                u,
            ));
        }
    }
    if !spline.is_cyclic() {
        out.push(points[points.len() - 1].bezt.co());
    }
    out
}

/// `BKE_mask_spline_differentiate`.
pub fn differentiate(spline: &MaskSpline, width: i32, height: i32) -> Vec<Vec2> {
    let resol = spline_resolution(spline, width, height) as u32;
    differentiate_with_resolution(spline, resol)
}

// ---------------------------------------------------------------------
// Feather self-intersection collapse
// ---------------------------------------------------------------------

/// Segment intersection test (`isect_seg_seg_v2_simple`): proper
/// crossing only.
fn seg_seg_intersect_simple(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> bool {
    fn orient(a: Vec2, b: Vec2, c: Vec2) -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }
    let d1 = orient(v3, v4, v1);
    let d2 = orient(v3, v4, v2);
    let d3 = orient(v1, v2, v3);
    let d4 = orient(v1, v2, v4);
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

/// Intersection point of two segments (`isect_seg_seg_v2_point`).
fn seg_seg_intersect_point(v1: Vec2, v2: Vec2, v3: Vec2, v4: Vec2) -> Vec2 {
    let d1 = sub(v2, v1);
    let d2 = sub(v4, v3);
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom == 0.0 {
        return v1;
    }
    let t = ((v3[0] - v1[0]) * d2[1] - (v3[1] - v1[1]) * d2[0]) / denom;
    [v1[0] + d1[0] * t, v1[1] + d1[1] * t]
}

fn bucket_check_intersect(
    feather_points: &mut [Vec2],
    segments: &[(usize, usize)],
    cur_a: usize,
    cur_b: usize,
) {
    let tot = feather_points.len();
    for &(check_a, check_b) in segments {
        // Upstream skips `check_a >= cur_a - 1` (signed) and the
        // segment starting at cur_b.
        if check_a + 1 >= cur_a || cur_b == check_a {
            continue;
        }
        let (v1, v2) = (feather_points[cur_a], feather_points[cur_b]);
        let (v3, v4) = (feather_points[check_a], feather_points[check_b]);
        if !seg_seg_intersect_simple(v1, v2, v3, v4) {
            continue;
        }
        let p = seg_seg_intersect_point(v1, v2, v3, v4);
        let (mut min_a, mut max_a) = ([f32::MAX; 2], [f32::MIN; 2]);
        let (mut min_b, mut max_b) = ([f32::MAX; 2], [f32::MIN; 2]);
        for k in 0..tot {
            let point = feather_points[k];
            let (min, max) = if k >= check_b && k <= cur_a {
                (&mut min_a, &mut max_a)
            } else {
                (&mut min_b, &mut max_b)
            };
            for axis in 0..2 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
            }
        }
        if max_a[0] - min_a[0] < max_b[0] - min_b[0]
            || max_a[1] - min_a[1] < max_b[1] - min_b[1]
        {
            for point in &mut feather_points[check_b..=cur_a] {
                *point = p;
            }
        } else {
            for point in &mut feather_points[..=check_a] {
                *point = p;
            }
            if cur_b != 0 {
                for point in &mut feather_points[cur_b..] {
                    *point = p;
                }
            }
        }
    }
}

fn bucket_index(
    co: Vec2,
    min: Vec2,
    bucket_scale: Vec2,
    buckets_per_side: usize,
) -> usize {
    let mut x = ((co[0] - min[0]) * bucket_scale[0]) as i32;
    let mut y = ((co[1] - min[1]) * bucket_scale[1]) as i32;
    if x == buckets_per_side as i32 {
        x -= 1;
    }
    if y == buckets_per_side as i32 {
        y -= 1;
    }
    (y as usize) * buckets_per_side + (x as usize)
}

/// `BKE_mask_spline_feather_collapse_inner_loops`: bucket-accelerated
/// search for self-intersections; the smaller loop collapses to the
/// intersection point.
pub fn feather_collapse_inner_loops(spline: &MaskSpline, feather_points: &mut [Vec2]) {
    let tot = feather_points.len();
    if tot < 4 {
        return;
    }
    let cyclic = spline.is_cyclic();
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    let (mut max_delta_x, mut max_delta_y) = (-1.0f32, -1.0f32);
    for i in 0..tot {
        for axis in 0..2 {
            min[axis] = min[axis].min(feather_points[i][axis]);
            max[axis] = max[axis].max(feather_points[i][axis]);
        }
        let next = if i + 1 == tot {
            if cyclic {
                0
            } else {
                break;
            }
        } else {
            i + 1
        };
        max_delta_x = max_delta_x.max((feather_points[i][0] - feather_points[next][0]).abs());
        max_delta_y = max_delta_y.max((feather_points[i][1] - feather_points[next][1]).abs());
    }
    for axis in 0..2 {
        if max[axis] - min[axis] < f32::EPSILON {
            max[axis] += 0.01;
            min[axis] -= 0.01;
        }
    }
    max_delta_x /= max[0] - min[0];
    max_delta_y /= max[1] - min[1];
    let max_delta = max_delta_x.max(max_delta_y);
    let mut buckets_per_side = (0.9 / max_delta) as i32;
    buckets_per_side = buckets_per_side.min(512);
    if buckets_per_side == 0 {
        buckets_per_side = 1;
    }
    let buckets_per_side = buckets_per_side as usize;
    let bucket_size = 1.0 / buckets_per_side as f32;
    let bucket_scale = [
        1.0 / ((max[0] - min[0]) * bucket_size),
        1.0 / ((max[1] - min[1]) * bucket_size),
    ];
    let index_of = |co: Vec2| bucket_index(co, min, bucket_scale, buckets_per_side);
    let diagonal = |start: usize, end: usize| {
        let (sx, sy) = (start % buckets_per_side, start / buckets_per_side);
        let (ex, ey) = (end % buckets_per_side, end / buckets_per_side);
        (sy * buckets_per_side + ex, ey * buckets_per_side + sx)
    };

    let mut buckets: Vec<Vec<(usize, usize)>> =
        vec![Vec::new(); buckets_per_side * buckets_per_side];
    for i in 0..tot {
        let (start, end) = if i + 1 == tot {
            if cyclic {
                (i, 0)
            } else {
                break;
            }
        } else {
            (i, i + 1)
        };
        let start_bucket = index_of(feather_points[start]);
        let end_bucket = index_of(feather_points[end]);
        buckets[start_bucket].push((start, end));
        if start_bucket != end_bucket {
            let (diag_a, diag_b) = diagonal(start_bucket, end_bucket);
            buckets[end_bucket].push((start, end));
            buckets[diag_a].push((start, end));
            buckets[diag_b].push((start, end));
        }
    }

    for i in 0..tot {
        // Note upstream wraps cur_b to 0 even for open splines.
        let (cur_a, cur_b) = (i, if i + 1 == tot { 0 } else { i + 1 });
        let start_bucket = index_of(feather_points[cur_a]);
        let end_bucket = index_of(feather_points[cur_b]);
        let mut check_buckets = vec![start_bucket];
        if start_bucket != end_bucket {
            let (diag_a, diag_b) = diagonal(start_bucket, end_bucket);
            check_buckets.extend([end_bucket, diag_a, diag_b]);
        }
        for bucket in check_buckets {
            let segments = buckets[bucket].clone();
            bucket_check_intersect(feather_points, &segments, cur_a, cur_b);
        }
    }
}

// ---------------------------------------------------------------------
// Feather point generation
// ---------------------------------------------------------------------

fn feather_even(spline: &MaskSpline, resol: u32, do_feather_isect: bool) -> Vec<Vec2> {
    let mut feather = Vec::with_capacity(differentiate_calc_total(spline, resol));
    for start in segment_starts(spline) {
        for j in 0..resol {
            let u = j as f32 / resol as f32;
            let co = spline.segment_co(start, u);
            let normal = spline.point_normal(start, u);
            let weight = spline.point_weight(start, u);
            feather.push([co[0] + normal[0] * weight, co[1] + normal[1] * weight]);
        }
    }
    if !spline.is_cyclic() && spline.points.len() > 1 {
        let last = spline.points.len() - 2;
        let co = spline.segment_co(last, 1.0);
        let normal = spline.point_normal(last, 1.0);
        let weight = spline.point_weight(last, 1.0);
        feather.push([co[0] + normal[0] * weight, co[1] + normal[1] * weight]);
    }
    if spline.flag & MASK_SPLINE_NOINTERSECT != 0 && do_feather_isect {
        feather_collapse_inner_loops(spline, &mut feather);
    }
    feather
}

fn feather_double(spline: &MaskSpline, resol: u32, do_feather_isect: bool) -> Vec<Vec2> {
    if spline.points.len() <= 1 || resol == 0 {
        return Vec::new();
    }
    let points = spline.active_points();
    let mut feather = Vec::with_capacity(differentiate_calc_total(spline, resol));
    for start in segment_starts(spline) {
        let next = spline.next_index(start).expect("segment start has next");
        let mut prev_bezt = points[start].bezt;
        let mut curr_bezt = points[next].bezt;
        // Normals from the left-handle direction of each endpoint.
        let prev_tvec = normalize(sub(prev_bezt.co(), [prev_bezt.vec[0][0], prev_bezt.vec[0][1]]));
        let curr_tvec = normalize(sub(curr_bezt.co(), [curr_bezt.vec[0][0], curr_bezt.vec[0][1]]));
        let prev_n = [-prev_tvec[1] * prev_bezt.weight, prev_tvec[0] * prev_bezt.weight];
        let curr_n = [-curr_tvec[1] * curr_bezt.weight, curr_tvec[0] * curr_bezt.weight];
        let len_base = len(sub(prev_bezt.co(), curr_bezt.co()));
        for axis in 0..2 {
            prev_bezt.vec[1][axis] += prev_n[axis];
            prev_bezt.vec[2][axis] += prev_n[axis];
            curr_bezt.vec[0][axis] += curr_n[axis];
            curr_bezt.vec[1][axis] += curr_n[axis];
        }
        let len_feather = len(sub(prev_bezt.co(), curr_bezt.co()));
        let len_scalar = len_feather / len_base;
        let prev_handle = dist_ensure(
            [prev_bezt.vec[2][0], prev_bezt.vec[2][1]],
            prev_bezt.co(),
            len_scalar * len(sub([prev_bezt.vec[2][0], prev_bezt.vec[2][1]], prev_bezt.co())),
        );
        prev_bezt.vec[2][0] = prev_handle[0];
        prev_bezt.vec[2][1] = prev_handle[1];
        let curr_handle = dist_ensure(
            [curr_bezt.vec[0][0], curr_bezt.vec[0][1]],
            curr_bezt.co(),
            len_scalar * len(sub([curr_bezt.vec[0][0], curr_bezt.vec[0][1]], curr_bezt.co())),
        );
        curr_bezt.vec[0][0] = curr_handle[0];
        curr_bezt.vec[0][1] = curr_handle[1];

        let segment_start = feather.len();
        for j in 0..resol {
            let u = j as f32 / resol as f32;
            feather.push(cubic_bezier(
                prev_bezt.co(),
                [prev_bezt.vec[2][0], prev_bezt.vec[2][1]],
                [curr_bezt.vec[0][0], curr_bezt.vec[0][1]],
                curr_bezt.co(),
                u,
            ));
        }
        if !points[start].uw.is_empty() {
            for j in 0..resol as usize {
                let u = j as f32 / resol as f32;
                let co = spline.segment_co(start, u);
                let weight_uw = spline.point_weight(start, u);
                let weight_scalar = spline.point_weight_scalar(start, u);
                let fp = feather[segment_start + j];
                feather[segment_start + j] =
                    dist_ensure(fp, co, len(sub(fp, co)) * (weight_uw / weight_scalar));
            }
        }
        if !spline.is_cyclic() && next == spline.points.len() - 1 {
            feather.push(curr_bezt.co());
        }
    }
    if spline.flag & MASK_SPLINE_NOINTERSECT != 0 && do_feather_isect {
        feather_collapse_inner_loops(spline, &mut feather);
    }
    feather
}

/// `BKE_mask_spline_feather_differentiated_points_with_resolution`.
pub fn feather_differentiated_points_with_resolution(
    spline: &MaskSpline,
    resol: u32,
    do_feather_isect: bool,
) -> Vec<Vec2> {
    match spline.offset_mode {
        MASK_SPLINE_OFFSET_EVEN => feather_even(spline, resol, do_feather_isect),
        _ => feather_double(spline, resol, do_feather_isect),
    }
}

/// `BKE_mask_spline_feather_points`: centre plus UW samples per point.
pub fn feather_points(spline: &MaskSpline) -> Vec<Vec2> {
    let points = spline.active_points();
    let mut feather = Vec::new();
    for (i, point) in points.iter().enumerate() {
        let normal = spline.point_normal(i, 0.0);
        let weight = spline.point_weight(i, 0.0);
        let co = point.bezt.co();
        feather.push([co[0] + normal[0] * weight, co[1] + normal[1] * weight]);
        for uw in &point.uw {
            let co = spline.segment_co(i, uw.u);
            let normal = spline.point_normal(i, uw.u);
            let weight = spline.point_weight(i, uw.u);
            feather.push([co[0] + normal[0] * weight, co[1] + normal[1] * weight]);
        }
    }
    feather
}

/// `BKE_mask_point_segment_feather_diff`.
pub fn point_segment_feather_diff(
    spline: &MaskSpline,
    index: usize,
    width: i32,
    height: i32,
) -> Vec<Vec2> {
    let resol = spline_feather_resolution(spline, width, height);
    (0..resol)
        .map(|i| {
            let u = i as f32 / resol as f32;
            let co = spline.segment_co(index, u);
            let normal = spline.point_normal(index, u);
            let weight = spline.point_weight(index, u);
            [co[0] + normal[0] * weight, co[1] + normal[1] * weight]
        })
        .collect()
}

/// `BKE_mask_point_segment_diff`; `None` when there is no next point.
pub fn point_segment_diff(
    spline: &MaskSpline,
    index: usize,
    width: i32,
    height: i32,
) -> Option<Vec<Vec2>> {
    let next = spline.next_index(index)?;
    let resol = spline_resolution(spline, width, height) as u32;
    let points = spline.active_points();
    let mut out: Vec<Vec2> = (0..resol)
        .map(|j| {
            cubic_bezier(
                points[index].bezt.co(),
                [points[index].bezt.vec[2][0], points[index].bezt.vec[2][1]],
                [points[next].bezt.vec[0][0], points[next].bezt.vec[0][1]],
                points[next].bezt.co(),
                j as f32 / resol as f32,
            )
        })
        .collect();
    out.push(points[next].bezt.co());
    Some(out)
}

// ---------------------------------------------------------------------
// Animation / deform evaluation
// ---------------------------------------------------------------------

fn shape_find_frame_range(
    layer: &MaskLayer,
    ctime: f32,
) -> (usize, Option<usize>, Option<usize>) {
    if layer.shapes.is_empty() {
        return (0, None, None);
    }
    for (i, shape) in layer.shapes.iter().enumerate() {
        if shape.frame as f32 == ctime {
            return (1, Some(i), None);
        }
        if shape.frame as f32 > ctime {
            break;
        }
    }
    if ctime < layer.shapes[0].frame as f32 {
        return (1, Some(0), None);
    }
    let last = layer.shapes.len() - 1;
    if ctime > layer.shapes[last].frame as f32 {
        return (1, Some(last), None);
    }
    for i in 0..last {
        if ctime > layer.shapes[i].frame as f32 && ctime < layer.shapes[i + 1].frame as f32 {
            return (2, Some(i), Some(i + 1));
        }
    }
    (0, None, None)
}

fn shape_to_mask(layer: &mut MaskLayer, shape: &MaskLayerShape) {
    if shape.data.len() != layer.totvert() {
        return;
    }
    let mut i = 0;
    for spline in &mut layer.splines {
        for point in &mut spline.points {
            let elem = &shape.data[i];
            for j in 0..3 {
                point.bezt.vec[j][0] = elem.point[j][0];
                point.bezt.vec[j][1] = elem.point[j][1];
            }
            point.bezt.weight = elem.weight;
            point.bezt.radius = elem.radius;
            i += 1;
        }
    }
}

fn shape_interp(layer: &mut MaskLayer, a: &MaskLayerShape, b: &MaskLayerShape, fac: f32) {
    if a.data.len() != layer.totvert() || b.data.len() != layer.totvert() {
        return;
    }
    let mut i = 0;
    for spline in &mut layer.splines {
        for point in &mut spline.points {
            let (ea, eb) = (&a.data[i], &b.data[i]);
            for j in 0..3 {
                for k in 0..2 {
                    point.bezt.vec[j][k] =
                        ea.point[j][k] * (1.0 - fac) + eb.point[j][k] * fac;
                }
            }
            point.bezt.weight = ea.weight * (1.0 - fac) + eb.weight * fac;
            point.bezt.radius = ea.radius * (1.0 - fac) + eb.radius * fac;
            i += 1;
        }
    }
}

/// `BKE_mask_layer_evaluate_animation`.
pub fn layer_evaluate_animation(layer: &mut MaskLayer, ctime: f32) {
    let (found, a, b) = shape_find_frame_range(layer, ctime);
    match (found, a, b) {
        (1, Some(a), _) => {
            let shape = layer.shapes[a].clone();
            shape_to_mask(layer, &shape);
        }
        (2, Some(a), Some(b)) => {
            let (shape_a, shape_b) = (layer.shapes[a].clone(), layer.shapes[b].clone());
            let width = (shape_b.frame - shape_a.frame) as f32;
            shape_interp(layer, &shape_a, &shape_b, (ctime - shape_a.frame as f32) / width);
        }
        _ => {}
    }
}

/// Handle calculation for one point (auto/vector/align), as in mask.cc.
fn calc_handle_point(bezt: &mut BezTriple, prev: Option<Vec2>, next: Option<Vec2>) {
    if bezt.h1 == HD_FREE && bezt.h2 == HD_FREE {
        return;
    }
    let center = bezt.co();
    let prev_co = prev.unwrap_or_else(|| {
        let n = next.unwrap_or(center);
        [2.0 * center[0] - n[0], 2.0 * center[1] - n[1]]
    });
    let next_co = next.unwrap_or([2.0 * center[0] - prev_co[0], 2.0 * center[1] - prev_co[1]]);
    let dvec_a = sub(center, prev_co);
    let dvec_b = sub(next_co, center);
    if bezt.h1 == HD_AUTO || bezt.h2 == HD_AUTO {
        let tvec = add(normalize(dvec_b), normalize(dvec_a));
        let len_tvec = len(tvec);
        let mut length = len_tvec * 2.5614;
        if length != 0.0 {
            let (mut len_a, mut len_b) = (len(dvec_a), len(dvec_b));
            if len_a > 5.0 * len_b {
                len_a = 5.0 * len_b;
            } else if len_b > 5.0 * len_a {
                len_b = 5.0 * len_a;
            }
            length /= len_tvec;
            if bezt.h1 == HD_AUTO {
                bezt.vec[0][0] = center[0] - tvec[0] * (len_a / length);
                bezt.vec[0][1] = center[1] - tvec[1] * (len_a / length);
            }
            if bezt.h2 == HD_AUTO {
                bezt.vec[2][0] = center[0] + tvec[0] * (len_b / length);
                bezt.vec[2][1] = center[1] + tvec[1] * (len_b / length);
            }
        }
    }
    if bezt.h1 == HD_VECT {
        bezt.vec[0][0] = center[0] - dvec_a[0] / 3.0;
        bezt.vec[0][1] = center[1] - dvec_a[1] / 3.0;
    }
    if bezt.h2 == HD_VECT {
        bezt.vec[2][0] = center[0] + dvec_b[0] / 3.0;
        bezt.vec[2][1] = center[1] + dvec_b[1] / 3.0;
    }
    if bezt.h1 == HD_FREE || bezt.h2 == HD_FREE {
        return;
    }
    if !matches!(bezt.h1, HD_ALIGN | HD_ALIGN_DOUBLESIDE)
        && !matches!(bezt.h2, HD_ALIGN | HD_ALIGN_DOUBLESIDE)
    {
        return;
    }
    let left = [bezt.vec[0][0], bezt.vec[0][1]];
    let right = [bezt.vec[2][0], bezt.vec[2][1]];
    let (len_left, len_right) = (len(sub(left, center)), len(sub(right, center)));
    if len_left == 0.0 || len_right == 0.0 {
        return;
    }
    if bezt.f1 & 1 != 0 {
        let dir = normalize(sub(left, center));
        bezt.vec[2][0] = center[0] - dir[0] * len_right;
        bezt.vec[2][1] = center[1] - dir[1] * len_right;
    } else {
        let dir = normalize(sub(right, center));
        bezt.vec[0][0] = center[0] - dir[0] * len_left;
        bezt.vec[0][1] = center[1] - dir[1] * len_left;
    }
}

fn spline_calc_handles(spline: &mut MaskSpline) {
    if spline.points.len() <= 1 {
        return;
    }
    for i in 0..spline.points.len() {
        let prev = spline.prev_index(i).map(|j| spline.points[j].bezt.co());
        let next = spline.next_index(i).map(|j| spline.points[j].bezt.co());
        calc_handle_point(&mut spline.points[i].bezt, prev, next);
    }
}

/// Parent matrix provider: (spline index, point index, ctime) -> 3x3
/// column-major matrix applied to the deformed point.
pub type ParentMatrixFn<'a> = dyn Fn(usize, usize, f32) -> [[f32; 3]; 3] + 'a;

fn apply_matrix(m: &[[f32; 3]; 3], co: &mut [f32; 3]) {
    let (x, y) = (co[0], co[1]);
    co[0] = m[0][0] * x + m[1][0] * y + m[2][0];
    co[1] = m[0][1] * x + m[1][1] * y + m[2][1];
}

/// `BKE_mask_layer_evaluate_deform`.
pub fn layer_evaluate_deform(
    layer: &mut MaskLayer,
    ctime: f32,
    parent_matrix: &ParentMatrixFn,
) {
    for spline in &mut layer.splines {
        spline_calc_handles(spline);
    }
    for (spline_index, spline) in layer.splines.iter_mut().enumerate() {
        spline.ensure_deform();
        let mut need_handle_recalc = false;
        for i in 0..spline.points.len() {
            let mut deform = spline.points[i].clone();
            let matrix = parent_matrix(spline_index, i, ctime);
            for vec in &mut deform.bezt.vec {
                apply_matrix(&matrix, vec);
            }
            if matches!(spline.points[i].bezt.h1, HD_AUTO | HD_VECT) {
                need_handle_recalc = true;
            }
            spline.points_deform[i] = deform;
        }
        if need_handle_recalc {
            for i in 0..spline.points_deform.len() {
                if matches!(spline.points_deform[i].bezt.h1, HD_AUTO | HD_VECT) {
                    let prev = spline
                        .prev_index(i)
                        .map(|j| spline.points_deform[j].bezt.co());
                    let next = spline
                        .next_index(i)
                        .map(|j| spline.points_deform[j].bezt.co());
                    calc_handle_point(&mut spline.points_deform[i].bezt, prev, next);
                }
            }
        }
    }
}

/// `BKE_mask_eval_animation` with depsgraph values as inputs.
pub fn eval_animation(mask: &mut Mask, ctime: f32, update_count: u64) {
    for layer in &mut mask.layers {
        layer_evaluate_animation(layer, ctime);
    }
    mask.last_update = update_count;
}

/// `BKE_mask_eval_update`. When the depsgraph is active, evaluated
/// Bezier data is copied back to the original mask.
pub fn eval_update(
    mask: &mut Mask,
    original: Option<&mut Mask>,
    ctime: f32,
    update_count: u64,
    parent_matrix: &ParentMatrixFn,
) {
    for layer in &mut mask.layers {
        layer_evaluate_deform(layer, ctime, parent_matrix);
    }
    if let Some(original) = original {
        for (orig_layer, eval_layer) in original.layers.iter_mut().zip(mask.layers.iter()) {
            for (orig_spline, eval_spline) in
                orig_layer.splines.iter_mut().zip(eval_layer.splines.iter())
            {
                for (orig_point, eval_point) in
                    orig_spline.points.iter_mut().zip(eval_spline.points.iter())
                {
                    orig_point.bezt = eval_point.bezt;
                }
            }
        }
    }
    mask.last_update = update_count;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spline(points: &[(f32, f32)], cyclic: bool) -> MaskSpline {
        let mut spline = MaskSpline {
            weight_interp: MASK_SPLINE_INTERP_EASE,
            ..Default::default()
        };
        if cyclic {
            spline.flag |= MASK_SPLINE_CYCLIC;
        }
        spline.points = points
            .iter()
            .map(|&(x, y)| {
                let mut point = MaskSplinePoint { bezt: BezTriple::at([x, y]), uw: Vec::new() };
                point.bezt.weight = 0.1;
                point
            })
            .collect();
        spline
    }

    #[test]
    fn resolution_and_totals() {
        let s = spline(&[(0.0, 0.0), (1.0, 0.0)], false);
        // Control polygon length 1 at width 100 -> resolution 100.
        assert_eq!(spline_resolution(&s, 100, 100), 100);
        assert_eq!(spline_resolution(&s, 0, 0), 100);
        assert_eq!(differentiate_calc_total(&s, 4), 5);
        let c = spline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], true);
        assert_eq!(differentiate_calc_total(&c, 4), 12);
        let diff = differentiate_with_resolution(&s, 4);
        assert_eq!(diff.len(), 5);
        assert_eq!(diff[0], [0.0, 0.0]);
        assert_eq!(diff[4], [1.0, 0.0]);
        assert!(differentiate_with_resolution(&spline(&[(0.0, 0.0)], false), 4).is_empty());
    }

    #[test]
    fn feather_even_offsets_by_weight() {
        let s = spline(&[(0.0, 0.0), (1.0, 0.0)], false);
        let feather = feather_differentiated_points_with_resolution(&s, 4, false);
        assert_eq!(feather.len(), 5);
        // Normal points +y for a +x segment, weight 0.1.
        for point in &feather {
            assert!((point[1] - 0.1).abs() < 1e-5, "{point:?}");
        }
        let points = feather_points(&s);
        assert_eq!(points.len(), 2);
    }

    #[test]
    fn feather_double_and_smooth_dispatch() {
        let mut s = spline(&[(0.0, 0.0), (1.0, 0.0)], false);
        s.offset_mode = MASK_SPLINE_OFFSET_SMOOTH;
        // Left handles behind each centre so normals point +y.
        s.points[0].bezt.vec[0] = [-0.25, 0.0, 0.0];
        s.points[0].bezt.vec[2] = [0.25, 0.0, 0.0];
        s.points[1].bezt.vec[0] = [0.75, 0.0, 0.0];
        s.points[1].bezt.vec[2] = [1.25, 0.0, 0.0];
        let feather = feather_differentiated_points_with_resolution(&s, 4, false);
        assert_eq!(feather.len(), 5);
        for point in &feather {
            assert!((point[1] - 0.1).abs() < 1e-5, "{point:?}");
        }
    }

    #[test]
    fn collapse_inner_loop() {
        // Bow-tie feather polygon: segments 0-1 and 2-3 cross.
        let s = spline(&[(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)], true);
        let mut feather = vec![[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0]];
        feather_collapse_inner_loops(&s, &mut feather);
        // One side collapsed onto the crossing point (0.5, 0.5).
        assert!(feather.iter().any(|p| (p[0] - 0.5).abs() < 1e-6 && (p[1] - 0.5).abs() < 1e-6));
    }

    #[test]
    fn animation_and_deform() {
        let mut layer = MaskLayer {
            name: "L".to_string(),
            splines: vec![spline(&[(0.0, 0.0), (1.0, 0.0)], false)],
            shapes: Vec::new(),
        };
        let elem = |x: f32| MaskLayerShapeElem {
            point: [[x, 0.0]; 3],
            weight: 0.1,
            radius: 0.0,
        };
        layer.shapes = vec![
            MaskLayerShape { data: vec![elem(0.0), elem(1.0)], frame: 1 },
            MaskLayerShape { data: vec![elem(1.0), elem(2.0)], frame: 11 },
        ];
        layer_evaluate_animation(&mut layer, 6.0);
        assert!((layer.splines[0].points[0].bezt.co()[0] - 0.5).abs() < 1e-6);
        // Deform translates by (0.25, 0) via parent matrix.
        let translate = |_: usize, _: usize, _: f32| {
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.25, 0.0, 1.0]]
        };
        layer_evaluate_deform(&mut layer, 6.0, &translate);
        let deform = &layer.splines[0].points_deform[0];
        assert!((deform.bezt.co()[0] - 0.75).abs() < 1e-6);
    }

    #[test]
    fn segment_diffs() {
        let s = spline(&[(0.0, 0.0), (1.0, 0.0)], false);
        let diff = point_segment_diff(&s, 0, 10, 10).unwrap();
        assert_eq!(diff.len(), 11);
        assert!(point_segment_diff(&s, 1, 10, 10).is_none());
        let feather = point_segment_feather_diff(&s, 0, 10, 10);
        assert_eq!(feather.len(), spline_feather_resolution(&s, 10, 10) as usize);
    }
}
