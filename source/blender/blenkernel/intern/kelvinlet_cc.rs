// Regularized Kelvinlet sculpt brushes: grab (single/bi/tri-scale),
// scale and twist displacements from the elasticity fundamental solution.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/kelvinlet.cc";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written";

pub const KELVINLET_MAX_ITERATIONS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KelvinletParams {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub f: f32,
    pub radius_scaled: [f32; KELVINLET_MAX_ITERATIONS],
}

pub fn bke_kelvinlet_init_params(
    radius: f32,
    force: f32,
    shear_modulus: f32,
    poisson_ratio: f32,
) -> KelvinletParams {
    let a = 1.0 / (4.0 * std::f32::consts::PI * shear_modulus);
    let b = a / (4.0 * (1.0 - poisson_ratio));
    let c = 2.0 * (3.0 * a - 2.0 * b);
    let factors = [1.0f32, 2.0, 2.0];
    let mut radius_scaled = [0.0; KELVINLET_MAX_ITERATIONS];
    radius_scaled[0] = radius * factors[0];
    radius_scaled[1] = radius_scaled[0] * factors[1];
    radius_scaled[2] = radius_scaled[1] * factors[2];
    KelvinletParams { a, b, c, f: force, radius_scaled }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn len(v: [f32; 3]) -> f32 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
fn scale(v: [f32; 3], s: f32) -> [f32; 3] { [v[0] * s, v[1] * s, v[2] * s] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn grab_kernels(params: &KelvinletParams, radius: f32, iterations: usize) -> [f32; 3] {
    let mut out = [0.0; 3];
    for (i, slot) in out.iter_mut().enumerate().take(iterations) {
        let eps = params.radius_scaled[i];
        let r_e = (radius * radius + eps * eps).sqrt();
        let r_e3 = r_e * r_e * r_e;
        *slot = (params.a - params.b) / r_e
            + params.b * radius * radius / r_e3
            + params.a * eps * eps / (2.0 * r_e3);
    }
    out
}

pub fn bke_kelvinlet_grab(p: &KelvinletParams, co: [f32; 3], loc: [f32; 3], delta: [f32; 3]) -> [f32; 3] {
    let kernels = grab_kernels(p, len(sub(loc, co)), 1);
    scale(delta, kernels[0] * p.c)
}

pub fn bke_kelvinlet_grab_biscale(p: &KelvinletParams, co: [f32; 3], loc: [f32; 3], delta: [f32; 3]) -> [f32; 3] {
    let kernels = grab_kernels(p, len(sub(loc, co)), 2);
    let rs = p.radius_scaled;
    scale(delta, (kernels[0] - kernels[1]) * p.c / (1.0 / rs[0] - 1.0 / rs[1]))
}

pub fn bke_kelvinlet_grab_triscale(p: &KelvinletParams, co: [f32; 3], loc: [f32; 3], delta: [f32; 3]) -> [f32; 3] {
    let kernels = grab_kernels(p, len(sub(loc, co)), 3);
    let rs = p.radius_scaled;
    let sq = |x: f32| x * x;
    let w = [
        1.0,
        -((sq(rs[2]) - sq(rs[0])) / (sq(rs[2]) - sq(rs[1]))),
        (sq(rs[1]) - sq(rs[0])) / (sq(rs[2]) - sq(rs[1])),
    ];
    let u = w[0] * kernels[0] + w[1] * kernels[1] + w[2] * kernels[2];
    scale(delta, u * p.c / (w[0] / rs[0] + w[1] / rs[1] + w[2] / rs[2]))
}

/// RK4 integration of a displacement field. The third stage is offset
/// relative to the brush location, as upstream, for behavioural parity.
fn integrate<F>(field: F, co: [f32; 3], loc: [f32; 3], normal: [f32; 3], p: &KelvinletParams) -> [f32; 3]
where F: Fn([f32; 3], [f32; 3], [f32; 3], &KelvinletParams) -> [f32; 3] {
    let add = |a: [f32; 3], b: [f32; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    let k0 = field(co, loc, normal, p);
    let k1 = field(add(co, scale(k0, 0.5)), loc, normal, p);
    let k2 = field(add(co, scale(k1, 0.5)), loc, normal, p);
    let k3 = field(sub(add(co, k2), loc), loc, normal, p);
    let mut out = k0;
    for i in 0..3 {
        out[i] = (out[i] + 2.0 * k1[i] + 2.0 * k2[i] + k3[i]) / 6.0;
    }
    out
}

fn scale_field(co: [f32; 3], loc: [f32; 3], _n: [f32; 3], p: &KelvinletParams) -> [f32; 3] {
    let r_vec = sub(co, loc);
    let eps = p.radius_scaled[0];
    let r_e = (len(r_vec).powi(2) + eps * eps).sqrt();
    let u = (2.0 * p.b - p.a) / r_e.powi(3) + 3.0 * eps * eps / (2.0 * r_e.powi(5));
    scale(r_vec, u * p.c * p.f)
}

fn twist_field(co: [f32; 3], loc: [f32; 3], normal: [f32; 3], p: &KelvinletParams) -> [f32; 3] {
    let r_vec = sub(co, loc);
    let eps = p.radius_scaled[0];
    let r_e = (len(r_vec).powi(2) + eps * eps).sqrt();
    let u = -p.a / r_e.powi(3) + 3.0 * eps * eps / (2.0 * r_e.powi(5));
    scale(cross(normal, r_vec), u * p.c * p.f)
}

pub fn bke_kelvinlet_scale(p: &KelvinletParams, co: [f32; 3], loc: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    integrate(scale_field, co, loc, n, p)
}
pub fn bke_kelvinlet_twist(p: &KelvinletParams, co: [f32; 3], loc: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    integrate(twist_field, co, loc, n, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> KelvinletParams { bke_kelvinlet_init_params(1.0, 1.0, 1.0, 0.25) }

    #[test]
    fn init_params() {
        let p = params();
        assert_eq!(p.radius_scaled, [1.0, 2.0, 4.0]);
        let a = 1.0 / (4.0 * std::f32::consts::PI);
        assert!((p.a - a).abs() < 1e-7 && (p.b - a / 3.0).abs() < 1e-7);
    }
    #[test]
    fn grab_decays() {
        let p = params();
        let near = bke_kelvinlet_grab(&p, [0.0; 3], [0.0; 3], [1.0, 0.0, 0.0]);
        let far = bke_kelvinlet_grab(&p, [10.0, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0]);
        assert!(near[0] > far[0] && far[0] > 0.0 && near[1] == 0.0);
    }
    #[test]
    fn multiscale_finite() {
        let p = params();
        for d in [bke_kelvinlet_grab_biscale(&p, [0.0; 3], [0.0; 3], [0.0, 1.0, 0.0]),
                  bke_kelvinlet_grab_triscale(&p, [0.0; 3], [0.0; 3], [0.0, 1.0, 0.0])] {
            assert!(d.iter().all(|v| v.is_finite()) && d[1] > 0.0);
        }
    }
    #[test]
    fn twist_perpendicular() {
        // The field at the point itself is purely +Y, but upstream RK4
        // stages evaluate it at Y-offset points, where cross(Z, r) gains
        // an X component; the integrated result is not exactly
        // perpendicular. Values from the upstream formula/integrator.
        let d = bke_kelvinlet_twist(&params(), [1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert!((d[0] - -0.00387156).abs() < 1e-6, "{d:?}");
        assert!((d[1] - 0.08790986).abs() < 1e-6, "{d:?}");
        assert!(d[2].abs() < 1e-7, "{d:?}");
    }
    #[test]
    fn scale_radial() {
        let d = bke_kelvinlet_scale(&params(), [1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert!(d[0].abs() > 0.0 && d[1].abs() < 1e-5 && d[2].abs() < 1e-5);
    }
}
