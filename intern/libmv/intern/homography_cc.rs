//! Homography from Euclidean correspondences via DLT normal equations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/homography.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/homography.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Homography=[[f64;3];3];
fn solve_linear(mut a:Vec<Vec<f64>>,mut b:Vec<f64>)->Option<Vec<f64>>{
 let n=b.len();
 for col in 0..n{
  let pivot=(col..n).max_by(|&r1,&r2|
    a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap())?;
  if a[pivot][col].abs()<1e-12{return None;}
  a.swap(col,pivot);b.swap(col,pivot);
  for row in 0..n{if row!=col{
   let f=a[row][col]/a[col][col];
   for k in col..n{a[row][k]-=f*a[col][k];}
   b[row]-=f*b[col];}}}
 Some((0..n).map(|i|b[i]/a[i][i]).collect())}
/// DLT with h33 fixed to 1; least squares over all correspondences.
pub fn homography_2d_from_correspondences_euc(x1:&[[f64;2]],x2:&[[f64;2]])
 ->Option<Homography>{
 if x1.len()!=x2.len()||x1.len()<4{return None;}
 let mut ata=vec![vec![0.0;8];8];let mut atb=vec![0.0;8];
 for (p,q) in x1.iter().zip(x2.iter()){
  let rows=[([p[0],p[1],1.0,0.0,0.0,0.0,-q[0]*p[0],-q[0]*p[1]],q[0]),
            ([0.0,0.0,0.0,p[0],p[1],1.0,-q[1]*p[0],-q[1]*p[1]],q[1])];
  for (row,rhs) in rows{
   for i in 0..8{atb[i]+=row[i]*rhs;
    for j in 0..8{ata[i][j]+=row[i]*row[j];}}}}
 let h=solve_linear(ata,atb)?;
 Some([[h[0],h[1],h[2]],[h[3],h[4],h[5]],[h[6],h[7],1.0]])}
pub fn apply_homography(h:&Homography,p:[f64;2])->[f64;2]{
 let w=h[2][0]*p[0]+h[2][1]*p[1]+h[2][2];
 [(h[0][0]*p[0]+h[0][1]*p[1]+h[0][2])/w,
  (h[1][0]*p[0]+h[1][1]*p[1]+h[1][2])/w]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn recovers_translation_scale(){
  let x1=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0],[2.0,3.0]];
  let x2:Vec<[f64;2]>=x1.iter().map(|p|[2.0*p[0]+5.0,2.0*p[1]-3.0]).collect();
  let h=homography_2d_from_correspondences_euc(&x1,&x2).unwrap();
  let q=apply_homography(&h,[2.0,3.0]);
  assert!((q[0]-9.0).abs()<1e-9&&(q[1]-3.0).abs()<1e-9);
  assert!(homography_2d_from_correspondences_euc(&x1[..3],&x2[..3]).is_none());}}
