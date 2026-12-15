//! Rust equivalent of upstream `intern/cycles/util/math_cdf.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_cdf.cpp";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

pub fn util_cdf_invert(resolution:i32,from:f32,to:f32,cdf:&[f32],
 make_symmetric:bool,inv_cdf:&mut Vec<f32>){
 let cdf_size=cdf.len() as i32;
 debug_assert!(cdf.first()==Some(&0.0)&&cdf.last()==Some(&1.0));
 let inv_resolution=1.0/resolution as f32;let range=to-from;
 inv_cdf.resize(resolution as usize,0.0);
 let upper=|x:f32|cdf.partition_point(|v|*v<=x) as i32;
 if make_symmetric{let half_size=(resolution-1)/2;
  for i in 0..=half_size{let x=i as f32/half_size as f32;
   let mut index=upper(x);
   let t=if index<cdf_size-1{(x-cdf[index as usize])
     /(cdf[(index+1) as usize]-cdf[index as usize])}
    else{index=cdf_size-1;0.0};
   let y=((index as f32+t)/(resolution-1) as f32)*(2.0*range);
   inv_cdf[(half_size+i) as usize]=0.5*(1.0+y);
   inv_cdf[(half_size-i) as usize]=0.5*(1.0-y);}}
 else{for i in 0..resolution{let x=(i as f32+0.5)*inv_resolution;
   let mut index=upper(x)-1;
   let t=if index<cdf_size-1&&index>=0{(x-cdf[index as usize])
     /(cdf[(index+1) as usize]-cdf[index as usize])}
    else{index=resolution;0.0};
   inv_cdf[i as usize]=from+range*(index as f32+t)*inv_resolution;}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn invert_uniform(){let cdf=vec![0.0,0.25,0.5,0.75,1.0];
  let mut inv=Vec::new();util_cdf_invert(4,0.0,1.0,&cdf,false,&mut inv);
  assert_eq!(inv.len(),4);assert!(inv.windows(2).all(|w|w[0]<=w[1]));}}
