//! Flip-avoiding bisection line search (Smith & Schaefer 2015, via
//! libigl): cap the step towards the target UVs at 80% of the
//! smallest step that would degenerate any triangle — found from the
//! quadratic determinant of each face along the search direction —
//! then bisect on the energy.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/flip_avoiding_line_search.cpp";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written";

/// Upstream `SlimFailedException`, thrown when a quadratic root is
/// non-finite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlimFailedException;

impl std::fmt::Display for SlimFailedException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Slim operation failed")
    }
}
impl std::error::Error for SlimFailedException {}

/// Bisection line search along direction `d` from `x` with initial
/// `step_size`: halving (at most 12 iterations) until `energy`
/// strictly decreases. `cur_energy <= 0` means "unknown, evaluate".
/// Returns the energy at the (possibly unchanged) `x`.
pub fn line_search(
    x: &mut [[f64; 2]],
    d: &[[f64; 2]],
    mut step_size: f64,
    energy: &mut dyn FnMut(&[[f64; 2]]) -> f64,
    cur_energy: f64,
) -> f64 {
    let old_energy = if cur_energy > 0.0 { cur_energy } else { energy(x) };
    let mut new_energy = old_energy;
    let mut cur_iter = 0;
    const MAX_STEP_SIZE_ITER: i32 = 12;
    while new_energy >= old_energy && cur_iter < MAX_STEP_SIZE_ITER {
        let new_x: Vec<[f64; 2]> = x
            .iter()
            .zip(d)
            .map(|(p, dir)| [p[0] + step_size * dir[0], p[1] + step_size * dir[1]])
            .collect();
        let cur_e = energy(&new_x);
        if cur_e >= old_energy {
            step_size /= 2.0;
        } else {
            x.copy_from_slice(&new_x);
            new_energy = cur_e;
        }
        cur_iter += 1;
    }
    new_energy
}

/// Smallest positive root of `a·t² + b·t + c` (the step at which a
/// triangle degenerates), or infinity when there is none. Equal
/// roots mean the orientation flips twice, i.e. never. Note the
/// upstream linear case divides by `c` (not `b`); kept verbatim in
/// behaviour.
pub fn get_smallest_pos_quad_zero(a: f64, b: f64, c: f64) -> Result<f64, SlimFailedException> {
    let (mut t1, mut t2);
    if a != 0.0 {
        let delta_in = b * b - 4.0 * a * c;
        if delta_in < 0.0 {
            return Ok(f64::INFINITY);
        }
        let delta = delta_in.sqrt();
        t1 = (-b + delta) / (2.0 * a);
        t2 = (-b - delta) / (2.0 * a);
    } else {
        t1 = -b / c;
        t2 = t1;
    }
    if !t1.is_finite() || !t2.is_finite() {
        return Err(SlimFailedException);
    }
    // Order so t1 >= t2.
    if t2 > t1 {
        std::mem::swap(&mut t1, &mut t2);
    }
    if t1 == t2 {
        return Ok(f64::INFINITY);
    }
    if t1 > 0.0 {
        return Ok(if t2 > 0.0 { t2 } else { t1 });
    }
    Ok(f64::INFINITY)
}

/// Smallest positive root of face `f`'s signed-area quadratic along
/// direction `d`: coefficients of `det(u + t·v)` expanded over the
/// three corners.
pub fn get_min_pos_root_2d(
    uv: &[[f64; 2]],
    f: &[[usize; 3]],
    d: &[[f64; 2]],
    face: usize,
) -> Result<f64, SlimFailedException> {
    let [v1, v2, v3] = f[face];
    let (u11, u12) = (uv[v1][0], uv[v1][1]);
    let (u21, u22) = (uv[v2][0], uv[v2][1]);
    let (u31, u32) = (uv[v3][0], uv[v3][1]);
    let (w11, w12) = (d[v1][0], d[v1][1]);
    let (w21, w22) = (d[v2][0], d[v2][1]);
    let (w31, w32) = (d[v3][0], d[v3][1]);

    let a = w11 * w22 - w12 * w21 - w11 * w32 + w12 * w31 + w21 * w32 - w22 * w31;
    let b = u11 * w22 - u12 * w21 - u21 * w12 + u22 * w11 - u11 * w32 + u12 * w31 + u31 * w12
        - u32 * w11 + u21 * w32 - u22 * w31 - u31 * w22 + u32 * w21;
    let c = u11 * u22 - u12 * u21 - u11 * u32 + u12 * u31 + u21 * u32 - u22 * u31;
    get_smallest_pos_quad_zero(a, b, c)
}

/// Largest step along `d` before some triangle degenerates.
pub fn compute_max_step_from_singularities(
    uv: &[[f64; 2]],
    f: &[[usize; 3]],
    d: &[[f64; 2]],
) -> Result<f64, SlimFailedException> {
    let mut max_step = f64::INFINITY;
    for face in 0..f.len() {
        max_step = max_step.min(get_min_pos_root_2d(uv, f, d, face)?);
    }
    Ok(max_step)
}

/// Full search: direction `dst_v - cur_v`, step capped at
/// `min(1, 0.8 · step-to-singularity)`, then energy bisection.
/// `cur_v` is updated in place; returns its new energy.
pub fn flip_avoiding_line_search(
    f: &[[usize; 3]],
    cur_v: &mut [[f64; 2]],
    dst_v: &[[f64; 2]],
    energy: &mut dyn FnMut(&[[f64; 2]]) -> f64,
    cur_energy: f64,
) -> Result<f64, SlimFailedException> {
    let d: Vec<[f64; 2]> = dst_v
        .iter()
        .zip(cur_v.iter())
        .map(|(dst, cur)| [dst[0] - cur[0], dst[1] - cur[1]])
        .collect();
    let min_step_to_singularity = compute_max_step_from_singularities(cur_v, f, &d)?;
    let max_step_size = 1.0f64.min(min_step_to_singularity * 0.8);
    Ok(line_search(cur_v, &d, max_step_size, energy, cur_energy))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quad_roots() {
        // t² - 3t + 2: roots 1 and 2 -> smallest positive is 1.
        assert_eq!(get_smallest_pos_quad_zero(1.0, -3.0, 2.0), Ok(1.0));
        // No real roots.
        assert_eq!(get_smallest_pos_quad_zero(1.0, 0.0, 1.0), Ok(f64::INFINITY));
        // Both roots negative.
        assert_eq!(get_smallest_pos_quad_zero(1.0, 3.0, 2.0), Ok(f64::INFINITY));
        // Double root: flips twice = never.
        assert_eq!(get_smallest_pos_quad_zero(1.0, -2.0, 1.0), Ok(f64::INFINITY));
    }
    #[test]
    fn step_capped_before_flip() {
        // Target flips the triangle; energy always decreases, so the
        // accepted step must be the capped 0.8 * singularity step.
        // Vertex 2 moves from y=1 to y=-1: degenerate at t=0.5.
        let f = [[0, 1, 2]];
        let mut cur = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let dst = [[0.0, 0.0], [1.0, 0.0], [0.0, -1.0]];
        let mut energy = |v: &[[f64; 2]]| (v[2][1] + 1.0).powi(2);
        let e = flip_avoiding_line_search(&f, &mut cur, &dst, &mut energy, -1.0).unwrap();
        assert!((cur[2][1] - 0.2).abs() < 1e-12); // t = 0.4 of the way
        assert!((e - 1.44).abs() < 1e-12);
    }
    #[test]
    fn bisection_halves_until_decrease() {
        // Energy decreases only for x < 0.3; start step 1 -> 0.5 -> 0.25.
        let mut x = [[0.0, 0.0]];
        let d = [[1.0, 0.0]];
        let mut energy = |v: &[[f64; 2]]| if v[0][0] < 0.3 { 1.0 - v[0][0] } else { 2.0 };
        let e = line_search(&mut x, &d, 1.0, &mut energy, -1.0);
        assert_eq!(x[0][0], 0.25);
        assert_eq!(e, 0.75);
    }
}
