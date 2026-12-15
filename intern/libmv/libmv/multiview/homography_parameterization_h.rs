//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/homography_parameterization.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/homography_parameterization.h";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";
/// Normalised 2D homography parameterisation: 8 parameters, H[2][2] = 1.
/// Parameter order is row-major skipping the last entry, as upstream.
pub struct Homography2dNormalizedParameterization;
impl Homography2dNormalizedParameterization {
    pub const NUM_PARAMETERS: usize = 8;
    pub fn to(h: &[f64; 8]) -> [[f64;3];3] {
        [[h[0],h[1],h[2]],[h[3],h[4],h[5]],[h[6],h[7],1.0]]
    }
    pub fn from(big_h: &[[f64;3];3]) -> [f64; 8] {
        let s = if big_h[2][2].abs() > 1e-300 { 1.0/big_h[2][2] } else { 1.0 };
        [big_h[0][0]*s,big_h[0][1]*s,big_h[0][2]*s,
         big_h[1][0]*s,big_h[1][1]*s,big_h[1][2]*s,
         big_h[2][0]*s,big_h[2][1]*s]
    }
}
/// Normalised 3D homography (4x4) parameterisation: 15 parameters, H[3][3]=1.
pub struct Homography3dNormalizedParameterization;
impl Homography3dNormalizedParameterization {
    pub const NUM_PARAMETERS: usize = 15;
    pub fn to(h: &[f64; 15]) -> [[f64;4];4] {
        [[h[0],h[1],h[2],h[3]],[h[4],h[5],h[6],h[7]],
         [h[8],h[9],h[10],h[11]],[h[12],h[13],h[14],1.0]]
    }
    pub fn from(big_h: &[[f64;4];4]) -> [f64; 15] {
        let s = if big_h[3][3].abs() > 1e-300 { 1.0/big_h[3][3] } else { 1.0 };
        let mut o = [0.0;15];
        for i in 0..15 { o[i] = big_h[i/4][i%4]*s; }
        o
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip_2d() {
        let h = [[2.0,0.0,1.0],[0.0,2.0,3.0],[0.1,0.2,2.0]];
        let p = Homography2dNormalizedParameterization::from(&h);
        let back = Homography2dNormalizedParameterization::to(&p);
        assert_eq!(back[2][2], 1.0);
        assert!((back[0][0]-1.0).abs() < 1e-12);
        assert!((back[2][0]-0.05).abs() < 1e-12);
    }
    #[test] fn round_trip_3d() {
        let mut h = [[0.0;4];4];
        for i in 0..4 { h[i][i] = 2.0; }
        h[0][3] = 4.0;
        let p = Homography3dNormalizedParameterization::from(&h);
        let back = Homography3dNormalizedParameterization::to(&p);
        assert_eq!(back[3][3], 1.0);
        assert!((back[0][3]-2.0).abs() < 1e-12);
    }
}
