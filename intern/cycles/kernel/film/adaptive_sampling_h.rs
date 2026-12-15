//! Adaptive sampling convergence check and aux-buffer filter passes.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/adaptive_sampling.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/adaptive_sampling.h";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

pub const ERROR_EPSILON:f32=0.0001;
pub fn need_sample_pixel(aux_w:f32)->bool{aux_w==0.0}
/// Convergence: compare combined pass against aux estimate; returns true
/// when the pixel still needs samples. Writes aux=(I.xyz, error flag) via out.
pub fn convergence_check(combined:V4,aux:V4,sample_count:f32,exposure:f32,threshold:f32,reset:bool,out:&mut V4)->bool{
  if !reset&&aux[3]!=0.0{*out=aux;return aux[3]>0.0;}
  if sample_count<=0.0{*out=[combined[0],combined[1],combined[2],1.0];return true;}
  let scale=exposure/sample_count;
  let diff=((combined[0]-aux[0]).abs()+(combined[1]-aux[1]).abs()+(combined[2]-aux[2]).abs())*scale;
  let intensity=(combined[0]+combined[1]+combined[2])*scale;
  let normalize=intensity.max(threshold);
  let error=diff/(ERROR_EPSILON+normalize);
  let needs=error>threshold;
  *out=[combined[0],combined[1],combined[2],if needs{1.0}else{-1.0}];
  needs}
/// Horizontal filter: a converged pixel flanked by unconverged neighbours
/// (or vice versa) is reset so sampling regions stay coherent.
pub fn filter_axis(flags:&mut [f32]){
  let n=flags.len(); if n<3{return;}
  let src:Vec<f32>=flags.to_vec();
  for i in 1..n-1{
    if src[i]==0.0{continue;}
    let left=src[i-1]; let right=src[i+1];
    if (src[i]>0.0&&left<0.0&&right<0.0)||(src[i]<0.0&&left>0.0&&right>0.0){flags[i]=0.0;}}}
pub fn filter_x(flags:&mut [f32],width:usize,height:usize){
  for y in 0..height{let s=y*width; if s+width<=flags.len(){filter_axis(&mut flags[s..s+width]);}}}
pub fn filter_y(flags:&mut [f32],width:usize,height:usize){
  for x in 0..width{let mut col:Vec<f32>=(0..height).map(|y|flags[y*width+x]).collect();
    filter_axis(&mut col); for y in 0..height{flags[y*width+x]=col[y];}}}
pub fn pixel_index(offset:i32,x:i32,y:i32,stride:i32)->i32{offset+x+y*stride}
#[cfg(test)]mod tests{use super::*;
#[test]fn converge(){let mut out=[0.0;4];
assert!(convergence_check([10.0,10.0,10.0,1.0],[0.0;4],1.0,1.0,0.01,false,&mut out));
assert!(!convergence_check([1.0,1.0,1.0,1.0],[1.0,1.0,1.0,0.0],16.0,1.0,0.01,false,&mut out));
assert_eq!(out[3],-1.0);assert!(need_sample_pixel(0.0));}
#[test]fn filt(){let mut f=vec![1.0,-1.0,1.0];filter_axis(&mut f);assert_eq!(f[1],0.0);}}
