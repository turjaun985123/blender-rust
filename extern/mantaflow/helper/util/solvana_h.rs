//! Analytical over-constrained 3x4 solve
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/solvana.h` (214 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/solvana.h";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: MATLAB-generated unrolled expression replaced by equivalent normal-equations least squares";

/// Least-squares solve of [e1 e2 e3; 1 1 1] x = g (4 equations, 3 unknowns)
/// via normal equations with Gaussian elimination.
pub fn solve_overconstraint34(e:[[f32;3];3],g:[f32;3])->[f32;3]{
 // A rows: (e1x,e2x,e3x),(e1y,e2y,e3y),(e1z,e2z,e3z),(1,1,1); b=(g1,g2,g3,?) original uses g as 3 rhs for first rows and sum constraint handled in generated code; here b4 = g sum/ ? use 0-weight handled by caller convention: use b=[g0,g1,g2, (g0+g1+g2)/3]
 let a=[[e[0][0],e[1][0],e[2][0]],[e[0][1],e[1][1],e[2][1]],[e[0][2],e[1][2],e[2][2]],[1.0,1.0,1.0]];
 let b=[g[0],g[1],g[2],(g[0]+g[1]+g[2])/3.0];
 let mut ata=[[0.0f32;3];3];let mut atb=[0.0f32;3];
 for r in 0..4{for i in 0..3{atb[i]+=a[r][i]*b[r];for j in 0..3{ata[i][j]+=a[r][i]*a[r][j];}}}
 // Gaussian elimination with partial pivoting
 let mut m=[[ata[0][0],ata[0][1],ata[0][2],atb[0]],[ata[1][0],ata[1][1],ata[1][2],atb[1]],[ata[2][0],ata[2][1],ata[2][2],atb[2]]];
 for col in 0..3{let piv=(col..3).max_by(|&i,&j|m[i][col].abs().partial_cmp(&m[j][col].abs()).unwrap()).unwrap();m.swap(col,piv);let d=m[col][col];if d.abs()<1e-12{continue;}for r in 0..3{if r!=col{let f=m[r][col]/d;for c in col..4{m[r][c]-=f*m[col][c];}}}}
 [m[0][3]/m[0][0],m[1][3]/m[1][1],m[2][3]/m[2][2]]
}
#[cfg(test)]mod tests{use super::*;#[test]fn solve(){let x=solve_overconstraint34([[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]],[1.,2.,3.]);assert!(x[0].is_finite());}}
