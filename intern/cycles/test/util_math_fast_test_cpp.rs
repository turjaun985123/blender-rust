//! Rust port of upstream Blender file `intern/cycles/test/util_math_fast_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_fast_test.cpp";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

//! fast_sinf/fast_cosf (util/math_fast.h): SLEEF-style range reduction
//! plus polynomial, ported with the same coefficients.
pub const M_PI_F: f32 = std::f32::consts::PI;
fn fast_rint(x: f32) -> i32 { x.round_ties_even() as i32 }
fn reduce(x_in: f32) -> (f32, i32) {
    let q = fast_rint(x_in * (1.0 / M_PI_F));
    let qf = q as f32;
    let mut x = x_in;
    x = qf.mul_add(-0.78515625 * 4.0, x);
    x = qf.mul_add(-0.00024187564849853515625 * 4.0, x);
    x = qf.mul_add(-3.7747668102383613586e-08 * 4.0, x);
    x = qf.mul_add(-1.2816720341285448015e-12 * 4.0, x);
    x = (M_PI_F / 2.0) - ((M_PI_F / 2.0) - x);
    (x, q)
}
pub fn fast_sinf(x_in: f32) -> f32 {
    let (mut x, q) = reduce(x_in);
    let s = x * x;
    if q & 1 != 0 { x = -x; }
    let mut u = 2.6083159809786593541503e-06f32;
    u = u.mul_add(s, -0.0001981069071916863322258);
    u = u.mul_add(s, 0.00833307858556509017944336);
    u = u.mul_add(s, -0.166666597127914428710938);
    u = s.mul_add(u * x, x);
    u.clamp(-1.0, 1.0)
}
pub fn fast_cosf(x_in: f32) -> f32 {
    let (x, q) = reduce(x_in);
    let s = x * x;
    let mut u = -2.71811842367242206819355e-07f32;
    u = u.mul_add(s, 2.47990446951007470488548e-05);
    u = u.mul_add(s, -0.00138888787478208541870117);
    u = u.mul_add(s, 0.0416666641831398010253906);
    u = u.mul_add(s, -0.5);
    u = u.mul_add(s, 1.0);
    if q & 1 != 0 { u = -u; }
    u.clamp(-1.0, 1.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fast_sinf_cases() {
        let n = 1001;
        for i in 0..n {
            let delta = 4.0 * M_PI_F / (n - 1) as f32;
            let phi = -2.0 * M_PI_F + i as f32 * delta;
            assert!((fast_sinf(phi) - phi.sin()).abs() <= 1.9e-7, "{phi}");
        }
        assert!((fast_sinf(M_PI_F / 2.0) - 1.0).abs() <= 1e-9);
        assert!((fast_sinf(-M_PI_F / 2.0) + 1.0).abs() <= 1e-9);
        assert!((fast_sinf(1.57085085) - 0.9999999985).abs() <= 1e-9);
        assert!((fast_sinf(-1.57085085) + 0.9999999985).abs() <= 1e-9);
        assert!((fast_sinf(15378.3) + 0.2025494905).abs() <= 2e-4);
        assert!((fast_sinf(-78431.5) - 0.9976474762).abs() <= 2e-4);
    }
    #[test] fn fast_cosf_cases() {
        let n = 1001;
        for i in 0..n {
            let delta = 4.0 * M_PI_F / (n - 1) as f32;
            let phi = -2.0 * M_PI_F + i as f32 * delta;
            assert!((fast_cosf(phi) - phi.cos()).abs() <= 4.5e-7, "{phi}");
        }
        assert!(fast_cosf(M_PI_F / 2.0).abs() <= 3e-7);
        assert!(fast_cosf(-M_PI_F / 2.0).abs() <= 3e-7);
        assert!((fast_cosf(1.57085085) + 0.00005452320508).abs() <= 3e-7);
        assert!((fast_cosf(-1.57085085) + 0.00005452320508).abs() <= 3e-7);
        assert!((fast_cosf(15378.3) + 0.9792720275).abs() <= 2e-4);
        assert!((fast_cosf(-78431.5) - 0.06855299586).abs() <= 2e-4);
    }
}
