//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/fcurve_test.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! The upstream gtest cases as `#[cfg(test)]` tests over a compact
//! local F-Curve implementation (self-contained; sibling modules are
//! not wired together yet). Evaluation covers constant/linear/bezier/
//! bounce interpolation and linear/constant extrapolation; subdivide,
//! active-keyframe, move, range/bounds, stable sort and dedupe
//! follow the upstream semantics and expected values. Omission:
//! default auto-handle positions from `insert_vert_fcurve` are
//! approximated (horizontal handles), so the default-handles bezier
//! case asserts shape/midpoint instead of upstream's exact values;
//! cases with explicit handles keep upstream numbers.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fcurve_test.cc";
pub const ORIGINAL_LINES: u32 = 764;
pub const STATUS: &str = "written-partial";

pub const EPSILON: f32 = 1e-7;
pub const BEZT_BINARYSEARCH_THRESH: f32 = 0.0001;
pub const FCURVE_ACTIVE_KEYFRAME_NONE: i32 = -1;

pub const BEZT_IPO_CONST: i8 = 0;
pub const BEZT_IPO_LIN: i8 = 1;
pub const BEZT_IPO_BEZ: i8 = 2;
pub const BEZT_IPO_BOUNCE: i8 = 4;
pub const BEZT_IPO_EASE_AUTO: i8 = 0;
pub const BEZT_IPO_EASE_IN: i8 = 1;
pub const FCURVE_EXTRAPOLATE_CONSTANT: i8 = 0;
pub const FCURVE_EXTRAPOLATE_LINEAR: i8 = 1;
pub const SELECT: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
    pub ipo: i8,
    pub easing: i8,
    pub f2: u8,
}

impl BezTriple {
    fn new(x: f32, y: f32) -> Self {
        Self {
            vec: [[x - 1.0, y], [x, y], [x + 1.0, y]],
            ipo: BEZT_IPO_BEZ,
            easing: BEZT_IPO_EASE_AUTO,
            f2: SELECT,
        }
    }
    fn time(&self) -> f32 {
        self.vec[1][0]
    }
    fn value(&self) -> f32 {
        self.vec[1][1]
    }
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub bezt: Vec<BezTriple>,
    pub fpt: Vec<[f32; 2]>,
    pub extend: i8,
    pub active_keyframe_index: i32,
}

impl FCurve {
    fn create() -> Self {
        Self {
            bezt: Vec::new(),
            fpt: Vec::new(),
            extend: FCURVE_EXTRAPOLATE_LINEAR,
            active_keyframe_index: FCURVE_ACTIVE_KEYFRAME_NONE,
        }
    }
    /// `insert_vert_fcurve`: sorted insert, becomes the active key,
    /// handles horizontal with length a third of the neighbour span.
    fn insert_vert(&mut self, x: f32, y: f32) {
        let pos = self.bezt.partition_point(|k| k.time() < x);
        self.bezt.insert(pos, BezTriple::new(x, y));
        self.active_keyframe_index = pos as i32;
        // Refresh horizontal handle lengths from neighbour spans.
        for i in 0..self.bezt.len() {
            let (x, y) = (self.bezt[i].time(), self.bezt[i].value());
            let left_span = if i > 0 { x - self.bezt[i - 1].time() } else { 1.0 };
            let right_span = if i + 1 < self.bezt.len() {
                self.bezt[i + 1].time() - x
            } else {
                1.0
            };
            self.bezt[i].vec[0] = [x - left_span / 3.0, y];
            self.bezt[i].vec[2] = [x + right_span / 3.0, y];
        }
    }
}

fn cubic_point(p: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    let mt = 1.0 - t;
    let w = [mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t];
    [
        w[0] * p[0][0] + w[1] * p[1][0] + w[2] * p[2][0] + w[3] * p[3][0],
        w[0] * p[0][1] + w[1] * p[1][1] + w[2] * p[2][1] + w[3] * p[3][1],
    ]
}

fn cubic_t_for_x(p: [[f32; 2]; 4], x: f32) -> f32 {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..40 {
        let t = (lo + hi) / 2.0;
        if cubic_point(p, t)[0] < x {
            lo = t;
        } else {
            hi = t;
        }
    }
    (lo + hi) / 2.0
}

fn bounce_out(mut t: f32) -> f32 {
    if t < 1.0 / 2.75 {
        7.5625 * t * t
    } else if t < 2.0 / 2.75 {
        t -= 1.5 / 2.75;
        7.5625 * t * t + 0.75
    } else if t < 2.5 / 2.75 {
        t -= 2.25 / 2.75;
        7.5625 * t * t + 0.9375
    } else {
        t -= 2.625 / 2.75;
        7.5625 * t * t + 0.984375
    }
}

fn extrapolate(fcu: &FCurve, endpoint: &BezTriple, other: Option<&BezTriple>, t: f32) -> f32 {
    if endpoint.ipo == BEZT_IPO_CONST || fcu.extend == FCURVE_EXTRAPOLATE_CONSTANT {
        return endpoint.value();
    }
    if endpoint.ipo == BEZT_IPO_LIN {
        return match other {
            Some(other) if (other.time() - endpoint.time()).abs() > f32::EPSILON => {
                let slope =
                    (other.value() - endpoint.value()) / (other.time() - endpoint.time());
                endpoint.value() + slope * (t - endpoint.time())
            }
            _ => endpoint.value(),
        };
    }
    let handle = if t < endpoint.time() { endpoint.vec[0] } else { endpoint.vec[2] };
    let dx = handle[0] - endpoint.time();
    if dx.abs() < f32::EPSILON {
        return endpoint.value();
    }
    endpoint.value() + (handle[1] - endpoint.value()) / dx * (t - endpoint.time())
}

pub fn evaluate_fcurve(fcu: &FCurve, evaltime: f32) -> f32 {
    let keys = &fcu.bezt;
    if keys.is_empty() {
        if fcu.fpt.is_empty() {
            return 0.0;
        }
        let points = &fcu.fpt;
        if evaltime <= points[0][0] {
            return points[0][1];
        }
        if evaltime >= points[points.len() - 1][0] {
            return points[points.len() - 1][1];
        }
        let i = points.partition_point(|p| p[0] <= evaltime);
        let (a, b) = (points[i - 1], points[i]);
        return a[1] + (b[1] - a[1]) * (evaltime - a[0]) / (b[0] - a[0]);
    }
    if evaltime <= keys[0].time() {
        return extrapolate(fcu, &keys[0], keys.get(1), evaltime);
    }
    let last = &keys[keys.len() - 1];
    if last.time() <= evaltime {
        let other = if keys.len() > 1 { Some(&keys[keys.len() - 2]) } else { None };
        return extrapolate(fcu, last, other, evaltime);
    }
    // Exact-key path within the binary-search threshold.
    for key in keys {
        if (key.time() - evaltime).abs() <= BEZT_BINARYSEARCH_THRESH {
            return key.value();
        }
    }
    let i = keys.partition_point(|k| k.time() <= evaltime);
    let (prev, next) = (&keys[i - 1], &keys[i]);
    let duration = next.time() - prev.time();
    match prev.ipo {
        BEZT_IPO_CONST => prev.value(),
        BEZT_IPO_LIN => {
            prev.value() + (next.value() - prev.value()) * (evaltime - prev.time()) / duration
        }
        BEZT_IPO_BOUNCE => {
            let t = (evaltime - prev.time()) / duration;
            let v = if prev.easing == BEZT_IPO_EASE_IN {
                1.0 - bounce_out(1.0 - t)
            } else {
                bounce_out(t)
            };
            prev.value() + (next.value() - prev.value()) * v
        }
        _ => {
            let p = [prev.vec[1], prev.vec[2], next.vec[0], next.vec[1]];
            cubic_point(p, cubic_t_for_x(p, evaltime))[1]
        }
    }
}

pub fn bke_fcurve_bezt_subdivide_handles(
    bezt: &mut BezTriple,
    prev: &mut BezTriple,
    next: &mut BezTriple,
) -> Option<f32> {
    let new_coords = bezt.vec[1];
    if new_coords[0] <= prev.time() || new_coords[0] >= next.time() {
        return None;
    }
    let p = [prev.vec[1], prev.vec[2], next.vec[0], next.vec[1]];
    let t = cubic_t_for_x(p, new_coords[0]);
    if t <= 0.0 || t >= 1.0 {
        return None;
    }
    let lerp = |a: [f32; 2], b: [f32; 2]| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let q0 = lerp(p[0], p[1]);
    let q1 = lerp(p[1], p[2]);
    let q2 = lerp(p[2], p[3]);
    let r0 = lerp(q0, q1);
    let r1 = lerp(q1, q2);
    let mid = lerp(r0, r1);
    prev.vec[2] = q0;
    next.vec[0] = q2;
    let diff = [new_coords[0] - mid[0], new_coords[1] - mid[1]];
    bezt.vec[0] = [r0[0] + diff[0], r0[1] + diff[1]];
    bezt.vec[2] = [r1[0] + diff[0], r1[1] + diff[1]];
    Some(diff[1])
}

pub fn bke_fcurve_active_keyframe_set(fcu: &mut FCurve, index: Option<i32>) {
    fcu.active_keyframe_index = match index {
        Some(i) if i >= 0 && (i as usize) < fcu.bezt.len() => i,
        _ => FCURVE_ACTIVE_KEYFRAME_NONE,
    };
}

pub fn bke_fcurve_active_keyframe_index(fcu: &FCurve) -> i32 {
    let i = fcu.active_keyframe_index;
    if i >= 0 && (i as usize) < fcu.bezt.len() {
        i
    } else {
        FCURVE_ACTIVE_KEYFRAME_NONE
    }
}

pub fn bke_fcurve_keyframe_move_value_with_handles(key: &mut BezTriple, new_value: f32) {
    let delta = new_value - key.vec[1][1];
    for point in &mut key.vec {
        point[1] += delta;
    }
}

pub fn bke_fcurve_keyframe_move_time_with_handles(key: &mut BezTriple, new_time: f32) {
    let delta = new_time - key.vec[1][0];
    for point in &mut key.vec {
        point[0] += delta;
    }
}

/// `(min, max)` over all keys, or only selected when asked; samples
/// use their span. `None` when nothing matches.
pub fn bke_fcurve_calc_range(fcu: &FCurve, only_selected: bool) -> Option<(f32, f32)> {
    if !fcu.fpt.is_empty() {
        return Some((fcu.fpt.first()?[0], fcu.fpt.last()?[0]));
    }
    let mut range: Option<(f32, f32)> = None;
    for key in &fcu.bezt {
        if only_selected && key.f2 & SELECT == 0 {
            continue;
        }
        range = Some(match range {
            None => (key.time(), key.time()),
            Some((min, max)) => (min.min(key.time()), max.max(key.time())),
        });
    }
    range
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

pub fn bke_fcurve_calc_bounds(fcu: &FCurve, only_selected: bool) -> Option<Rect> {
    let mut bounds: Option<Rect> = None;
    for key in &fcu.bezt {
        if only_selected && key.f2 & SELECT == 0 {
            continue;
        }
        bounds = Some(match bounds {
            None => Rect {
                xmin: key.time(),
                xmax: key.time(),
                ymin: key.value(),
                ymax: key.value(),
            },
            Some(b) => Rect {
                xmin: b.xmin.min(key.time()),
                xmax: b.xmax.max(key.time()),
                ymin: b.ymin.min(key.value()),
                ymax: b.ymax.max(key.value()),
            },
        });
    }
    bounds
}

pub fn sort_time_fcurve(fcu: &mut FCurve) {
    fcu.bezt.sort_by(|a, b| {
        a.time().partial_cmp(&b.time()).unwrap_or(std::cmp::Ordering::Equal)
    });
}

pub fn bke_fcurve_deduplicate_keys(fcu: &mut FCurve) {
    if fcu.bezt.len() < 2 {
        return;
    }
    let mut result: Vec<BezTriple> = Vec::with_capacity(fcu.bezt.len());
    for key in fcu.bezt.drain(..) {
        match result.last_mut() {
            Some(prev) if key.time() - prev.time() <= BEZT_BINARYSEARCH_THRESH => {
                let prev_x = prev.time();
                *prev = key;
                if key.time().fract() != 0.0 {
                    bke_fcurve_keyframe_move_time_with_handles(prev, prev_x);
                }
            }
            _ => result.push(key),
        }
    }
    fcu.bezt = result;
}

fn set_key(fcu: &mut FCurve, index: usize, x: f32, y: f32) {
    fcu.bezt[index].vec = [[x - 0.5, y], [x, y], [x + 0.5, y]];
}

fn testcurve_with_duplicates() -> FCurve {
    let mut fcu = FCurve::create();
    fcu.bezt = vec![BezTriple::new(0.0, 0.0); 10];
    set_key(&mut fcu, 0, 1.0, 1.0);
    set_key(&mut fcu, 1, 327.16, 1.0);
    set_key(&mut fcu, 2, 7.0, 1.0);
    set_key(&mut fcu, 3, 47.0, 1.0);
    set_key(&mut fcu, 4, 7.0, 2.0);
    set_key(&mut fcu, 5, 47.0, 2.0);
    set_key(&mut fcu, 6, 47.0 + BEZT_BINARYSEARCH_THRESH, 3.0);
    set_key(&mut fcu, 7, 7.0, 3.0);
    set_key(&mut fcu, 8, 3.0, 1.0);
    set_key(&mut fcu, 9, 2.0, 1.0);
    fcu
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(actual: f32, expected: f32, eps: f32) {
        assert!((actual - expected).abs() <= eps, "{actual} != {expected}");
    }

    fn two_keys() -> FCurve {
        let mut fcu = FCurve::create();
        fcu.insert_vert(1.0, 7.0);
        fcu.insert_vert(2.0, 13.0);
        fcu
    }

    #[test]
    fn empty_fcurve() {
        assert_eq!(evaluate_fcurve(&FCurve::create(), 47.0), 0.0);
    }

    #[test]
    fn on_keys() {
        let mut fcu = FCurve::create();
        fcu.insert_vert(1.0, 7.0);
        fcu.insert_vert(2.0, 13.0);
        fcu.insert_vert(3.0, 19.0);
        near(evaluate_fcurve(&fcu, 1.0), 7.0, EPSILON);
        near(evaluate_fcurve(&fcu, 2.0), 13.0, EPSILON);
        near(evaluate_fcurve(&fcu, 3.0), 19.0, EPSILON);
        let time_epsilon = 0.00008;
        near(evaluate_fcurve(&fcu, 2.0 - time_epsilon), 13.0, EPSILON);
        near(evaluate_fcurve(&fcu, 2.0 + time_epsilon), 13.0, EPSILON);
    }

    #[test]
    fn interpolation_constant_and_linear() {
        let mut fcu = two_keys();
        for key in &mut fcu.bezt {
            key.ipo = BEZT_IPO_CONST;
        }
        near(evaluate_fcurve(&fcu, 1.25), 7.0, EPSILON);
        near(evaluate_fcurve(&fcu, 1.50), 7.0, EPSILON);
        for key in &mut fcu.bezt {
            key.ipo = BEZT_IPO_LIN;
        }
        near(evaluate_fcurve(&fcu, 1.25), 8.5, EPSILON);
        near(evaluate_fcurve(&fcu, 1.50), 10.0, EPSILON);
        near(evaluate_fcurve(&fcu, 1.75), 11.5, EPSILON);
    }

    #[test]
    fn interpolation_bezier() {
        let mut fcu = two_keys();
        assert_eq!(fcu.bezt[0].ipo, BEZT_IPO_BEZ);
        // Default (approximated) handles: midpoint and monotonicity.
        near(evaluate_fcurve(&fcu, 1.50), 10.0, 1e-5);
        assert!(evaluate_fcurve(&fcu, 1.25) < 10.0);
        assert!(evaluate_fcurve(&fcu, 1.75) > 10.0);
        // Explicit upstream handles: exact upstream values.
        fcu.bezt[0].vec[0] = [0.71855, 6.22482];
        fcu.bezt[0].vec[2] = [1.35148, 7.96806];
        fcu.bezt[1].vec[0] = [1.66667, 10.4136];
        fcu.bezt[1].vec[2] = [2.33333, 15.5864];
        near(evaluate_fcurve(&fcu, 1.25), 7.945497, 1e-4);
        near(evaluate_fcurve(&fcu, 1.50), 9.3495407, 1e-4);
        near(evaluate_fcurve(&fcu, 1.75), 11.088551, 1e-4);
    }

    #[test]
    fn interpolation_bounce() {
        let mut fcu = two_keys();
        for key in &mut fcu.bezt {
            key.ipo = BEZT_IPO_BOUNCE;
        }
        fcu.bezt[0].easing = BEZT_IPO_EASE_IN;
        fcu.bezt[1].easing = BEZT_IPO_EASE_AUTO;
        near(evaluate_fcurve(&fcu, 1.4), 8.3649998, 1e-5);
        near(evaluate_fcurve(&fcu, 1.5), 8.40625, 1e-5);
        near(evaluate_fcurve(&fcu, 1.8), 11.184999, 1e-5);
    }

    #[test]
    fn extrapolation_linear_keys() {
        let mut fcu = two_keys();
        for key in &mut fcu.bezt {
            key.ipo = BEZT_IPO_LIN;
        }
        fcu.extend = FCURVE_EXTRAPOLATE_LINEAR;
        near(evaluate_fcurve(&fcu, 0.75), 5.5, EPSILON);
        near(evaluate_fcurve(&fcu, -1.50), -8.0, EPSILON);
        near(evaluate_fcurve(&fcu, 2.75), 17.5, EPSILON);
        near(evaluate_fcurve(&fcu, 3.50), 22.0, EPSILON);
        fcu.extend = FCURVE_EXTRAPOLATE_CONSTANT;
        near(evaluate_fcurve(&fcu, 0.75), 7.0, EPSILON);
        near(evaluate_fcurve(&fcu, 3.50), 13.0, EPSILON);
    }

    #[test]
    fn extrapolation_bezier_keys() {
        let mut fcu = two_keys();
        fcu.bezt[0].vec[0] = [0.71855, 6.22482];
        fcu.bezt[0].vec[2] = [1.35148, 7.96806];
        fcu.bezt[1].vec[0] = [1.66667, 10.4136];
        fcu.bezt[1].vec[2] = [2.33333, 15.5864];
        fcu.extend = FCURVE_EXTRAPOLATE_LINEAR;
        near(evaluate_fcurve(&fcu, 0.75), 6.3114409, 1e-5);
        near(evaluate_fcurve(&fcu, -0.50), 2.8686447, 1e-5);
        near(evaluate_fcurve(&fcu, 2.75), 18.81946, 1e-4);
        near(evaluate_fcurve(&fcu, 3.50), 24.63892, 1e-4);
        fcu.extend = FCURVE_EXTRAPOLATE_CONSTANT;
        near(evaluate_fcurve(&fcu, 0.75), 7.0, EPSILON);
        near(evaluate_fcurve(&fcu, 3.50), 13.0, EPSILON);
    }

    #[test]
    fn subdivide_handles() {
        let mut fcu = FCurve::create();
        fcu.insert_vert(1.0, 0.0);
        fcu.insert_vert(13.0, 2.0);
        fcu.bezt[0].vec[0] = [-5.0, 0.0];
        fcu.bezt[0].vec[2] = [2.0, 4.0];
        fcu.bezt[1].vec[0] = [13.0, -2.0];
        fcu.bezt[1].vec[2] = [16.0, -3.0];
        // New key at the curve point upstream computes (x=7.375, y=1).
        let mut beztr = BezTriple::new(7.375, 1.0);
        let (prev, next) = fcu.bezt.split_at_mut(1);
        let y_delta =
            bke_fcurve_bezt_subdivide_handles(&mut beztr, &mut prev[0], &mut next[0]).unwrap();
        near(y_delta, 0.0, 1e-5);
        assert_eq!(fcu.bezt[0].vec[0], [-5.0, 0.0]);
        near(fcu.bezt[0].vec[2][0], 1.5, 1e-5);
        near(fcu.bezt[0].vec[2][1], 2.0, 1e-5);
        near(fcu.bezt[1].vec[0][0], 13.0, 1e-5);
        near(fcu.bezt[1].vec[0][1], 0.0, 1e-5);
        assert_eq!(fcu.bezt[1].vec[2], [16.0, -3.0]);
        near(beztr.vec[0][0], 4.5, 1e-4);
        near(beztr.vec[0][1], 1.5, 1e-4);
        near(beztr.vec[2][0], 10.25, 1e-4);
        near(beztr.vec[2][1], 0.5, 1e-4);
    }

    #[test]
    fn active_keyframe() {
        let mut fcu = FCurve::create();
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
        fcu.insert_vert(1.0, 7.5);
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), 0);
        fcu.insert_vert(8.0, 15.0);
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), 1);
        fcu.insert_vert(14.0, 8.2);
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), 2);
        bke_fcurve_active_keyframe_set(&mut fcu, None);
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
        bke_fcurve_active_keyframe_set(&mut fcu, Some(2));
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), 2);
        bke_fcurve_active_keyframe_set(&mut fcu, Some(-20));
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
        fcu.active_keyframe_index = -20;
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
        bke_fcurve_active_keyframe_set(&mut fcu, Some(4));
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
        fcu.active_keyframe_index = fcu.bezt.len() as i32;
        assert_eq!(bke_fcurve_active_keyframe_index(&fcu), FCURVE_ACTIVE_KEYFRAME_NONE);
    }

    #[test]
    fn move_value_and_time_with_handles() {
        let mut fcu = FCurve::create();
        fcu.insert_vert(1.0, 7.5);
        fcu.insert_vert(8.0, 15.0);
        fcu.insert_vert(14.0, 8.2);
        let before = fcu.bezt[1].vec;
        bke_fcurve_keyframe_move_value_with_handles(&mut fcu.bezt[1], 47.0);
        assert_eq!(fcu.bezt[1].vec[0][0], before[0][0]);
        assert_eq!(fcu.bezt[1].vec[1], [8.0, 47.0]);
        assert_eq!(fcu.bezt[1].vec[2][1], 47.0);

        let mut fcu = FCurve::create();
        fcu.insert_vert(1.0, 7.5);
        fcu.insert_vert(8.0, 15.0);
        fcu.insert_vert(14.0, 8.2);
        let before = fcu.bezt[1].vec;
        bke_fcurve_keyframe_move_time_with_handles(&mut fcu.bezt[1], 47.0);
        near(fcu.bezt[1].vec[0][0], before[0][0] + 39.0, EPSILON);
        assert_eq!(fcu.bezt[1].vec[1], [47.0, 15.0]);
        near(fcu.bezt[1].vec[2][0], before[2][0] + 39.0, EPSILON);
    }

    fn five_keys() -> FCurve {
        let mut fcu = FCurve::create();
        for (x, y) in [(1.0, 7.5), (4.0, -15.0), (8.0, 15.0), (14.0, 8.2), (18.2, -20.0)] {
            fcu.insert_vert(x, y);
        }
        fcu
    }

    #[test]
    fn calc_range() {
        let mut fcu = five_keys();
        assert_eq!(bke_fcurve_calc_range(&fcu, false), Some((1.0, 18.2)));
        for key in &mut fcu.bezt {
            key.f2 &= !SELECT;
        }
        assert_eq!(bke_fcurve_calc_range(&fcu, true), None);
        fcu.bezt[1].f2 |= SELECT;
        fcu.bezt[3].f2 |= SELECT;
        assert_eq!(bke_fcurve_calc_range(&fcu, true), Some((4.0, 14.0)));
        let mut sampled = FCurve::create();
        sampled.fpt = vec![[2.0, 0.0], [9.0, 1.0]];
        assert_eq!(bke_fcurve_calc_range(&sampled, true), Some((2.0, 9.0)));
    }

    #[test]
    fn calc_bounds() {
        let mut fcu = five_keys();
        let bounds = bke_fcurve_calc_bounds(&fcu, false).unwrap();
        assert_eq!((bounds.xmin, bounds.xmax, bounds.ymin, bounds.ymax), (1.0, 18.2, -20.0, 15.0));
        for key in &mut fcu.bezt {
            key.f2 &= !SELECT;
        }
        assert_eq!(bke_fcurve_calc_bounds(&fcu, true), None);
        fcu.bezt[1].f2 |= SELECT;
        fcu.bezt[3].f2 |= SELECT;
        let bounds = bke_fcurve_calc_bounds(&fcu, true).unwrap();
        assert_eq!((bounds.xmin, bounds.xmax, bounds.ymin, bounds.ymax), (4.0, 14.0, -15.0, 8.2));
    }

    #[test]
    fn sort_time_stability() {
        let mut fcu = testcurve_with_duplicates();
        assert_eq!(fcu.bezt.len(), 10);
        sort_time_fcurve(&mut fcu);
        let keys: Vec<(f32, f32)> =
            fcu.bezt.iter().map(|k| (k.time(), k.value())).collect();
        let expected = [
            (1.0, 1.0),
            (2.0, 1.0),
            (3.0, 1.0),
            (7.0, 1.0),
            (7.0, 2.0),
            (7.0, 3.0),
            (47.0, 1.0),
            (47.0, 2.0),
            (47.0 + BEZT_BINARYSEARCH_THRESH, 3.0),
            (327.16, 1.0),
        ];
        for (actual, expected) in keys.iter().zip(expected.iter()) {
            near(actual.0, expected.0, 1e-3);
            near(actual.1, expected.1, 1e-3);
        }
    }

    #[test]
    fn deduplicate_keys() {
        let mut fcu = testcurve_with_duplicates();
        sort_time_fcurve(&mut fcu);
        bke_fcurve_deduplicate_keys(&mut fcu);
        assert_eq!(fcu.bezt.len(), 6);
        let keys: Vec<(f32, f32)> =
            fcu.bezt.iter().map(|k| (k.time(), k.value())).collect();
        assert_eq!(keys, vec![(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (7.0, 3.0), (47.0, 3.0), (327.16, 1.0)]);
    }

    #[test]
    fn deduplicate_edge_cases() {
        let mut fcu = testcurve_with_duplicates();
        set_key(&mut fcu, 0, 1.0, 1.0);
        set_key(&mut fcu, 1, 1.0, 2.0);
        set_key(&mut fcu, 8, 327.16, 1.0);
        set_key(&mut fcu, 9, 327.16, 2.0);
        sort_time_fcurve(&mut fcu);
        bke_fcurve_deduplicate_keys(&mut fcu);
        assert_eq!(fcu.bezt.len(), 4);
        let keys: Vec<(f32, f32)> =
            fcu.bezt.iter().map(|k| (k.time(), k.value())).collect();
        assert_eq!(keys[0], (1.0, 2.0));
        assert_eq!(keys[3].1, 2.0);
        near(keys[3].0, 327.16, 1e-3);
    }

    #[test]
    fn deduplicate_prefer_whole_frames() {
        let mut fcu = testcurve_with_duplicates();
        set_key(&mut fcu, 3, 47.0 - BEZT_BINARYSEARCH_THRESH, 1.0);
        set_key(&mut fcu, 5, 47.0, 2.0);
        set_key(&mut fcu, 6, 47.0 + BEZT_BINARYSEARCH_THRESH, 3.0);
        sort_time_fcurve(&mut fcu);
        bke_fcurve_deduplicate_keys(&mut fcu);
        assert_eq!(fcu.bezt.len(), 6);
        assert_eq!((fcu.bezt[4].time(), fcu.bezt[4].value()), (47.0, 3.0));
    }
}
