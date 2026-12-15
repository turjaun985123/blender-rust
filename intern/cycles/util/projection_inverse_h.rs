//! Rust conversion of upstream Blender file `intern/cycles/util/projection_inverse.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/projection_inverse.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Gauss-Jordan inverse of a 4x4 row-major matrix; false if singular.
/// On success `r` (initially identity) holds the inverse.
pub fn projection_inverse_impl(r:&mut [[f32;4];4],m:&mut [[f32;4];4])->bool{
 for i in 0..4{
  let mut pivot=i; let mut pivotsize=m[i][i].abs();
  for j in i+1..4{let tmp=m[j][i].abs();if tmp>pivotsize{pivot=j;pivotsize=tmp;}}
  if pivotsize==0.0{return false;}
  if pivot!=i{m.swap(i,pivot);r.swap(i,pivot);}
  for j in i+1..4{let f=m[j][i]/m[i][i];
   for k in 0..4{m[j][k]-=f*m[i][k];r[j][k]-=f*r[i][k];}}
 }
 for i in (0..4).rev(){
  let f=m[i][i]; if f==0.0{return false;}
  for j in 0..4{m[i][j]/=f;r[i][j]/=f;}
  for j in 0..i{let f=m[j][i];for k in 0..4{m[j][k]-=f*m[i][k];r[j][k]-=f*r[i][k];}}
 }
 true}
pub fn inverse4(m:[[f32;4];4])->Option<[[f32;4];4]>{
 let mut r=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
 let mut mm=m; if projection_inverse_impl(&mut r,&mut mm){Some(r)}else{None}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let inv=inverse4([[2.0,0.0,0.0,0.0],[0.0,4.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]).unwrap();
 assert!((inv[0][0]-0.5).abs()<1e-6);assert!(inverse4([[0.0;4];4]).is_none());}}
