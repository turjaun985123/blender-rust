//! Cycles SVM `wavelength` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/wavelength.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/wavelength.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: CIE XYZ table approximated analytically, xyz_to_rgb matrix stand-in";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// Approximate CIE XYZ colour-matching response at wavelength (nm) via
/// Gaussian lobes; original uses tabulated svm_math_wavelength_color_xyz.
pub fn wavelength_color_xyz(lambda_nm: f32) -> Float3 {
    let g = |mu: f32, s1: f32, s2: f32| {
        let s = if lambda_nm < mu { s1 } else { s2 };
        let d = (lambda_nm - mu) / s; (-0.5 * d * d).exp()
    };
    [1.056*g(599.8,37.9,31.0) + 0.362*g(442.0,16.0,26.7) - 0.065*g(501.1,20.4,26.2),
     0.821*g(568.8,46.9,40.5) + 0.286*g(530.9,16.3,31.1),
     1.217*g(437.0,11.8,36.0) + 0.681*g(459.0,26.0,13.8)]
}
/// sRGB XYZ->RGB matrix stand-in for kernel colorspace conversion.
pub fn xyz_to_rgb(xyz: Float3) -> Float3 {
    [ 3.2406*xyz[0] - 1.5372*xyz[1] - 0.4986*xyz[2],
     -0.9689*xyz[0] + 1.8758*xyz[1] + 0.0415*xyz[2],
      0.0557*xyz[0] - 0.2040*xyz[1] + 1.0570*xyz[2]]
}
pub fn svm_node_wavelength(lambda_nm: f32) -> Float3 {
    let c = scale(xyz_to_rgb(wavelength_color_xyz(lambda_nm)), 1.0 / 2.52);
    [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let c=svm_node_wavelength(550.0); assert!(c[1]>0.0); }
}
