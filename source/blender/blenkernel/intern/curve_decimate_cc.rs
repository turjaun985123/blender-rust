//! Bezier curve decimation: greedily remove knots whose removal
//! (refitting the neighbouring handles along their tangents by
//! least squares) introduces the least error, until an error bound
//! or a target knot count is reached.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_decimate.cc";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_AUTO_ANIM: u8 = 4;
pub const FLAG_SELECT: u8 = 1;
pub const FLAG_TEMP_TAG: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3],
    pub h1: u8,
    pub h2: u8,
    pub f2: u8,
}

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> (Vec3, f32) {
    let len = length(a);
    if len == 0.0 { ([0.0; 3], 0.0) } else { (scale(a, 1.0 / len), len) }
}

fn bezier_point(p: [Vec3; 4], t: f32) -> Vec3 {
    let s = 1.0 - t;
    let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    let mut out = [0.0; 3];
    for i in 0..4 {
        out = add(out, scale(p[i], w[i]));
    }
    out
}

/// Sampled points along the whole curve, `resolu` per segment.
fn sampled_points(bezt: &[BezTriple], resolu: usize, cyclic: bool) -> Vec<Vec3> {
    let n = bezt.len();
    if n == 0 { return Vec::new(); }
    let segments = if cyclic { n } else { n - 1 };
    let mut points = Vec::with_capacity(segments * resolu + 1);
    for i in 0..segments {
        let next = (i + 1) % n;
        let control = [bezt[i].vec[1], bezt[i].vec[2], bezt[next].vec[0], bezt[next].vec[1]];
        for s in 0..resolu {
            points.push(bezier_point(control, s as f32 / resolu as f32));
        }
    }
    if !cyclic {
        points.push(bezt[n - 1].vec[1]);
    }
    points
}

/// Fit a cubic through `points` with endpoint handles constrained to
/// the given tangent directions. Returns (max squared error,
/// [left handle factor, right handle factor]) where handle positions
/// are `points[0] + tan_l * f0` and `points[last] + tan_r * f1`.
pub fn knot_remove_error_value(tan_l: Vec3, tan_r: Vec3,
    points: &[Vec3]) -> (f32, [f32; 2]) {
    if points.len() < 2 {
        return (0.0, [0.0, 0.0]);
    }
    let (p0, pn) = (points[0], points[points.len() - 1]);
    // Least squares for the two handle factors.
    let (mut m00, mut m01, mut m11, mut rhs0, mut rhs1) = (0.0f32, 0.0, 0.0, 0.0, 0.0);
    let count = points.len() - 1;
    for (i, point) in points.iter().enumerate() {
        let t = i as f32 / count as f32;
        let s = 1.0 - t;
        let b1 = 3.0 * s * s * t;
        let b2 = 3.0 * s * t * t;
        let base = add(scale(p0, s * s * s + b1), scale(pn, b2 + t * t * t));
        let residual = sub(*point, base);
        let u = scale(tan_l, b1);
        let v = scale(tan_r, b2);
        m00 += dot(u, u);
        m01 += dot(u, v);
        m11 += dot(v, v);
        rhs0 += dot(u, residual);
        rhs1 += dot(v, residual);
    }
    let det = m00 * m11 - m01 * m01;
    let factors = if det.abs() < 1.0e-12 {
        [0.0, 0.0]
    } else {
        [(rhs0 * m11 - rhs1 * m01) / det, (m00 * rhs1 - m01 * rhs0) / det]
    };
    let control = [p0, add(p0, scale(tan_l, factors[0])),
        add(pn, scale(tan_r, factors[1])), pn];
    let mut error_sq = 0.0f32;
    for (i, point) in points.iter().enumerate() {
        let t = i as f32 / count as f32;
        let diff = sub(bezier_point(control, t), *point);
        error_sq = error_sq.max(dot(diff, diff));
    }
    (error_sq, factors)
}

#[derive(Clone, Debug)]
struct Knot {
    point_index: usize,
    tan: [Vec3; 2],
    handles: [f32; 2],
    can_remove: bool,
    is_removed: bool,
}

fn handle_update(handle: &mut u8, opposite: &mut u8) {
    if *handle == HD_VECT {
        *handle = HD_FREE;
    } else if matches!(*handle, HD_AUTO | HD_AUTO_ANIM) {
        *handle = HD_ALIGN;
    }
    if matches!(*opposite, HD_AUTO | HD_AUTO_ANIM) {
        *opposite = HD_ALIGN;
    }
}

/// Decimate in place: removed knots are tagged with `flag_set` in
/// `f2` (the caller removes them), surviving neighbours get refitted
/// handles. Returns the remaining knot count.
pub fn decimate_bezt_array(bezt: &mut [BezTriple], resolu: usize, cyclic: bool,
    flag_test: u8, flag_set: u8, error_sq_max: f32, target_len: usize) -> usize {
    let n = bezt.len();
    if n == 0 { return 0; }
    let resolu = resolu.max(1);
    let points = sampled_points(bezt, resolu, cyclic);
    let points_len = points.len();
    // Doubled points let cyclic spans wrap by index arithmetic.
    let doubled: Vec<Vec3> = if cyclic {
        points.iter().chain(points.iter()).copied().collect()
    } else {
        points.clone()
    };

    let mut knots: Vec<Knot> = (0..n).map(|i| {
        let (tan0, len0) = normalize(sub(bezt[i].vec[0], bezt[i].vec[1]));
        let (tan1, len1) = normalize(sub(bezt[i].vec[1], bezt[i].vec[2]));
        Knot {
            point_index: i * resolu,
            tan: [tan0, tan1],
            handles: [len0, -len1],
            can_remove: bezt[i].f2 & flag_test != 0,
            is_removed: false,
        }
    }).collect();
    if !cyclic {
        knots[0].can_remove = false;
        knots[n - 1].can_remove = false;
    }

    // Doubly-linked alive list over knot indices.
    let mut prev: Vec<Option<usize>> = (0..n)
        .map(|i| if i > 0 { Some(i - 1) } else if cyclic { Some(n - 1) } else { None })
        .collect();
    let mut next: Vec<Option<usize>> = (0..n)
        .map(|i| if i + 1 < n { Some(i + 1) } else if cyclic { Some(0) } else { None })
        .collect();

    let removal_cost = |knots: &[Knot], prev: &[Option<usize>],
        next: &[Option<usize>], i: usize| -> Option<(f32, [f32; 2])> {
        let (p, q) = (prev[i]?, next[i]?);
        if p == q && !cyclic { return None; }
        let start = knots[p].point_index;
        let mut end = knots[q].point_index;
        if end <= start {
            end += points_len;
        }
        if end >= doubled.len() { return None; }
        let (cost, factors) = knot_remove_error_value(
            knots[p].tan[1], knots[q].tan[0], &doubled[start..=end]);
        (cost < error_sq_max).then_some((cost, factors))
    };

    let mut remaining = n;
    while remaining > target_len.max(1) {
        // Pick the cheapest removable knot (heap equivalent).
        let mut best: Option<(usize, f32, [f32; 2])> = None;
        for i in 0..n {
            if knots[i].is_removed || !knots[i].can_remove { continue; }
            if let Some((cost, factors)) = removal_cost(&knots, &prev, &next, i) {
                if best.as_ref().is_none_or(|(_, c, _)| cost < *c) {
                    best = Some((i, cost, factors));
                }
            }
        }
        let Some((i, _, factors)) = best else { break };
        let (p, q) = (prev[i].expect("prev"), next[i].expect("next"));
        knots[p].handles[1] = factors[0];
        knots[q].handles[0] = factors[1];
        next[p] = Some(q);
        prev[q] = Some(p);
        knots[i].is_removed = true;
        remaining -= 1;
    }

    for i in 0..n {
        if knots[i].is_removed {
            bezt[i].f2 |= flag_set;
            continue;
        }
        bezt[i].f2 &= !flag_set;
        if cyclic || i > 0 {
            let i_prev = if i > 0 { i - 1 } else { n - 1 };
            if knots[i_prev].is_removed {
                bezt[i].vec[0] = add(bezt[i].vec[1],
                    scale(knots[i].tan[0], knots[i].handles[0]));
                let (mut h1, mut h2) = (bezt[i].h1, bezt[i].h2);
                handle_update(&mut h1, &mut h2);
                bezt[i].h1 = h1;
                bezt[i].h2 = h2;
            }
        }
        if cyclic || i + 1 < n {
            let i_next = if i + 1 < n { i + 1 } else { 0 };
            if knots[i_next].is_removed {
                bezt[i].vec[2] = add(bezt[i].vec[1],
                    scale(knots[i].tan[1], knots[i].handles[1]));
                let (mut h2, mut h1) = (bezt[i].h2, bezt[i].h1);
                handle_update(&mut h2, &mut h1);
                bezt[i].h2 = h2;
                bezt[i].h1 = h1;
            }
        }
    }
    remaining
}

/// Decimate a NURB's Bezier points (selected ones are removable),
/// physically removing tagged points.
pub fn decimate_nurb(bezt: &mut Vec<BezTriple>, resolu: usize, cyclic: bool,
    error_sq_max: f32, target_len: usize) {
    let dst_len = decimate_bezt_array(bezt, resolu, cyclic,
        FLAG_SELECT, FLAG_TEMP_TAG, error_sq_max, target_len);
    if dst_len == bezt.len() {
        return;
    }
    bezt.retain(|b| b.f2 & FLAG_TEMP_TAG == 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn straight(count: usize) -> Vec<BezTriple> {
        (0..count).map(|i| {
            let x = i as f32;
            BezTriple {
                vec: [[x - 0.33, 0.0, 0.0], [x, 0.0, 0.0], [x + 0.33, 0.0, 0.0]],
                h1: HD_AUTO, h2: HD_AUTO, f2: FLAG_SELECT,
            }
        }).collect()
    }
    #[test]
    fn straight_line_decimates_to_endpoints() {
        let mut bezt = straight(6);
        let remaining = decimate_bezt_array(&mut bezt, 4, false,
            FLAG_SELECT, FLAG_TEMP_TAG, 1.0, 2);
        assert_eq!(remaining, 2);
        assert_eq!(bezt[0].f2 & FLAG_TEMP_TAG, 0);
        assert_eq!(bezt[5].f2 & FLAG_TEMP_TAG, 0);
        let mut nurb = straight(6);
        decimate_nurb(&mut nurb, 4, false, 1.0, 2);
        assert_eq!(nurb.len(), 2);
    }
    #[test]
    fn tight_error_bound_keeps_knots() {
        let mut bezt: Vec<BezTriple> = (0..5).map(|i| {
            let x = i as f32;
            let y = (x * 1.5).sin();
            BezTriple {
                vec: [[x - 0.33, y, 0.0], [x, y, 0.0], [x + 0.33, y, 0.0]],
                h1: HD_FREE, h2: HD_FREE, f2: FLAG_SELECT,
            }
        }).collect();
        let remaining = decimate_bezt_array(&mut bezt, 8, false,
            FLAG_SELECT, FLAG_TEMP_TAG, 1.0e-9, 2);
        assert_eq!(remaining, 5);
    }
    #[test]
    fn fit_error_for_line_is_zero() {
        let points: Vec<Vec3> = (0..=4).map(|i| [i as f32, 0.0, 0.0]).collect();
        let (error, factors) = knot_remove_error_value(
            [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], &points);
        assert!(error < 1e-10, "{error}");
        // Handles point back along the line from each endpoint.
        assert!(factors[0] < 0.0 && factors[1] < 0.0);
    }
}
