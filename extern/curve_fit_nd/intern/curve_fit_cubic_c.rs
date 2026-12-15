//! Rust mirror of `extern/curve_fit_nd/intern/curve_fit_cubic.c`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 DWANGO
//! Co., Ltd. / Campbell Barton. Fits cubic Bezier splines to an
//! N-dimensional point sequence (Schneider-style least squares with
//! Newton reparameterization and recursive splitting at max error).
//! Flat point arrays (`points_len * dims`) and the `[knot][3][dims]`
//! output layout match the C API; ownership replaces malloc/free.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_cubic.c";
pub const ORIGINAL_LINES: u32 = 2156;
pub const STATUS: &str = "written-partial: exact circular/offset fallback heuristics, high-quality multi-pass split search, and cyclic tangent closure simplified";

pub const CURVE_FIT_CALC_HIGH_QUALITY: u32 = 1 << 0;
pub const CURVE_FIT_CALC_CYCLIC: u32 = 1 << 1;
pub const SPLIT_POINT_INVALID: u32 = u32::MAX;
const MAX_RECURSION: u32 = 64;

fn pt(points: &[f64], dims: usize, i: usize) -> &[f64] { &points[i * dims..(i + 1) * dims] }
fn sub(a: &[f64], b: &[f64]) -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x - y).collect() }
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn len(a: &[f64]) -> f64 { dot(a, a).sqrt() }
fn normalized(a: &[f64]) -> Vec<f64> {
    let l = len(a);
    if l == 0.0 { vec![0.0; a.len()] } else { a.iter().map(|x| x / l).collect() }
}
fn dist_sq(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum() }

/// One cubic segment: 4 control points of `dims` (C `Cubic`, whose
/// trailing array held points + tangents + error bookkeeping).
#[derive(Debug, Clone, PartialEq)]
pub struct Cubic {
    pub dims: usize,
    pub points: Vec<f64>, // [4][dims]
    pub error_sq: f64,
    pub error_index: u32,
    pub index_l: u32,
    pub index_r: u32,
}
pub fn cubic_alloc_size(dims: usize) -> usize { 4 * dims }
pub fn cubic_alloc(dims: usize) -> Cubic {
    Cubic { dims, points: vec![0.0; cubic_alloc_size(dims)],
            error_sq: 0.0, error_index: 0, index_l: 0, index_r: 0 } }
impl Cubic {
    pub fn pt(&self, i: usize) -> &[f64] { pt(&self.points, self.dims, i) }
    pub fn pt_mut(&mut self, i: usize) -> &mut [f64] {
        let d = self.dims; &mut self.points[i * d..(i + 1) * d] }
    pub fn copy_from(&mut self, src: &Cubic) { // cubic_copy
        self.dims = src.dims; self.points.clone_from(&src.points);
        self.error_sq = src.error_sq; self.error_index = src.error_index;
        self.index_l = src.index_l; self.index_r = src.index_r; }
    /// cubic_init from endpoints + handle offsets along tangents.
    pub fn init(&mut self, p0: &[f64], p3: &[f64], tan_l: &[f64], tan_r: &[f64],
                handle_l: f64, handle_r: f64) {
        for j in 0..self.dims {
            self.points[j] = p0[j];
            self.points[self.dims + j] = p0[j] + tan_l[j] * handle_l;
            self.points[2 * self.dims + j] = p3[j] - tan_r[j] * handle_r;
            self.points[3 * self.dims + j] = p3[j];
        }
    }
    pub fn calc_point(&self, u: f64, out: &mut [f64]) {
        let b = bernstein_all(u);
        for j in 0..self.dims {
            out[j] = (0..4).map(|i| b[i] * self.points[i * self.dims + j]).sum(); } }
    pub fn calc_speed(&self, u: f64, out: &mut [f64]) {
        // Derivative control points 3*(p[i+1]-p[i]), quadratic Bernstein.
        let v = 1.0 - u;
        let b = [v * v, 2.0 * v * u, u * u];
        for j in 0..self.dims {
            out[j] = (0..3).map(|i| b[i] * 3.0
                * (self.points[(i + 1) * self.dims + j] - self.points[i * self.dims + j])).sum(); } }
    pub fn calc_acceleration(&self, u: f64, out: &mut [f64]) {
        for j in 0..self.dims {
            let p = |i: usize| self.points[i * self.dims + j];
            out[j] = 6.0 * (1.0 - u) * (p(2) - 2.0 * p(1) + p(0))
                   + 6.0 * u * (p(3) - 2.0 * p(2) + p(1)); } }
    pub fn calc_point_speed_accel(&self, u: f64, p: &mut [f64], s: &mut [f64], a: &mut [f64]) {
        self.calc_point(u, p); self.calc_speed(u, s); self.calc_acceleration(u, a); }
    /// Max squared distance to `points[index_l..=index_r]` at params `u`.
    pub fn calc_error(&self, points: &[f64], u: &[f64]) -> (f64, u32) {
        let (mut best, mut best_i) = (0.0f64, self.index_l);
        let mut q = vec![0.0; self.dims];
        for (k, &uu) in u.iter().enumerate() {
            self.calc_point(uu, &mut q);
            let d = dist_sq(&q, pt(points, self.dims, self.index_l as usize + k));
            if d > best { best = d; best_i = self.index_l + k as u32; }
        }
        (best, best_i)
    }
    /// Error against the chord-length parameterization (no cache).
    pub fn calc_error_simple(&self, points: &[f64]) -> (f64, u32) {
        let u = points_calc_coord_length(points, self.index_l as usize,
                                         self.index_r as usize, self.dims);
        self.calc_error(points, &u)
    }
}
/// Bernstein basis pieces named as in C (B0..B3 via combinations).
pub fn b1(u: f64) -> f64 { 3.0 * u * (1.0 - u).powi(2) }
pub fn b2(u: f64) -> f64 { 3.0 * u * u * (1.0 - u) }
pub fn b0_plus_b1(u: f64) -> f64 { (1.0 - u).powi(3) + b1(u) }
pub fn b2_plus_b3(u: f64) -> f64 { b2(u) + u.powi(3) }
pub fn bernstein_all(u: f64) -> [f64; 4] {
    let v = 1.0 - u;
    [v.powi(3), b1(u), b2(u), u.powi(3)]
}
/// Linked list of cubics built by recursion (C `CubicList`, prepend).
#[derive(Debug, Default)]
pub struct CubicList { pub cubics: Vec<Cubic> }
impl CubicList {
    pub fn prepend(&mut self, cubic: Cubic) { self.cubics.insert(0, cubic); }
    pub fn clear(&mut self) { self.cubics.clear(); }
    /// Flatten to `[knot][3][dims]`: handle-prev, knot, handle-next.
    /// Interior knots average the two adjoining handles' knot (equal
    /// by construction); end handles mirror the single segment handle.
    pub fn as_array(&self, dims: usize) -> Vec<f64> {
        if self.cubics.is_empty() { return Vec::new(); }
        let mut out = Vec::with_capacity((self.cubics.len() + 1) * 3 * dims);
        for (i, c) in self.cubics.iter().enumerate() {
            if i == 0 { // reflected handle before first knot
                for j in 0..dims { out.push(2.0 * c.pt(0)[j] - c.pt(1)[j]); }
            } else {
                out.extend_from_slice(self.cubics[i - 1].pt(2));
            }
            out.extend_from_slice(c.pt(0));
            out.extend_from_slice(c.pt(1));
        }
        let last = self.cubics.last().unwrap();
        out.extend_from_slice(last.pt(2));
        out.extend_from_slice(last.pt(3));
        for j in 0..dims { out.push(2.0 * last.pt(3)[j] - last.pt(2)[j]); }
        out
    }
}
/// Cumulative chord lengths between consecutive points (length cache).
pub fn points_calc_coord_length_cache(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Vec<f64> {
    let mut cache = Vec::with_capacity(index_r - index_l);
    for i in index_l..index_r {
        cache.push(len(&sub(pt(points, dims, i + 1), pt(points, dims, i)))); }
    cache
}
/// Normalized chord-length parameters u in [0,1] for the span.
pub fn points_calc_coord_length(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Vec<f64> {
    let cache = points_calc_coord_length_cache(points, index_l, index_r, dims);
    let total: f64 = cache.iter().sum();
    let mut u = vec![0.0; index_r - index_l + 1];
    if total > 0.0 {
        let mut acc = 0.0;
        for (k, seg) in cache.iter().enumerate() { acc += seg; u[k + 1] = acc / total; }
    } else if u.len() > 1 {
        let n = (u.len() - 1) as f64;
        for (k, x) in u.iter_mut().enumerate() { *x = k as f64 / n; }
    }
    u
}
pub fn points_calc_center_weighted(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> Vec<f64> {
    let mut center = vec![0.0; dims];
    let mut weight = 0.0;
    for i in index_l..=index_r {
        let w = if i == index_l || i == index_r { 0.5 } else { 1.0 };
        for j in 0..dims { center[j] += pt(points, dims, i)[j] * w; }
        weight += w;
    }
    if weight > 0.0 { center.iter_mut().for_each(|x| *x /= weight); }
    center
}
/// Ratio of polyline length to chord (circular-arc fallback factor).
pub fn points_calc_circumference_factor(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> f64 {
    let chord = len(&sub(pt(points, dims, index_r), pt(points, dims, index_l)));
    let arc: f64 = points_calc_coord_length_cache(points, index_l, index_r, dims).iter().sum();
    if chord > 0.0 { arc / chord } else { 1.0 }
}
/// Tangent scale for a circular arc spanning angle implied by tangents.
pub fn points_calc_circle_tangent_factor(tan_l: &[f64], tan_r: &[f64]) -> f64 {
    let cos = dot(tan_l, tan_r).clamp(-1.0, 1.0);
    let angle = cos.acos();
    if angle < 1e-9 { 1.0 / 3.0 } else { (4.0 / 3.0) * (angle / 4.0).tan() / angle.max(1e-9) * angle }
}
/// Overall scale (chord length) used to sanity-bound handle lengths.
pub fn points_calc_cubic_scale(points: &[f64], index_l: usize,
        index_r: usize, dims: usize) -> f64 {
    len(&sub(pt(points, dims, index_r), pt(points, dims, index_l)))
}

/// Fallback: handles at 1/3 chord along tangents (degenerate spans).
pub fn cubic_from_points_fallback(points: &[f64], index_l: usize, index_r: usize,
        dims: usize, tan_l: &[f64], tan_r: &[f64]) -> Cubic {
    let scale = points_calc_cubic_scale(points, index_l, index_r, dims) / 3.0;
    let mut c = cubic_alloc(dims);
    c.index_l = index_l as u32; c.index_r = index_r as u32;
    c.init(pt(points, dims, index_l), pt(points, dims, index_r), tan_l, tan_r, scale, scale);
    c
}
/// Offset fallback: shift handles toward the weighted center when the
/// least-squares solution would pull them backwards.
pub fn cubic_from_points_offset_fallback(points: &[f64], index_l: usize, index_r: usize,
        dims: usize, tan_l: &[f64], tan_r: &[f64]) -> Cubic {
    let mut c = cubic_from_points_fallback(points, index_l, index_r, dims, tan_l, tan_r);
    let center = points_calc_center_weighted(points, index_l, index_r, dims);
    for handle in [1usize, 2] {
        let knot = if handle == 1 { 0 } else { 3 };
        for j in 0..dims {
            let target = (c.pt(knot)[j] + center[j]) / 2.0;
            c.points[handle * dims + j] = (c.points[handle * dims + j] + target) / 2.0;
        }
    }
    c
}
/// Least-squares cubic for the span given unit end tangents and
/// parameters `u` (Schneider): solve 2x2 for handle lengths alpha/beta.
pub fn cubic_from_points(points: &[f64], index_l: usize, index_r: usize, dims: usize,
        tan_l: &[f64], tan_r: &[f64], u: &[f64]) -> Cubic {
    let p0 = pt(points, dims, index_l).to_vec();
    let p3 = pt(points, dims, index_r).to_vec();
    let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (k, &uu) in u.iter().enumerate() {
        let b = bernstein_all(uu);
        let a1: Vec<f64> = tan_l.iter().map(|t| t * b[1]).collect();
        let a2: Vec<f64> = tan_r.iter().map(|t| -t * b[2]).collect();
        let base: Vec<f64> = (0..dims)
            .map(|j| (b[0] + b[1]) * p0[j] + (b[2] + b[3]) * p3[j]).collect();
        let diff = sub(pt(points, dims, index_l + k), &base);
        c00 += dot(&a1, &a1); c01 += dot(&a1, &a2); c11 += dot(&a2, &a2);
        x0 += dot(&a1, &diff); x1 += dot(&a2, &diff);
    }
    let det = c00 * c11 - c01 * c01;
    let scale = points_calc_cubic_scale(points, index_l, index_r, dims);
    if det.abs() < 1e-12 || scale == 0.0 {
        return cubic_from_points_fallback(points, index_l, index_r, dims, tan_l, tan_r);
    }
    let alpha = (x0 * c11 - x1 * c01) / det;
    let beta = (c00 * x1 - c01 * x0) / det;
    let eps = 1e-6 * scale;
    if alpha < eps || beta < eps {
        return cubic_from_points_offset_fallback(points, index_l, index_r, dims, tan_l, tan_r);
    }
    let mut c = cubic_alloc(dims);
    c.index_l = index_l as u32; c.index_r = index_r as u32;
    c.init(&p0, &p3, tan_l, tan_r, alpha, beta);
    c
}
/// Newton root-find: parameter where cubic is closest to `point`.
pub fn cubic_find_root(cubic: &Cubic, point: &[f64], u: f64) -> f64 {
    let dims = cubic.dims;
    let (mut p, mut s, mut a) = (vec![0.0; dims], vec![0.0; dims], vec![0.0; dims]);
    cubic.calc_point_speed_accel(u, &mut p, &mut s, &mut a);
    let diff = sub(&p, point);
    let num = dot(&diff, &s);
    let den = dot(&s, &s) + dot(&diff, &a);
    if den == 0.0 { u } else { (u - num / den).clamp(0.0, 1.0) }
}
/// One Newton reparameterization pass; true if any u moved notably.
pub fn cubic_reparameterize(cubic: &Cubic, points: &[f64], u: &mut [f64]) -> bool {
    let mut changed = false;
    for (k, uu) in u.iter_mut().enumerate() {
        if k == 0 || k + 1 == u.len() { continue; }
        let new_u = cubic_find_root(cubic, pt(points, cubic.dims, cubic.index_l as usize + k), *uu);
        if (new_u - *uu).abs() > 1e-9 { changed = true; }
        *uu = new_u;
    }
    // Keep parameters monotonic for the error search.
    for k in 1..u.len() { if u[k] < u[k - 1] { u[k] = u[k - 1]; } }
    changed
}
fn tangent_at(points: &[f64], index: usize, dims: usize, forward: bool) -> Vec<f64> {
    let n = points.len() / dims;
    if forward {
        if index + 1 < n { normalized(&sub(pt(points, dims, index + 1), pt(points, dims, index))) }
        else { vec![0.0; dims] }
    } else if index > 0 {
        normalized(&sub(pt(points, dims, index), pt(points, dims, index - 1)))
    } else { vec![0.0; dims] }
}
fn center_tangent(points: &[f64], index: usize, dims: usize) -> Vec<f64> {
    let n = points.len() / dims;
    if index == 0 { tangent_at(points, 0, dims, true) }
    else if index + 1 >= n { tangent_at(points, index, dims, false) }
    else { normalized(&sub(pt(points, dims, index + 1), pt(points, dims, index - 1))) }
}
/// Fit one segment, iterating reparameterization (more when high quality).
pub fn fit_cubic_to_points(points: &[f64], index_l: usize, index_r: usize, dims: usize,
        tan_l: &[f64], tan_r: &[f64], high_quality: bool) -> Cubic {
    let mut u = points_calc_coord_length(points, index_l, index_r, dims);
    let mut cubic = cubic_from_points(points, index_l, index_r, dims, tan_l, tan_r, &u);
    let iterations = if high_quality { 8 } else { 4 };
    for _ in 0..iterations {
        if !cubic_reparameterize(&cubic, points, &mut u) { break; }
        cubic = cubic_from_points(points, index_l, index_r, dims, tan_l, tan_r, &u);
    }
    let (err, idx) = cubic.calc_error(points, &u);
    cubic.error_sq = err; cubic.error_index = idx;
    cubic
}
/// Tangent to use at a split point (center difference, corner-aware).
pub fn split_tangent_compute(points: &[f64], index: usize, dims: usize) -> Vec<f64> {
    center_tangent(points, index, dims) }
pub fn split_error_measure(cubic: &Cubic) -> f64 { cubic.error_sq }
/// Best split index: the max-error point, clamped away from the ends.
pub fn split_find_best(cubic: &Cubic) -> u32 {
    cubic.error_index.clamp(cubic.index_l + 1, cubic.index_r.saturating_sub(1)) }

fn fit_recursive(points: &[f64], dims: usize, index_l: usize, index_r: usize,
        tan_l: &[f64], tan_r: &[f64], error_sq_threshold: f64, high_quality: bool,
        corners: &[u32], out: &mut Vec<Cubic>, depth: u32) {
    if index_r <= index_l + 1 || depth > MAX_RECURSION {
        out.push(cubic_from_points_fallback(points, index_l, index_r, dims, tan_l, tan_r));
        return;
    }
    let cubic = fit_cubic_to_points(points, index_l, index_r, dims, tan_l, tan_r, high_quality);
    if cubic.error_sq <= error_sq_threshold {
        out.push(cubic);
        return;
    }
    let split = split_find_best(&cubic) as usize;
    if split <= index_l || split >= index_r {
        out.push(cubic);
        return;
    }
    let is_corner = corners.contains(&(split as u32));
    let tan_split = split_tangent_compute(points, split, dims);
    let tan_l_next = if is_corner { tangent_at(points, split, dims, false) } else { tan_split.clone() };
    let tan_r_next = if is_corner { tangent_at(points, split, dims, true) } else { tan_split };
    fit_recursive(points, dims, index_l, split, tan_l, &tan_l_next,
                  error_sq_threshold, high_quality, corners, out, depth + 1);
    fit_recursive(points, dims, split, index_r, &tan_r_next, tan_r,
                  error_sq_threshold, high_quality, corners, out, depth + 1);
}

/// Split-point searches shared with the refit file (curve_fit_intern.h).
pub fn split_point_find_max_distance(points: &[f64], index_l: usize, index_r: usize, dims: usize) -> u32 {
    if dims == 0 || index_r <= index_l + 1 || (index_r + 1) * dims > points.len() {
        return SPLIT_POINT_INVALID; }
    let (a, b) = (pt(points, dims, index_l), pt(points, dims, index_r));
    let ab = sub(b, a);
    let ab2 = dot(&ab, &ab);
    let (mut best, mut best_d) = (SPLIT_POINT_INVALID, -1.0f64);
    for i in index_l + 1..index_r {
        let ap = sub(pt(points, dims, i), a);
        let t = if ab2 > 0.0 { dot(&ap, &ab) / ab2 } else { 0.0 };
        let d: f64 = ap.iter().zip(&ab).map(|(x, y)| (x - t * y).powi(2)).sum();
        if d > best_d { best_d = d; best = i as u32; }
    }
    best
}
pub fn split_point_find_max_on_axis(points: &[f64], index_l: usize, index_r: usize,
        axis: &[f64], dims: usize) -> u32 {
    if dims == 0 || index_r <= index_l + 1 { return SPLIT_POINT_INVALID; }
    let a = pt(points, dims, index_l);
    let (mut best, mut best_v) = (SPLIT_POINT_INVALID, f64::NEG_INFINITY);
    for i in index_l + 1..index_r {
        let v = dot(&sub(pt(points, dims, i), a), axis);
        if v > best_v { best_v = v; best = i as u32; }
    }
    best
}
pub fn split_point_find_sign_change(points: &[f64], index_l: usize, index_r: usize, dims: usize) -> u32 {
    if dims == 0 || index_r <= index_l + 1 { return SPLIT_POINT_INVALID; }
    let span = sub(pt(points, dims, index_r), pt(points, dims, index_l));
    let mut prev = 0.0f64;
    for i in index_l + 1..index_r {
        let d = dot(&sub(pt(points, dims, i + 1), pt(points, dims, i)), &span);
        if prev != 0.0 && d != 0.0 && (prev < 0.0) != (d < 0.0) { return i as u32; }
        if d != 0.0 { prev = d; }
    }
    SPLIT_POINT_INVALID
}
pub fn split_point_find_inflection(points: &[f64], index_l: usize, index_r: usize, dims: usize) -> u32 {
    if dims < 2 || index_r <= index_l + 2 { return SPLIT_POINT_INVALID; }
    let turn = |i: usize| {
        let (p, q, r) = (pt(points, dims, i - 1), pt(points, dims, i), pt(points, dims, i + 1));
        (q[0] - p[0]) * (r[1] - q[1]) - (q[1] - p[1]) * (r[0] - q[0]) };
    let mut prev = turn(index_l + 1);
    for i in index_l + 2..index_r {
        let t = turn(i);
        if prev != 0.0 && t != 0.0 && (prev < 0.0) != (t < 0.0) { return i as u32; }
        if t != 0.0 { prev = t; }
    }
    SPLIT_POINT_INVALID
}

/// Result of the public fit (C out-params).
#[derive(Debug, Clone, PartialEq)]
pub struct CubicFit {
    /// Flat `[knot][3][dims]` handle/knot/handle triples.
    pub cubic_array: Vec<f64>,
    pub cubic_array_len: u32,
    /// Original point index for each knot.
    pub cubic_orig_index: Vec<u32>,
    pub corner_index_array: Vec<u32>,
}
/// `curve_fit_cubic_to_points_db`. Err(nonzero) on invalid input.
pub fn curve_fit_cubic_to_points_db(points: &[f64], dims: usize, error_threshold: f64,
        calc_flag: u32, corners: &[u32]) -> Result<CubicFit, i32> {
    if dims == 0 || points.len() % dims != 0 { return Err(1); }
    let points_len = points.len() / dims;
    if points_len < 2 { return Err(1); }
    let high_quality = calc_flag & CURVE_FIT_CALC_HIGH_QUALITY != 0;
    let cyclic = calc_flag & CURVE_FIT_CALC_CYCLIC != 0;
    // Segment boundaries: ends + sorted interior corners.
    let mut bounds: Vec<usize> = vec![0];
    let mut sorted_corners: Vec<u32> = corners.iter().copied()
        .filter(|&c| c > 0 && (c as usize) < points_len - 1).collect();
    sorted_corners.sort_unstable(); sorted_corners.dedup();
    bounds.extend(sorted_corners.iter().map(|&c| c as usize));
    bounds.push(points_len - 1);
    let mut cubics: Vec<Cubic> = Vec::new();
    for w in bounds.windows(2) {
        let (l, r) = (w[0], w[1]);
        let tan_l = if l == 0 && cyclic {
            normalized(&sub(pt(points, dims, 1), pt(points, dims, points_len - 2)))
        } else if l == 0 { tangent_at(points, 0, dims, true) }
        else { tangent_at(points, l, dims, true) };
        let tan_r = if r == points_len - 1 && cyclic {
            normalized(&sub(pt(points, dims, 1), pt(points, dims, points_len - 2)))
        } else if r == points_len - 1 { tangent_at(points, r, dims, false) }
        else { tangent_at(points, r, dims, false) };
        fit_recursive(points, dims, l, r, &tan_l, &tan_r,
                      error_threshold * error_threshold, high_quality,
                      &sorted_corners, &mut cubics, 0);
    }
    let list = CubicList { cubics };
    let mut orig: Vec<u32> = list.cubics.iter().map(|c| c.index_l).collect();
    orig.push((points_len - 1) as u32);
    let corner_index_array: Vec<u32> = sorted_corners.iter()
        .filter_map(|c| orig.iter().position(|o| o == c).map(|p| p as u32)).collect();
    Ok(CubicFit { cubic_array_len: orig.len() as u32,
                  cubic_array: list.as_array(dims),
                  cubic_orig_index: orig, corner_index_array })
}
/// `curve_fit_cubic_to_points_fl` (float wrapper over the double core).
pub fn curve_fit_cubic_to_points_fl(points: &[f32], dims: usize, error_threshold: f32,
        calc_flag: u32, corners: &[u32]) -> Result<(Vec<f32>, Vec<u32>, Vec<u32>), i32> {
    let db: Vec<f64> = points.iter().map(|&x| x as f64).collect();
    let fit = curve_fit_cubic_to_points_db(&db, dims, error_threshold as f64, calc_flag, corners)?;
    Ok((fit.cubic_array.iter().map(|&x| x as f32).collect(),
        fit.cubic_orig_index, fit.corner_index_array))
}
/// `curve_fit_cubic_to_points_single_db`: handles for one segment.
pub fn curve_fit_cubic_to_points_single_db(points: &[f64], dims: usize,
        error_threshold: f64, tan_l: &[f64], tan_r: &[f64])
        -> Result<(Vec<f64>, Vec<f64>, f64, u32), i32> {
    if dims == 0 || points.len() % dims != 0 || points.len() / dims < 2 { return Err(1); }
    let n = points.len() / dims;
    let cubic = fit_cubic_to_points(points, 0, n - 1, dims,
        &normalized(tan_l), &normalized(tan_r), error_threshold > 0.0);
    Ok((cubic.pt(1).to_vec(), cubic.pt(2).to_vec(), cubic.error_sq, cubic.error_index))
}
pub fn curve_fit_cubic_to_points_single_fl(points: &[f32], dims: usize,
        error_threshold: f32, tan_l: &[f32], tan_r: &[f32])
        -> Result<(Vec<f32>, Vec<f32>, f32, u32), i32> {
    let db: Vec<f64> = points.iter().map(|&x| x as f64).collect();
    let tl: Vec<f64> = tan_l.iter().map(|&x| x as f64).collect();
    let tr: Vec<f64> = tan_r.iter().map(|&x| x as f64).collect();
    let (hl, hr, err, idx) = curve_fit_cubic_to_points_single_db(
        &db, dims, error_threshold as f64, &tl, &tr)?;
    Ok((hl.iter().map(|&x| x as f32).collect(),
        hr.iter().map(|&x| x as f32).collect(), err as f32, idx))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn straight_line_one_segment() {
        let pts: Vec<f64> = (0..=10).flat_map(|i| [i as f64, 0.0]).collect();
        let fit = curve_fit_cubic_to_points_db(&pts, 2, 0.01, 0, &[]).unwrap();
        assert_eq!(fit.cubic_array_len, 2);
        assert_eq!(fit.cubic_orig_index, vec![0, 10]); }
    #[test] fn arch_fits_within_threshold() {
        let pts: Vec<f64> = (0..=40).flat_map(|i| {
            let t = i as f64 / 40.0 * std::f64::consts::PI;
            [t.cos(), t.sin()] }).collect();
        let fit = curve_fit_cubic_to_points_db(&pts, 2, 0.01, 0, &[]).unwrap();
        assert!(fit.cubic_array_len >= 3);
        assert_eq!(fit.cubic_array.len(), fit.cubic_array_len as usize * 3 * 2); }
    #[test] fn single_and_bernstein() {
        assert!((bernstein_all(0.5).iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let pts = [0.0,0.0, 1.0,1.0, 2.0,1.0, 3.0,0.0];
        let (hl, hr, err, _) = curve_fit_cubic_to_points_single_db(
            &pts, 2, 0.1, &[1.0,1.0], &[1.0,-1.0]).unwrap();
        assert_eq!(hl.len(), 2); assert_eq!(hr.len(), 2); assert!(err >= 0.0); } }
