//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/distortion_models.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Iterative distortion inverses. Upstream wraps each apply function in
//! a Levenberg-Marquardt cost functor seeded with the undistorted
//! guess ((image-pp)/focal); here a damped Newton iteration on the
//! same 2-residual system. ApplyNuke inverts InvertNuke numerically.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/distortion_models.cc";
pub const ORIGINAL_LINES: u32 = 432;
pub const STATUS: &str = "written-partial: Levenberg-Marquardt solver replaced by damped Newton iteration (same residuals/initial guess)";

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

/// Dense Gaussian elimination with partial pivoting; None if singular.
pub fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n=b.len();
    for col in 0..n {
        let mut piv=col;
        for r in col+1..n { if a[r][col].abs()>a[piv][col].abs() { piv=r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col,piv); b.swap(col,piv);
        let d=a[col][col];
        for r in 0..n { if r!=col { let f=a[r][col]/d;
            for c in col..n { a[r][c]-=f*a[col][c]; } b[r]-=f*b[col]; } }
    }
    Some((0..n).map(|i| b[i]/a[i][i]).collect())
}
/// Smallest-eigenvalue eigenvector of a symmetric matrix (cyclic Jacobi).
pub fn smallest_eigenvector_sym(input:&[Vec<f64>])->Vec<f64>{
    let n=input.len(); let mut a=input.to_vec();
    let mut v=vec![vec![0.0;n];n]; for i in 0..n { v[i][i]=1.0; }
    for _ in 0..100 {
        let mut off=0.0; for i in 0..n { for j in i+1..n { off+=a[i][j]*a[i][j]; } }
        if off < 1e-30 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta=0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
            let (s,c)=(theta.sin(),theta.cos());
            for k in 0..n {
                let (akp,akq)=(a[k][p],a[k][q]);
                a[k][p]=c*akp-s*akq; a[k][q]=s*akp+c*akq;
            }
            for k in 0..n {
                let (apk,aqk)=(a[p][k],a[q][k]);
                a[p][k]=c*apk-s*aqk; a[q][k]=s*apk+c*aqk;
            }
            for k in 0..n {
                let (vkp,vkq)=(v[k][p],v[k][q]);
                v[k][p]=c*vkp-s*vkq; v[k][q]=s*vkp+c*vkq;
            }
        } }
    }
    let mut idx=0; for i in 1..n { if a[i][i]<a[idx][idx] { idx=i; } }
    (0..n).map(|i| v[i][idx]).collect()
}
/// Null vector of a homogeneous system A x = 0 (least squares, |x|=1).
pub fn null_vector(rows:&[Vec<f64>], n:usize)->Vec<f64>{
    let mut ata=vec![vec![0.0;n];n];
    for row in rows { for i in 0..n { for j in 0..n { ata[i][j]+=row[i]*row[j]; } } }
    smallest_eigenvector_sym(&ata)
}
/// One Gauss-Newton / Levenberg step helper: solves (J^T J + lam I) d = -J^T r.
pub fn lm_step(jac:&[Vec<f64>], res:&[f64], lambda:f64)->Option<Vec<f64>>{
    let n=jac.first().map_or(0,|r| r.len());
    let mut ata=vec![vec![0.0;n];n]; let mut atb=vec![0.0;n];
    for (row,&r) in jac.iter().zip(res) {
        for i in 0..n { atb[i]-=row[i]*r; for j in 0..n { ata[i][j]+=row[i]*row[j]; } }
    }
    for i in 0..n { ata[i][i]+=lambda; }
    solve_linear(ata,atb)
}

/// Damped Newton solve of apply(u) = target, seeded at `guess`.
fn invert_numeric<F: Fn(f64,f64)->[f64;2]>(apply: F, target: [f64;2], guess: [f64;2]) -> [f64;2] {
    let mut u = guess;
    for _ in 0..50 {
        let f = apply(u[0], u[1]);
        let r = [f[0]-target[0], f[1]-target[1]];
        if r[0]*r[0] + r[1]*r[1] < 1e-24 { break; }
        let h = 1e-7;
        let fx = apply(u[0]+h, u[1]);
        let fy = apply(u[0], u[1]+h);
        let jac = vec![
            vec![(fx[0]-f[0])/h, (fy[0]-f[0])/h],
            vec![(fx[1]-f[1])/h, (fy[1]-f[1])/h],
        ];
        match lm_step(&jac, &r, 1e-12) {
            Some(d) => { u[0] += d[0]; u[1] += d[1]; }
            None => break,
        }
    }
    u
}
#[allow(clippy::too_many_arguments)]
pub fn invert_polynomial_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, k3: f64, p1: f64, p2: f64,
    image_x: f64, image_y: f64) -> [f64; 2] {
    invert_numeric(
        |x,y| apply_polynomial_distortion_model(focal_length_x,focal_length_y,
            principal_point_x,principal_point_y,k1,k2,k3,p1,p2,x,y),
        [image_x, image_y],
        [(image_x-principal_point_x)/focal_length_x,
         (image_y-principal_point_y)/focal_length_y])
}
#[allow(clippy::too_many_arguments)]
pub fn invert_division_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, image_x: f64, image_y: f64) -> [f64; 2] {
    invert_numeric(
        |x,y| apply_division_distortion_model(focal_length_x,focal_length_y,
            principal_point_x,principal_point_y,k1,k2,x,y),
        [image_x, image_y],
        [(image_x-principal_point_x)/focal_length_x,
         (image_y-principal_point_y)/focal_length_y])
}
#[allow(clippy::too_many_arguments)]
pub fn invert_brown_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    k1: f64, k2: f64, k3: f64, k4: f64, p1: f64, p2: f64,
    image_x: f64, image_y: f64) -> [f64; 2] {
    invert_numeric(
        |x,y| apply_brown_distortion_model(focal_length_x,focal_length_y,
            principal_point_x,principal_point_y,k1,k2,k3,k4,p1,p2,x,y),
        [image_x, image_y],
        [(image_x-principal_point_x)/focal_length_x,
         (image_y-principal_point_y)/focal_length_y])
}
/// Apply Nuke model: numerically invert `invert_nuke_distortion_model`,
/// seeded with normalized*focal + principal point (upstream seed).
#[allow(clippy::too_many_arguments)]
pub fn apply_nuke_distortion_model(
    focal_length_x: f64, focal_length_y: f64,
    principal_point_x: f64, principal_point_y: f64,
    image_width: i32, image_height: i32,
    k1: f64, k2: f64, p1: f64, p2: f64,
    normalized_x: f64, normalized_y: f64) -> [f64; 2] {
    invert_numeric(
        |x,y| invert_nuke_distortion_model(focal_length_x,focal_length_y,
            principal_point_x,principal_point_y,image_width,image_height,
            k1,k2,p1,p2,x,y),
        [normalized_x, normalized_y],
        [normalized_x*focal_length_x + principal_point_x,
         normalized_y*focal_length_y + principal_point_y])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips() {
        let img = apply_polynomial_distortion_model(1300.0,1300.0,640.0,540.0,-0.2,-0.1,-0.05,0.01,-0.02,0.3,-0.2);
        let n = invert_polynomial_distortion_model(1300.0,1300.0,640.0,540.0,-0.2,-0.1,-0.05,0.01,-0.02,img[0],img[1]);
        assert!((n[0]-0.3).abs() < 1e-9 && (n[1]+0.2).abs() < 1e-9);
        let img = apply_nuke_distortion_model(1000.0,1000.0,640.0,360.0,1280,720,0.1,-0.02,0.01,0.0,0.2,0.1);
        let n = invert_nuke_distortion_model(1000.0,1000.0,640.0,360.0,1280,720,0.1,-0.02,0.01,0.0,img[0],img[1]);
        assert!((n[0]-0.2).abs() < 1e-9 && (n[1]-0.1).abs() < 1e-9);
    }
}
