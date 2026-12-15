//! Rust equivalent of upstream `intern/cycles/util/math_cdf.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_cdf.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

pub fn util_cdf_evaluate(resolution:i32,from:f32,to:f32,
 functor:impl Fn(f32)->f32,cdf:&mut Vec<f32>){
 let range=to-from;cdf.resize((resolution+1) as usize,0.0);cdf[0]=0.0;
 for i in 0..resolution{let x=from+range*i as f32/(resolution-1) as f32;
  cdf[(i+1) as usize]=cdf[i as usize]+functor(x).abs();}
 let fac=if cdf[resolution as usize]==0.0{0.0}else{1.0/cdf[resolution as usize]};
 for v in cdf.iter_mut(){*v*=fac;}
 cdf[resolution as usize]=1.0;}

pub fn util_cdf_inverted(resolution:i32,from:f32,to:f32,functor:impl Fn(f32)->f32,
 make_symmetric:bool,inv_cdf:&mut Vec<f32>){
 let mut cdf=Vec::new();
 util_cdf_evaluate(resolution-1,from,to,functor,&mut cdf);
 util_cdf_invert(resolution,from,to,&cdf,make_symmetric,inv_cdf);}
// Standalone copy of the inversion so this header equivalent is usable alone.
pub fn util_cdf_invert(resolution:i32,from:f32,to:f32,cdf:&[f32],
 make_symmetric:bool,inv_cdf:&mut Vec<f32>){
 let cdf_size=cdf.len() as i32;let range=to-from;
 inv_cdf.resize(resolution as usize,0.0);
 let upper=|x:f32|cdf.partition_point(|v|*v<=x) as i32;
 if make_symmetric{let half=(resolution-1)/2;
  for i in 0..=half{let x=i as f32/half as f32;let mut index=upper(x);
   let t=if index<cdf_size-1{(x-cdf[index as usize])
     /(cdf[(index+1) as usize]-cdf[index as usize])}
    else{index=cdf_size-1;0.0};
   let y=((index as f32+t)/(resolution-1) as f32)*(2.0*range);
   inv_cdf[(half+i) as usize]=0.5*(1.0+y);
   inv_cdf[(half-i) as usize]=0.5*(1.0-y);}}
 else{let inv_res=1.0/resolution as f32;
  for i in 0..resolution{let x=(i as f32+0.5)*inv_res;
   let mut index=upper(x)-1;
   let t=if index<cdf_size-1&&index>=0{(x-cdf[index as usize])
     /(cdf[(index+1) as usize]-cdf[index as usize])}
    else{index=resolution;0.0};
   inv_cdf[i as usize]=from+range*(index as f32+t)*inv_res;}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn evaluate_normalizes(){let mut cdf=Vec::new();
  util_cdf_evaluate(4,0.0,1.0,|_|1.0,&mut cdf);
  assert_eq!(cdf.len(),5);assert_eq!(*cdf.last().unwrap(),1.0);}}
