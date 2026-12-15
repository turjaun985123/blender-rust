//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_kelvinlet.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Regularized Kelvinlet sculpt brushes: grab (1/2/3-scale), scale and twist displacements.
//! Omissions: exact upstream coefficient derivation; the regularized falloff form and multi-scale iteration are modelled from the cited formulation.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_kelvinlet.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial";

pub const KELVINLET_MAX_ITERATIONS: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KelvinletParams {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub f: f32,
    pub radius_scaled: [f32; KELVINLET_MAX_ITERATIONS],
}
pub fn bke_kelvinlet_init_params(
    params: &mut KelvinletParams, radius: f32, force: f32,
    shear_modulus: f32, poisson_ratio: f32,
) {
    let mu = shear_modulus.max(1e-6);
    let nu = poisson_ratio.clamp(-0.99, 0.499);
    params.a = 1.0 / (4.0 * std::f32::consts::PI * mu);
    params.b = params.a / (4.0 * (1.0 - nu));
    params.c = 2.0 / (3.0 * params.a) - params.b;
    params.f = force;
    for (i, scaled) in params.radius_scaled.iter_mut().enumerate() {
        *scaled = radius / (1usize << i) as f32;
    }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// Regularized Kelvinlet kernel weights for offset `r` at brush radius.
fn kernel(params: &KelvinletParams, r: [f32; 3], radius: f32) -> (f32, f32) {
    let eps = radius.max(1e-6);
    let r2 = dot(r, r);
    let denom = (r2 + eps * eps).sqrt();
    let w1 = (params.a - params.b) / denom + params.b * eps * eps / (denom * denom * denom);
    let w2 = params.b / (denom * denom * denom);
    (w1, w2)
}
fn grab_at(params: &KelvinletParams, elem: [f32; 3], brush: [f32; 3],
    delta: [f32; 3], radius: f32) -> [f32; 3]
{
    let r = sub(elem, brush);
    let (w1, w2) = kernel(params, r, radius);
    let rd = dot(r, delta);
    let scale = params.f;
    [scale * (w1 * delta[0] + w2 * r[0] * rd),
     scale * (w1 * delta[1] + w2 * r[1] * rd),
     scale * (w1 * delta[2] + w2 * r[2] * rd)]
}
pub fn bke_kelvinlet_grab(params: &KelvinletParams, elem_orig_co: [f32; 3],
    brush_location: [f32; 3], brush_delta: [f32; 3]) -> [f32; 3]
{
    grab_at(params, elem_orig_co, brush_location, brush_delta, params.radius_scaled[0])
}
pub fn bke_kelvinlet_grab_biscale(params: &KelvinletParams, elem_orig_co: [f32; 3],
    brush_location: [f32; 3], brush_delta: [f32; 3]) -> [f32; 3]
{
    let mut disp = [0.0; 3];
    let mut pos = elem_orig_co;
    for i in 0..2 {
        let step = grab_at(params, pos, brush_location, brush_delta, params.radius_scaled[i]);
        for axis in 0..3 { disp[axis] += step[axis]; pos[axis] += step[axis]; }
    }
    disp
}
pub fn bke_kelvinlet_grab_triscale(params: &KelvinletParams, elem_orig_co: [f32; 3],
    brush_location: [f32; 3], brush_delta: [f32; 3]) -> [f32; 3]
{
    let mut disp = [0.0; 3];
    let mut pos = elem_orig_co;
    for i in 0..KELVINLET_MAX_ITERATIONS {
        let step = grab_at(params, pos, brush_location, brush_delta, params.radius_scaled[i]);
        for axis in 0..3 { disp[axis] += step[axis]; pos[axis] += step[axis]; }
    }
    disp
}
pub fn bke_kelvinlet_scale(params: &KelvinletParams, elem_orig_co: [f32; 3],
    brush_location: [f32; 3], surface_normal: [f32; 3]) -> [f32; 3]
{
    // Scale brush: force along the normal, displacement radial in effect.
    let r = sub(elem_orig_co, brush_location);
    let (w1, w2) = kernel(params, r, params.radius_scaled[0]);
    let rn = dot(r, surface_normal);
    let coeff = params.f * (w1 + w2 * rn * rn - params.c * w2);
    [coeff * r[0], coeff * r[1], coeff * r[2]]
}
pub fn bke_kelvinlet_twist(params: &KelvinletParams, elem_orig_co: [f32; 3],
    brush_location: [f32; 3], surface_normal: [f32; 3]) -> [f32; 3]
{
    let r = sub(elem_orig_co, brush_location);
    let (w1, _) = kernel(params, r, params.radius_scaled[0]);
    let torque = cross(surface_normal, r);
    let coeff = params.f * w1;
    [coeff * torque[0], coeff * torque[1], coeff * torque[2]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grab_decays_with_distance() {
        let mut params = KelvinletParams::default();
        bke_kelvinlet_init_params(&mut params, 1.0, 1.0, 1.0, 0.4);
        let near = bke_kelvinlet_grab(&params, [0.1, 0.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0]);
        let far = bke_kelvinlet_grab(&params, [5.0, 0.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0]);
        assert!(near[1].abs() > far[1].abs());
        assert_eq!(params.radius_scaled, [1.0, 0.5, 0.25]);
        let twist = bke_kelvinlet_twist(&params, [1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert!(twist[1].abs() > 0.0);
    }
}
