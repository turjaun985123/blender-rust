// Port of upstream Blender file `source/blender/blenlib/tests/BLI_convexhull_2d_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_convexhull_2d_test.cc";
pub const ORIGINAL_LINES: u32 = 576;
pub const STATUS: &str = "written";

// ---- local subject: convex hull 2D + AABB fit (rotating calipers) ----
pub type Float2 = [f32; 2];
fn cross(o: Float2, a: Float2, b: Float2) -> f64 {
    (a[0] as f64 - o[0] as f64) * (b[1] as f64 - o[1] as f64)
        - (a[1] as f64 - o[1] as f64) * (b[0] as f64 - o[0] as f64)
}
pub fn cross_tri_v2(a: Float2, b: Float2, c: Float2) -> f32 {
    // (b-a) x (c-b)
    (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
}
pub fn cross_poly_v2(points: &[Float2]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum
}
/// Returns hull point indices, CCW, starting at the lowest point
/// (smallest y, then smallest x). Collinear interior points excluded.
pub fn convexhull_2d(points: &[Float2]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..points.len()).collect();
    idx.sort_by(|&a, &b| {
        points[a][0].partial_cmp(&points[b][0]).unwrap()
            .then(points[a][1].partial_cmp(&points[b][1]).unwrap())
    });
    idx.dedup_by(|a, b| points[*a] == points[*b]);
    if idx.len() <= 1 { return idx; }
    let mut lower: Vec<usize> = Vec::new();
    for &i in &idx {
        while lower.len() >= 2
            && cross(points[lower[lower.len() - 2]], points[lower[lower.len() - 1]], points[i]) <= 0.0 {
            lower.pop();
        }
        lower.push(i);
    }
    let mut upper: Vec<usize> = Vec::new();
    for &i in idx.iter().rev() {
        while upper.len() >= 2
            && cross(points[upper[upper.len() - 2]], points[upper[upper.len() - 1]], points[i]) <= 0.0 {
            upper.pop();
        }
        upper.push(i);
    }
    lower.pop();
    upper.pop();
    let mut hull = lower;
    hull.extend(upper);
    // Rotate to start at lowest (y, then x).
    if let Some(pos) = hull.iter().enumerate().min_by(|(_, &a), (_, &b)| {
        points[a][1].partial_cmp(&points[b][1]).unwrap()
            .then(points[a][0].partial_cmp(&points[b][0]).unwrap())
    }).map(|(i, _)| i) {
        hull.rotate_left(pos);
    }
    hull
}
pub fn convexhull_2d_as_array(points: &[Float2]) -> Vec<Float2> {
    convexhull_2d(points).iter().map(|&i| points[i]).collect()
}
/// Angle (radians) rotating points into a minimum-area AABB.
/// Mirrors upstream `convexhull_aabb_fit_hull_2d` (brute-force form):
/// the candidate is the normalized hull edge itself as `(sin, cos)`,
/// bounds use `sincos_rotate_cw_x/y`, and all arithmetic is `f32`.
/// Both details are load-bearing for the exact-angle tests: `f32`
/// area quantization makes mathematically tied edges (regular
/// octagon, near-duplicates at any scale) compare exactly equal, so
/// strict `<` keeps the first (smallest hull index) edge, matching
/// upstream's index tie-break. Computing areas in `f64`, or
/// normalizing the angle modulo pi, picks a different tied edge and
/// returns e.g. 22.5/-45 degrees where upstream returns 67.5/90.
/// The returned angle is `atan2(sin, cos)`, full quadrant, as upstream.
pub fn convexhull_aabb_fit_points_2d(points: &[Float2]) -> f32 {
    let hull = convexhull_2d_as_array(points);
    if hull.len() < 2 { return 0.0; }
    let mut best_angle = 0.0f32;
    let mut best_area = f32::MAX;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 { continue; }
        let sin = dx / length;
        let cos = dy / length;
        let (mut min_x, mut min_y) = (f32::MAX, f32::MAX);
        let (mut max_x, mut max_y) = (-f32::MAX, -f32::MAX);
        for p in &hull {
            // Upstream `sincos_rotate_cw_x/y`.
            let x = sin * p[0] + cos * p[1];
            let y = cos * p[0] - sin * p[1];
            min_x = min_x.min(x); max_x = max_x.max(x);
            min_y = min_y.min(y); max_y = max_y.max(y);
        }
        let area = (max_x - min_x) * (max_y - min_y);
        if area < best_area {
            best_area = area;
            best_angle = sin.atan2(cos);
        }
    }
    best_angle
}
pub struct Rng { x: u64 }
impl Rng {
    pub fn new(seed: u32) -> Self { Self { x: ((seed as u64) << 16) | 0x330e } }
    fn step(&mut self) { self.x = (0x5deece66d_u64.wrapping_mul(self.x) + 0xb) & 0xffff_ffff_ffff; }
    pub fn get_int32(&mut self) -> i32 { self.step(); (self.x >> 17) as i32 }
    pub fn get_int32_max(&mut self, max: i32) -> i32 { self.get_int32() % max }
    pub fn get_float(&mut self) -> f32 { self.get_int32() as f32 / 0x8000_0000u32 as f32 }
    pub fn get_unit_float2(&mut self) -> Float2 {
        let a = (std::f64::consts::PI * 2.0) as f32 * self.get_float();
        [a.cos(), a.sin()]
    }
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (2..values.len()).rev() {
            let j = self.get_int32_max(i as i32) as usize;
            if i != j { values.swap(i, j); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ITER: usize = 8;
    const POLY_NUM: usize = 12;
    const SEED: u32 = 123;
    const EPS: f32 = 1e-6;
    fn deg(d: f32) -> f32 { d.to_radians() }
    fn near(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} vs {b} (eps {eps})");
    }
    fn canonical(angle: f32) -> f32 {
        let b = std::f32::consts::FRAC_PI_2;
        angle - b * (angle / b).floor()
    }
    #[test] fn is_convex() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let points: Vec<Float2> = (0..POLY_NUM)
                .map(|_| [rng.get_float(), rng.get_float()]).collect();
            let hull = convexhull_2d_as_array(&points);
            if hull.len() < 3 { continue; }
            let n = hull.len();
            for i_next in 0..n {
                let i_curr = (i_next + n - 1) % n;
                let i_prev = (i_next + n - 2) % n;
                assert!(cross_tri_v2(hull[i_prev], hull[i_curr], hull[i_next]) >= 0.0);
            }
        }
    }
    #[test] fn is_ccw() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let points: Vec<Float2> = (0..POLY_NUM)
                .map(|_| [rng.get_float(), rng.get_float()]).collect();
            let hull = convexhull_2d_as_array(&points);
            assert!(cross_poly_v2(&hull) >= 0.0);
        }
    }
    #[test] fn nop() {
        near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0]]), 0.0, EPS);
        near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0], [0.0, 0.0]]), 0.0, EPS);
        near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0], [0.0, 0.0], [0.0, 0.0]]), 0.0, EPS);
    }
    #[test] fn lines_axis_aligned() {
        for sign_x in [-1.0f32, 1.0] {
            near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0], [sign_x, 0.0]]), deg(90.0), EPS);
            near(convexhull_aabb_fit_points_2d(
                &[[0.0, 0.0], [sign_x, 0.0], [2.0 * sign_x, 0.0]]), deg(90.0), EPS);
        }
        for sign_y in [-1.0f32, 1.0] {
            near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0], [0.0, sign_y]]), deg(0.0), EPS);
            near(convexhull_aabb_fit_points_2d(
                &[[0.0, 0.0], [0.0, sign_y], [0.0, 2.0 * sign_y]]), deg(0.0), EPS);
        }
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let points: Vec<Float2> = (0..8).map(|_| {
                let mut p = rng.get_unit_float2(); p[0] = 0.0; p
            }).collect();
            near(convexhull_aabb_fit_points_2d(&points), 0.0, EPS);
        }
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let points: Vec<Float2> = (0..8).map(|_| {
                let mut p = rng.get_unit_float2(); p[0] = 0.0; p
            }).collect();
            let hull = convexhull_2d_as_array(&points);
            near(convexhull_aabb_fit_points_2d(&hull), 0.0, EPS);
        }
    }
    #[test] fn lines_diagonal() {
        let expected = [45.0f32, -45.0, -45.0, 45.0];
        let mut index = 0;
        for sign_x in [-1.0f32, 1.0] {
            for sign_y in [-1.0f32, 1.0] {
                near(convexhull_aabb_fit_points_2d(&[[0.0, 0.0], [sign_x, sign_y]]),
                     deg(expected[index]), EPS);
                index += 1;
            }
        }
        let mut index = 0;
        for sign_x in [-1.0f32, 1.0] {
            for sign_y in [-1.0f32, 1.0] {
                near(convexhull_aabb_fit_points_2d(
                    &[[0.0, 0.0], [sign_x, sign_y], [2.0 * sign_x, 2.0 * sign_y]]),
                    deg(expected[index]), EPS);
                index += 1;
            }
        }
    }
    #[test] fn simple() {
        let diagonal: Vec<Float2> = vec![[0.0, -1.0], [-1.0, 0.0], [0.0, 1.0], [1.0, 0.0]];
        let aligned: Vec<Float2> = vec![[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
        near(convexhull_aabb_fit_points_2d(&diagonal), deg(45.0), EPS);
        near(convexhull_aabb_fit_points_2d(&aligned), deg(90.0), EPS);
        for orig in [&diagonal, &aligned] {
            for x in [-1.0f32, 1.0] {
                for y in [-1.0f32, 1.0] {
                    let points: Vec<Float2> = orig.iter()
                        .map(|p| [p[0] * x, p[1] * y]).collect();
                    let hull = convexhull_2d_as_array(&points);
                    assert!(cross_poly_v2(&hull) >= 0.0);
                    for i in 1..hull.len() {
                        assert!(if hull[0][1] == hull[i][1] {
                            hull[0][0] < hull[i][0]
                        } else {
                            hull[0][1] < hull[i][1]
                        });
                    }
                }
            }
        }
    }
    // Port of upstream `sin_cos_from_fraction` (math_rotation_c.cc):
    // octant symmetry makes points around the circle exactly
    // symmetrical in f32. Naive sin/cos of the full angle is not
    // (e.g. cos at 3/8 vs 5/8 turn differs by 1 ulp), which breaks
    // the hull start point and the area ties the octagon tests rely on.
    fn sin_cos_fraction(num: i32, den: i32) -> Float2 {
        let mut numerator = num * 8;
        let octant = numerator / den;
        let denominator = den * 8;
        let mut cos_sign = 1.0f32;
        let mut swap = false;
        match octant {
            0 => {}
            1 | 2 => { numerator = denominator / 4 - numerator; swap = true; }
            3 | 4 => { numerator = denominator / 2 - numerator; cos_sign = -1.0; }
            5 | 6 => { numerator -= denominator * 3 / 4; swap = true; cos_sign = -1.0; }
            _ => { numerator -= denominator; }
        }
        let angle = std::f32::consts::TAU * (numerator as f32 / denominator as f32);
        let sin = angle.sin();
        let cos = angle.cos() * cos_sign;
        if swap { [cos, sin] } else { [sin, cos] }
    }
    #[test] fn octagon() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let mut points: Vec<Float2> = (0..8).map(|i| sin_cos_fraction(i, 8)).collect();
            rng.shuffle(&mut points);
            near(convexhull_aabb_fit_points_2d(&points), deg(67.5), EPS);
        }
    }
    #[test] fn octagon_axis_aligned() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let mut points: Vec<Float2> = (0..8)
                .map(|i| sin_cos_fraction(i * 2 + 1, 16)).collect();
            rng.shuffle(&mut points);
            near(convexhull_aabb_fit_points_2d(&points), deg(90.0), EPS);
        }
    }
    #[test] fn octagon_near_duplicates() {
        let points: Vec<Float2> = vec![
            [-128.28127, -311.8105], [-98.5207, -288.1762], [-96.177475, -267.75345],
            [-119.81172, -237.99284], [-140.23453, -235.64966], [-140.23453, -235.64963],
            [-169.99509, -259.28387], [-172.33832, -279.7067], [-148.70407, -309.46725],
            [-128.28127, -311.81046],
        ];
        for scale_step in -15..=15i32 {
            let scale: f32 = if scale_step == 0 { 1.0 }
                else if scale_step < 0 { (1.0 / 10f64.powi(-scale_step)) as f32 }
                else { 10f64.powi(scale_step) as f32 };
            let scaled: Vec<Float2> = points.iter()
                .map(|p| [p[0] * scale, p[1] * scale]).collect();
            let abs_error = if scale < 10.0 { EPS } else { 1e-5 };
            near(canonical(convexhull_aabb_fit_points_2d(&scaled)),
                 deg(51.5453016381), abs_error);
        }
    }
    #[test] fn complex() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let size_margin = 0.1f32;
            let size: Float2 = [
                (rng.get_float() * 2.0 + size_margin).min(2.0),
                (rng.get_float() * 2.0 + size_margin).min(2.0),
            ];
            // shape_generate_fn
            let mut points: Vec<Float2> = vec![[0.0; 2]; POLY_NUM];
            points[0] = [0.0, rng.get_float()];
            points[1] = [1.0, rng.get_float()];
            points[2] = [rng.get_float(), 0.0];
            points[3] = [rng.get_float(), 1.0];
            for i in 4..POLY_NUM { points[i] = [rng.get_float(), rng.get_float()]; }
            for i in 0..4 {
                let j = rng.get_int32_max(POLY_NUM as i32) as usize;
                points.swap(i, j);
            }
            let translation: Float2 = [
                rng.get_float() * 2.0 - 1.0,
                rng.get_float() * 2.0 - 1.0,
            ];
            let rot = rng.get_float() * std::f32::consts::PI;
            let (sin, cos) = rot.sin_cos();
            for p in &mut points {
                assert!((0.0..=1.0).contains(&p[0]));
                assert!((0.0..=1.0).contains(&p[1]));
                let x = (p[0] - 0.5) * size[0];
                let y = (p[1] - 0.5) * size[1];
                *p = [x * cos - y * sin + translation[0],
                      x * sin + y * cos + translation[1]];
            }
            let angle = convexhull_aabb_fit_points_2d(&points);
            let (sin, cos) = angle.sin_cos();
            let (mut min, mut max) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for p in &points {
                let r = [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
                for k in 0..2 { min[k] = min[k].min(r[k]); max[k] = max[k].max(r[k]); }
            }
            let area_input = size[0] * size[1];
            let area_result = (max[0] - min[0]) * (max[1] - min[1]);
            assert!(area_result <= area_input + 1e-6, "{area_result} > {area_input}");
        }
    }
    #[test] fn near_co_linear() {
        let coords: Vec<Float2> = vec![
            [0.117849081754684448, 0.989015936851501464],
            [-0.035001631826162338, 0.988978028297424316],
            [-0.046869464218616485, 0.988972485065460205],
            [-0.048847433179616928, 0.988971292972564697],
        ];
        near(canonical(convexhull_aabb_fit_points_2d(&coords)), deg(89.984655), EPS);
    }
    #[test] fn coincident_topmost_x() {
        let points: Vec<Float2> = vec![
            [0.404492587, 0.514067411], [0.222857147, 0.608571410],
            [0.222857147, 0.631428599], [0.214285702, 0.608571410],
            [0.214285702, 0.579999983], [0.217142850, 0.557142854],
            [0.222857147, 0.545714259],
        ];
        let hull = convexhull_2d_as_array(&points);
        assert!(hull.len() >= 3);
        let n = hull.len();
        for i_next in 0..n {
            let i_curr = (i_next + n - 1) % n;
            let i_prev = (i_next + n - 2) % n;
            assert!(cross_tri_v2(hull[i_prev], hull[i_curr], hull[i_next]) >= 0.0);
        }
    }
    // Circle/Random cases are #if 0 upstream; ported as ignored.
    #[test] #[ignore] fn circle_disabled_upstream() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let mut points: Vec<Float2> = (0..POLY_NUM)
                .map(|i| sin_cos_fraction(i as i32, POLY_NUM as i32)).collect();
            rng.shuffle(&mut points);
            let _angle = convexhull_aabb_fit_points_2d(&points);
        }
    }
    #[test] #[ignore] fn random_disabled_upstream() {
        let mut rng = Rng::new(SEED);
        for _ in 0..ITER {
            let points: Vec<Float2> = (0..POLY_NUM)
                .map(|_| rng.get_unit_float2()).collect();
            let _angle = convexhull_aabb_fit_points_2d(&points);
        }
    }
}
