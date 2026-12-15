//! Rust port of upstream Blender file `intern/cycles/kernel/closure/volume_util.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/volume_util.h";
pub const ORIGINAL_LINES: u32 = 357;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l = self.len(); if l > 0.0 { self * (1.0 / l) } else { self } }
    pub fn min_comp(self) -> f32 { self.x.min(self.y).min(self.z) }
    pub fn max_comp(self) -> f32 { self.x.max(self.y).max(self.z) }
}
impl std::ops::Add for Float3 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Div<f32> for Float3 { type Output = Self; fn div(self, s: f32) -> Self { self * (1.0 / s) } }
impl std::ops::Neg for Float3 { type Output = Self; fn neg(self) -> Self { self * -1.0 } }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
}
pub fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

pub const M_PI_F: f32 = std::f32::consts::PI;
pub const M_2PI_F: f32 = 2.0 * M_PI_F;
pub const M_4PI_F: f32 = 4.0 * M_PI_F;
pub const M_1_PI_F: f32 = 1.0 / M_PI_F;
pub const M_1_2PI_F: f32 = 1.0 / M_2PI_F;
pub const M_1_4PI_F: f32 = 1.0 / M_4PI_F;
pub const M_CBRT2_F: f32 = 1.259_921_1;
fn sqr(x: f32) -> f32 { x * x }
fn safe_sqrt(x: f32) -> f32 { x.max(0.0).sqrt() }
fn inv_cbrt(x: f32) -> f32 { if x == 0.0 { 0.0 } else { 1.0 / x.cbrt() } }
pub fn make_orthonormals(d: Float3) -> (Float3, Float3) {
    let a = if d.x.abs() > 0.9 { Float3::new(0.0, 1.0, 0.0) } else { Float3::new(1.0, 0.0, 0.0) };
    let t = d.cross(a).normalize(); let b = d.cross(t); (t, b)
}
pub fn spherical_cos_to_direction(cos_theta: f32, phi: f32) -> Float3 {
    let sin_theta = safe_sqrt(1.0 - cos_theta * cos_theta);
    Float3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
}
/// Sample a direction making angle acos(cos_theta) with `d`.
pub fn phase_sample_direction(d: Float3, cos_theta: f32, rand: f32) -> Float3 {
    let dir = spherical_cos_to_direction(cos_theta, M_2PI_F * rand);
    let (t, b) = make_orthonormals(d);
    t * dir.x + b * dir.y + d * dir.z
}
pub fn phase_henyey_greenstein(cos_theta: f32, g: f32) -> f32 {
    if g.abs() < 1e-3 { return M_1_4PI_F; }
    let fac = 1.0 + g * (g - 2.0 * cos_theta);
    (1.0 - sqr(g)) / (M_4PI_F * fac * safe_sqrt(fac))
}
pub fn phase_henyey_greenstein_sample(d: Float3, g: f32, rand: Float2) -> (Float3, f32) {
    let mut cos_theta = 1.0 - 2.0 * rand.x;
    if g.abs() >= 1e-3 {
        let k = (1.0 - sqr(g)) / (1.0 - g * cos_theta);
        cos_theta = (1.0 + sqr(g) - sqr(k)) / (2.0 * g);
    }
    (phase_sample_direction(d, cos_theta, rand.y), phase_henyey_greenstein(cos_theta, g))
}
pub fn phase_rayleigh(cos_theta: f32) -> f32 { 0.1875 * M_1_PI_F * (1.0 + sqr(cos_theta)) }
pub fn phase_rayleigh_sample(d: Float3, rand: Float2) -> (Float3, f32) {
    let a = 2.0 - 4.0 * rand.x;
    let inv_u = -inv_cbrt((1.0 + sqr(a)).sqrt() + a);
    let cos_theta = 1.0 / inv_u - inv_u;
    (phase_sample_direction(d, cos_theta, rand.y), phase_rayleigh(cos_theta))
}
pub fn phase_draine(cos_theta: f32, g: f32, alpha: f32) -> f32 {
    if g.abs() < 1e-3 && alpha > 0.999 { return phase_rayleigh(cos_theta); }
    if alpha.abs() < 1e-3 { return phase_henyey_greenstein(cos_theta, g); }
    let g2 = sqr(g); let fac = 1.0 + g2 - 2.0 * g * cos_theta;
    ((1.0 - g2) * (1.0 + alpha * sqr(cos_theta)))
        / ((1.0 + alpha * (1.0 + 2.0 * g2) / 3.0) * M_4PI_F * fac * fac.sqrt())
}
pub fn phase_draine_sample_cos(g: f32, alpha: f32, rand: f32) -> f32 {
    if g.abs() < 1e-2 {
        let inv_alpha = 1.0 / alpha;
        let b2 = (3.0 + alpha) * inv_alpha * (0.5 - rand);
        let inv_u = -inv_cbrt(b2 + (sqr(b2) + sqr(inv_alpha) * inv_alpha).sqrt());
        return 1.0 / inv_u - inv_u / alpha;
    }
    let g2 = sqr(g); let g3 = g * g2; let g4 = sqr(g2); let g6 = g2 * g4;
    let pgp1_2 = sqr(1.0 + g2);
    let t1a = alpha * (g4 - 1.0); let t1a3 = sqr(t1a) * t1a;
    let t2 = -1296.0 * (g2 - 1.0) * (alpha - alpha * g2) * t1a * (4.0 * g2 + alpha * pgp1_2);
    let t9 = 2.0 + g2 + g3 * (1.0 + 2.0 * g2) * (2.0 * rand - 1.0);
    let t3 = 3.0 * g2 * (1.0 + g * (2.0 * rand - 1.0)) + alpha * t9;
    let t4a = 432.0 * t1a3 + t2 + 432.0 * (alpha * (1.0 - g2)) * sqr(t3);
    let t10 = alpha * (2.0 * g4 - g2 - g6);
    let t4b = 144.0 * t10; let t4b3 = sqr(t4b) * t4b;
    let t4 = t4a + (-4.0 * t4b3 + sqr(t4a)).sqrt();
    let inv_t4p3 = inv_cbrt(t4);
    let t8 = 48.0 * M_CBRT2_F * t10;
    let t6 = (2.0 * t1a + t8 * inv_t4p3 + 1.0 / (3.0 * M_CBRT2_F * inv_t4p3)) / (alpha * (1.0 - g2));
    let t5 = 6.0 * (1.0 + g2) + t6;
    let t7 = 6.0 * (1.0 + g2) - (8.0 * t3) / (alpha * (g2 - 1.0) * t5.sqrt()) - t6;
    (1.0 + g2 - 0.25 * sqr(t7.sqrt() - t5.sqrt())) / (2.0 * g)
}
pub fn phase_draine_sample(d: Float3, g: f32, alpha: f32, rand: Float2) -> (Float3, f32) {
    if g.abs() < 1e-3 && alpha > 0.999 { return phase_rayleigh_sample(d, rand); }
    if alpha.abs() < 1e-3 { return phase_henyey_greenstein_sample(d, g, rand); }
    let cos_theta = phase_draine_sample_cos(g, alpha, rand.x);
    (phase_sample_direction(d, cos_theta, rand.y), phase_draine(cos_theta, g, alpha))
}
pub fn phase_fournier_forand_delta(n: f32, sin_htheta_sqr: f32) -> f32 {
    4.0 * sin_htheta_sqr / (3.0 * sqr(n - 1.0))
}
pub fn phase_fournier_forand_coeffs(backscatter: f32, ior: f32) -> Float3 {
    let d90 = phase_fournier_forand_delta(ior, 0.5);
    let d180 = phase_fournier_forand_delta(ior, 1.0);
    let v = -(2.0 * backscatter * (d90 - 1.0) + 1.0).ln() / d90.ln();
    Float3::new(ior, v, (d180.powf(-v) - 1.0) / (d180 - 1.0))
}
fn ff_impl(cos_theta: f32, delta: f32, pow_delta_v: f32, v: f32, sin_htheta_sqr: f32, pf_coeff: f32) -> f32 {
    let m_delta = 1.0 - delta; let m_pow = 1.0 - pow_delta_v;
    let mut pf = if m_delta.abs() < 1e-3 {
        v * ((v - 1.0) - (v + 1.0) / sin_htheta_sqr) / (8.0 * M_PI_F)
            + v * (v + 1.0) * m_delta * (2.0 * (v - 1.0) - (2.0 * v + 1.0) / sin_htheta_sqr)
                / (24.0 * M_PI_F)
    } else {
        (v * m_delta - m_pow + (delta * m_pow - v * m_delta) / sin_htheta_sqr)
            / (M_4PI_F * sqr(m_delta) * pow_delta_v)
    };
    pf += pf_coeff * (3.0 * sqr(cos_theta) - 1.0); pf
}
pub fn phase_fournier_forand(cos_theta: f32, coeffs: Float3) -> f32 {
    if cos_theta.abs() >= 1.0 { return 0.0; }
    let sin_htheta_sqr = 0.5 * (1.0 - cos_theta);
    let delta = phase_fournier_forand_delta(coeffs.x, sin_htheta_sqr);
    ff_impl(cos_theta, delta, delta.powf(coeffs.y), coeffs.y, sin_htheta_sqr,
            coeffs.z / (16.0 * M_PI_F))
}
pub fn phase_fournier_forand_newton(rand: f32, coeffs: Float3) -> f32 {
    let (n, v) = (coeffs.x, coeffs.y);
    let cdf_coeff = coeffs.z / 8.0; let pf_coeff = coeffs.z / (16.0 * M_PI_F);
    let mut cos_theta = 0.642_787_6f32; // 50 degrees
    for _ in 0..20 {
        let s = 0.5 * (1.0 - cos_theta);
        let delta = phase_fournier_forand_delta(n, s);
        let pow_delta_v = delta.powf(v);
        let m_delta = 1.0 - delta; let m_pow = 1.0 - pow_delta_v;
        let mut cdf = if m_delta.abs() < 1e-3 {
            1.0 + v * (1.0 - s) * (1.0 - 0.5 * (v + 1.0) * m_delta)
        } else { (1.0 - pow_delta_v * delta - m_pow * s) / (m_delta * pow_delta_v) };
        cdf += cdf_coeff * cos_theta * (1.0 - sqr(cos_theta));
        let pf = ff_impl(cos_theta, delta, pow_delta_v, v, s, pf_coeff);
        let mut next = cos_theta + M_1_2PI_F * (cdf - rand) / pf;
        if next >= 1.0 { next = mix(cos_theta, 1.0, 0.5).max(0.99); }
        if (cos_theta - next).abs() < 1e-6 || next == 1.0 { return next; }
        cos_theta = next;
    }
    cos_theta
}
pub fn phase_fournier_forand_sample(d: Float3, coeffs: Float3, rand: Float2) -> (Float3, f32) {
    let cos_theta = phase_fournier_forand_newton(rand.x, coeffs);
    (phase_sample_direction(d, cos_theta, rand.y), phase_fournier_forand(cos_theta, coeffs))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MieParams { pub g_hg: f32, pub g_d: f32, pub alpha: f32, pub w: f32 }
/// Fitted Mie parameters for water droplets of diameter `d` microns.
pub fn phase_mie_fitted_parameters(d_in: f32) -> MieParams {
    let d = d_in.max(0.0);
    if d <= 0.1 {
        MieParams { g_hg: 13.8 * sqr(d), g_d: 1.1456 * d * (9.29044 * d).sin(),
                    alpha: 250.0, w: 0.252977 - 312.983 * d.powf(4.3) }
    } else if d < 1.5 {
        let log_d = d.ln();
        let a = (log_d - 0.238604) * (log_d + 1.00667);
        let b = 0.507522 - 0.15677 * log_d;
        let c = 1.19692 * (a / b).cos() + 1.37932 * log_d + 0.0625835;
        MieParams { g_hg: 0.862 - 0.143 * sqr(log_d),
                    g_d: 0.379685 * c.cos() + 0.344213, alpha: 250.0,
                    w: 0.146209 * (3.38707 * log_d + 2.11193).cos() + 0.316072 + 0.0778917 * log_d }
    } else if d < 5.0 {
        let log_d = d.ln();
        let temp = (5.68947 * (log_d.ln() - 0.0292149)).cos();
        MieParams { g_hg: 0.0604931 * log_d.ln() + 0.940256,
                    g_d: 0.500411 - 0.081287 / (-2.0 * log_d + log_d.tan() + 1.27551),
                    alpha: 7.30354 * log_d + 6.31675,
                    w: 0.026914 * (log_d - temp) + 0.3764 }
    } else {
        MieParams { g_hg: (-0.0990567 / (d - 1.67154)).exp(),
                    g_d: (-2.20679 / (d + 3.91029) - 0.428934).exp(),
                    alpha: (3.62489 - 8.29288 / (d + 5.52825)).exp(),
                    w: (-0.599085 / (d - 0.641583) - 0.665888).exp() }
    }
}
pub fn interior_volume_scatter(scatter: Float3, depth: f32) -> Float3 {
    if depth == 0.0 { return Float3::default(); }
    Float3::new(saturate(scatter.x), saturate(scatter.y), saturate(scatter.z)) / depth
}
pub fn interior_volume_absorption(color: Float3, sigma_s: Float3, depth: f32) -> Float3 {
    if depth == 0.0 { return Float3::default(); }
    let c = Float3::new(clampf(color.x, 1e-5, 1.0), clampf(color.y, 1e-5, 1.0), clampf(color.z, 1e-5, 1.0));
    let sigma_t = Float3::new(-c.x.ln(), -c.y.ln(), -c.z.ln()) / depth;
    let mut sigma_a = sigma_t - sigma_s;
    let m = sigma_a.min_comp();
    if m < 0.0 { sigma_a = sigma_a - Float3::splat(m); }
    sigma_a
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hg_isotropic_at_zero_g() {
        assert!((phase_henyey_greenstein(0.3, 0.0) - M_1_4PI_F).abs() < 1e-7);
    }
    #[test] fn rayleigh_forward() {
        assert!((phase_rayleigh(1.0) - 0.375 * M_1_PI_F).abs() < 1e-7);
    }
    #[test] fn draine_reduces_to_hg_and_rayleigh() {
        assert!((phase_draine(0.2, 0.5, 0.0) - phase_henyey_greenstein(0.2, 0.5)).abs() < 1e-6);
        assert!((phase_draine(0.2, 0.0, 1.0) - phase_rayleigh(0.2)).abs() < 1e-6);
    }
    #[test] fn sample_direction_is_unit() {
        let (dir, pdf) = phase_henyey_greenstein_sample(Float3::new(0.0, 0.0, 1.0), 0.4,
                                                        Float2 { x: 0.25, y: 0.5 });
        assert!((dir.len() - 1.0).abs() < 1e-5); assert!(pdf > 0.0);
    }
    #[test] fn mie_branches_finite() {
        for d in [0.0, 0.05, 0.5, 3.0, 20.0] {
            let p = phase_mie_fitted_parameters(d);
            assert!(p.g_hg.is_finite() && p.alpha > 0.0);
        }
    }
    #[test] fn interior_volume_zero_depth() {
        assert_eq!(interior_volume_scatter(Float3::splat(1.0), 0.0), Float3::default());
        assert_eq!(interior_volume_absorption(Float3::splat(0.5), Float3::default(), 0.0),
                   Float3::default());
    }
}
