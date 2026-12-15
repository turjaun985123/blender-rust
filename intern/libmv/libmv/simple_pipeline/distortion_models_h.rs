//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/distortion_models.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Distortion model types and the inline apply/invert formulas
//! (polynomial, division, Brown apply; Nuke invert). The iterative
//! inverses are declared here and implemented in distortion_models_cc.rs.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/distortion_models.h";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistortionModelType { Polynomial, Division, Nuke, Brown }

/// Apply polynomial distortion: normalized -> image pixels.
/// r2=x^2+y^2; coeff=1+k1 r2+k2 r2^2+k3 r2^3;
/// xd = x*coeff + 2 p1 x y + p2 (r2 + 2 x^2)   (tangential terms)
/// yd = y*coeff + 2 p2 x y + p1 (r2 + 2 y^2)
#[allow(clippy::too_many_arguments)]
pub fn apply_polynomial_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, k3: f64, p1: f64, p2: f64,
    normalized_x: f64, normalized_y: f64) -> [f64; 2] {
    let (x, y) = (normalized_x, normalized_y);
    let r2 = x*x + y*y;
    let r_coeff = 1.0 + k1*r2 + k2*r2*r2 + k3*r2*r2*r2;
    let xd = x*r_coeff + 2.0*p1*x*y + p2*(r2 + 2.0*x*x);
    let yd = y*r_coeff + 2.0*p2*x*y + p1*(r2 + 2.0*y*y);
    [focal_length_x*xd + principal_point_x, focal_length_y*yd + principal_point_y]
}
/// Division model: xd = x / (1 + k1 r2 + k2 r2^2), same for yd.
#[allow(clippy::too_many_arguments)]
pub fn apply_division_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, normalized_x: f64, normalized_y: f64) -> [f64; 2] {
    let (x, y) = (normalized_x, normalized_y);
    let r2 = x*x + y*y;
    let denom = 1.0 + k1*r2 + k2*r2*r2;
    [focal_length_x*(x/denom) + principal_point_x,
     focal_length_y*(y/denom) + principal_point_y]
}
/// Brown model: coeff = 1 + (((k4 r2 + k3) r2 + k2) r2 + k1) r2;
/// tx = p1 (r2+2x^2) + p2 (2xy); ty = p2 (r2+2y^2) + p1 (2xy).
/// NOTE tangential p1/p2 roles are swapped vs the polynomial model,
/// exactly as upstream.
#[allow(clippy::too_many_arguments)]
pub fn apply_brown_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, k3: f64, k4: f64, p1: f64, p2: f64,
    normalized_x: f64, normalized_y: f64) -> [f64; 2] {
    let (x, y) = (normalized_x, normalized_y);
    let (x2, y2, xy2) = (x*x, y*y, 2.0*x*y);
    let r2 = x2 + y2;
    let r_coeff = 1.0 + (((k4*r2 + k3)*r2 + k2)*r2 + k1)*r2;
    let tx = p1*(r2 + 2.0*x2) + p2*xy2;
    let ty = p2*(r2 + 2.0*y2) + p1*xy2;
    [focal_length_x*(x*r_coeff + tx) + principal_point_x,
     focal_length_y*(y*r_coeff + ty) + principal_point_y]
}
/// Nuke anamorphic inverse (closed form upstream): with distorted
/// coordinates relative to the principal point, scaled by half the
/// larger image dimension m:
///   xu = xd / (1 + k1 rd2 + k2 rd2^2 + p1 yd^2)
///   yu = yd / (1 + k1 rd2 + k2 rd2^2 + p2 xd^2)
/// (Nuke k0,k1,k2,k3 correspond to Blender k1,k2,p1,p2.)
#[allow(clippy::too_many_arguments)]
pub fn invert_nuke_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    image_width: i32, image_height: i32,
    k1: f64, k2: f64, p1: f64, p2: f64,
    image_x: f64, image_y: f64) -> [f64; 2] {
    let max_half = image_width.max(image_height) as f64 * 0.5;
    if max_half == 0.0 {
        // Upstream degenerate branch (yields 0,0).
        return [image_x*max_half/focal_length_x, image_y*max_half/focal_length_y];
    }
    let xd = (image_x - principal_point_x)/max_half;
    let yd = (image_y - principal_point_y)/max_half;
    let (xd2, yd2) = (xd*xd, yd*yd);
    let rd2 = xd2 + yd2;
    let xu = xd/(1.0 + k1*rd2 + k2*rd2*rd2 + p1*yd2);
    let yu = yd/(1.0 + k1*rd2 + k2*rd2*rd2 + p2*xd2);
    [xu*max_half/focal_length_x, yu*max_half/focal_length_y]
}

#[allow(clippy::too_many_arguments)]
pub type InvertPolynomialFn = fn(f64,f64,f64,f64,f64,f64,f64,f64,f64,f64,f64) -> [f64;2];
#[allow(clippy::too_many_arguments)]
pub type InvertDivisionFn = fn(f64,f64,f64,f64,f64,f64,f64,f64) -> [f64;2];
#[allow(clippy::too_many_arguments)]
pub type ApplyNukeFn = fn(f64,f64,f64,f64,i32,i32,f64,f64,f64,f64,f64,f64) -> [f64;2];
#[allow(clippy::too_many_arguments)]
pub type InvertBrownFn = fn(f64,f64,f64,f64,f64,f64,f64,f64,f64,f64,f64,f64) -> [f64;2];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_when_coefficients_zero() {
        let p = apply_polynomial_distortion_model(100.0,100.0,10.0,20.0,0.0,0.0,0.0,0.0,0.0,0.5,-0.25);
        assert_eq!(p, [60.0, -5.0]);
        let b = apply_brown_distortion_model(100.0,100.0,10.0,20.0,0.0,0.0,0.0,0.0,0.0,0.0,0.5,-0.25);
        assert_eq!(b, [60.0, -5.0]);
    }
}
