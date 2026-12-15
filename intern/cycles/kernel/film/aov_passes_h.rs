//! AOV pass writes into the render buffer.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/aov_passes.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/aov_passes.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";
pub fn pixel_offset(render_pixel_index:u32,pass_stride:usize)->usize{render_pixel_index as usize*pass_stride}
pub fn write_aov_value(buffer:&mut [f32],pixel:usize,pass_aov_value:usize,aov_id:usize,value:f32)->bool{
  match buffer.get_mut(pixel+pass_aov_value+aov_id){Some(s)=>{*s+=value;true}None=>false}}
pub fn write_aov_color(buffer:&mut [f32],pixel:usize,pass_aov_color:usize,aov_id:usize,color:[f32;3])->bool{
  let base=pixel+pass_aov_color+aov_id; if base+4>buffer.len(){return false;}
  buffer[base]+=color[0];buffer[base+1]+=color[1];buffer[base+2]+=color[2];buffer[base+3]+=1.0;true}
#[cfg(test)]mod tests{use super::*;
#[test]fn aov(){let mut b=vec![0.0;16];assert!(write_aov_value(&mut b,0,2,1,0.5));assert_eq!(b[3],0.5);
assert!(write_aov_color(&mut b,0,4,0,[1.0,2.0,3.0]));assert_eq!(&b[4..8],&[1.0,2.0,3.0,1.0]);
assert!(!write_aov_value(&mut b,100,0,0,1.0));}}
