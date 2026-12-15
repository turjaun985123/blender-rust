//! FitCurve.cpp: Schneider automatic fitting of digitized curves (Graphics Gems).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/FitCurve.cpp";
pub const ORIGINAL_LINES: u32 = 571;
pub const STATUS: &str = "written";
pub const M_EPSILON: f64 = 0.00000001;
pub type Vector2 = [f64; 2];
fn add(a: Vector2, b: Vector2) -> Vector2 { [a[0] + b[0], a[1] + b[1]] }
fn sub(a: Vector2, b: Vector2) -> Vector2 { [a[0] - b[0], a[1] - b[1]] }
fn scale(v: Vector2, s: f64) -> Vector2 { [v[0] * s, v[1] * s] }
fn dot(a: Vector2, b: Vector2) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn length(v: Vector2) -> f64 { dot(v, v).sqrt() }
fn normalize(v: Vector2) -> Vector2 { let l = length(v); if l == 0.0 { v } else { scale(v, 1.0 / l) } }
pub fn b0(u: f64) -> f64 { let t = 1.0 - u; t * t * t }
pub fn b1(u: f64) -> f64 { let t = 1.0 - u; 3.0 * u * t * t }
pub fn b2(u: f64) -> f64 { 3.0 * u * u * (1.0 - u) }
pub fn b3(u: f64) -> f64 { u * u * u }
/// de Casteljau evaluation (BezierII).
pub fn bezier_ii(degree: usize, v: &[Vector2], t: f64) -> Vector2 {
    let mut tmp: Vec<Vector2> = v[..=degree].to_vec();
    for i in 1..=degree { for j in 0..=(degree - i) {
        tmp[j] = [(1.0 - t) * tmp[j][0] + t * tmp[j + 1][0],
                  (1.0 - t) * tmp[j][1] + t * tmp[j + 1][1]]; } }
    tmp[0] }
pub fn newton_raphson_root_find(q: &[Vector2; 4], p: Vector2, u: f64) -> f64 {
    let qu = bezier_ii(3, q, u);
    let q1: Vec<Vector2> = (0..3).map(|i| scale(sub(q[i + 1], q[i]), 3.0)).collect();
    let q2: Vec<Vector2> = (0..2).map(|i| scale(sub(q1[i + 1], q1[i]), 2.0)).collect();
    let (q1u, q2u) = (bezier_ii(2, &q1, u), bezier_ii(1, &q2, u));
    let num = dot(sub(qu, p), q1u);
    let den = dot(q1u, q1u) + dot(sub(qu, p), q2u);
    if den == 0.0 { u } else { u - num / den } }
pub fn chord_length_parameterize(d: &[Vector2], first: usize, last: usize) -> Vec<f64> {
    let mut u = vec![0.0; last - first + 1];
    for i in (first + 1)..=last { u[i - first] = u[i - first - 1] + length(sub(d[i], d[i - 1])); }
    let total = u[last - first];
    for i in (first + 1)..=last { u[i - first] /= total; }
    u }
pub fn compute_left_tangent(d: &[Vector2], end: usize) -> Vector2 { normalize(sub(d[end + 1], d[end])) }
pub fn compute_right_tangent(d: &[Vector2], end: usize) -> Vector2 { normalize(sub(d[end - 1], d[end])) }
pub fn compute_center_tangent(d: &[Vector2], center: usize) -> Vector2 {
    let v1 = sub(d[center - 1], d[center]); let v2 = sub(d[center], d[center + 1]);
    let t = normalize([(v1[0] + v2[0]) / 2.0, (v1[1] + v2[1]) / 2.0]);
    if length(t) < M_EPSILON { normalize(v1) } else { t } }
pub fn generate_bezier(d: &[Vector2], first: usize, last: usize, u: &[f64],
                       that1: Vector2, that2: Vector2) -> [Vector2; 4] {
    let (mut c, mut x) = ([[0.0; 2]; 2], [0.0; 2]);
    for i in 0..(last - first + 1) {
        let a = [scale(that1, b1(u[i])), scale(that2, b2(u[i]))];
        c[0][0] += dot(a[0], a[0]); c[0][1] += dot(a[0], a[1]);
        c[1][0] = c[0][1]; c[1][1] += dot(a[1], a[1]);
        let tmp = sub(d[first + i], add(add(scale(d[first], b0(u[i])),
            scale(d[first], b1(u[i]))), add(scale(d[last], b2(u[i])), scale(d[last], b3(u[i])))));
        x[0] += dot(a[0], tmp); x[1] += dot(a[1], tmp); }
    let mut det = c[0][0] * c[1][1] - c[1][0] * c[0][1];
    let det0x = c[0][0] * x[1] - c[0][1] * x[0];
    let detx1 = x[0] * c[1][1] - x[1] * c[0][1];
    if det == 0.0 { det = c[0][0] * c[1][1] * 10.0e-12; }
    let (alpha_l, alpha_r) = (detx1 / det, det0x / det);
    if alpha_l < 1.0e-6 || alpha_r < 1.0e-6 {
        let dist = length(sub(d[last], d[first])) / 3.0;
        return [d[first], add(d[first], scale(that1, dist)),
                add(d[last], scale(that2, dist)), d[last]]; }
    [d[first], add(d[first], scale(that1, alpha_l)),
     add(d[last], scale(that2, alpha_r)), d[last]] }
pub fn compute_max_error(d: &[Vector2], first: usize, last: usize, curve: &[Vector2; 4],
                         u: &[f64]) -> (f64, usize) {
    let (mut max_dist, mut split) = (0.0, (last - first + 1) / 2 + first);
    // upstream initializes split to (n)/2 relative index then overwrites with absolute i
    split = (last - first + 1) / 2;
    for i in (first + 1)..last {
        let dist = { let v = sub(bezier_ii(3, curve, u[i - first]), d[i]); dot(v, v) };
        if dist >= max_dist { max_dist = dist; split = i; } }
    (max_dist, split) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FitCurveWrapper { pub vertices: Vec<Vector2> }
impl FitCurveWrapper {
    pub fn draw_bezier_curve(&mut self, curve: &[Vector2; 4]) { self.vertices.extend_from_slice(curve); }
    pub fn fit_curve(&mut self, data: &[Vector2], error: f64) -> Vec<Vector2> {
        if data.len() >= 2 {
            let t1 = compute_left_tangent(data, 0);
            let t2 = compute_right_tangent(data, data.len() - 1);
            self.fit_cubic(data, 0, data.len() - 1, t1, t2, error); }
        self.vertices.clone() }
    fn fit_cubic(&mut self, d: &[Vector2], first: usize, last: usize,
                 that1: Vector2, that2: Vector2, error: f64) {
        let n = last - first + 1;
        if n == 2 { let dist = length(sub(d[last], d[first])) / 3.0;
            self.draw_bezier_curve(&[d[first], add(d[first], scale(that1, dist)),
                add(d[last], scale(that2, dist)), d[last]]); return; }
        let mut u = chord_length_parameterize(d, first, last);
        let mut curve = generate_bezier(d, first, last, &u, that1, that2);
        let (mut max_err, mut split) = compute_max_error(d, first, last, &curve, &u);
        if max_err < error { self.draw_bezier_curve(&curve); return; }
        if max_err < error * error {
            for _ in 0..4 {
                u = (first..=last).map(|i| newton_raphson_root_find(&curve, d[i], u[i - first])).collect();
                curve = generate_bezier(d, first, last, &u, that1, that2);
                let (e, s) = compute_max_error(d, first, last, &curve, &u);
                max_err = e; split = s;
                if max_err < error { self.draw_bezier_curve(&curve); return; } } }
        let tc = compute_center_tangent(d, split);
        self.fit_cubic(d, first, split, that1, tc, error);
        self.fit_cubic(d, split, last, scale(tc, -1.0), that2, error); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert!((b0(0.5) + b1(0.5) + b2(0.5) + b3(0.5) - 1.0).abs() < 1e-12);
        assert_eq!(bezier_ii(3, &[[0.0,0.0],[0.0,1.0],[1.0,1.0],[1.0,0.0]], 0.5), [0.5, 0.75]);
        let line: Vec<Vector2> = (0..5).map(|i| [i as f64, 0.0]).collect();
        assert_eq!(chord_length_parameterize(&line, 0, 4), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        let mut w = FitCurveWrapper::default();
        let out = w.fit_curve(&line, 4.0);
        assert_eq!(out.len() % 4, 0); assert_eq!(out[0], [0.0, 0.0]);
        assert_eq!(*out.last().unwrap(), [4.0, 0.0]);
        let mut w2 = FitCurveWrapper::default();
        assert_eq!(w2.fit_curve(&[[0.0,0.0],[3.0,0.0]], 1.0).len(), 4); } }
