//! Render-buffer pass writes (accumulate/overwrite) and read-backs.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/write.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/write.h";
pub const ORIGINAL_LINES: u32 = 165;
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

pub fn pixel_offset(render_pixel_index:u32,pass_stride:usize)->usize{render_pixel_index as usize*pass_stride}
pub fn pixel_offset_xy(offset:i32,x:i32,y:i32,stride:i32,pass_stride:usize)->usize{
  ((offset+x+y*stride)as usize)*pass_stride}
pub fn write_pass_float(buffer:&mut [f32],at:usize,value:f32){
  if value!=0.0{ if let Some(s)=buffer.get_mut(at){*s+=value;}}}
pub fn write_pass_float3(buffer:&mut [f32],at:usize,value:V3){
  for i in 0..3{write_pass_float(buffer,at+i,value[i]);}}
pub fn write_pass_spectrum(buffer:&mut [f32],at:usize,rgb:V3){write_pass_float3(buffer,at,rgb);}
pub fn write_pass_float4(buffer:&mut [f32],at:usize,value:V4){
  for i in 0..4{write_pass_float(buffer,at+i,value[i]);}}
/// RGBE shared-exponent encode.
pub fn rgb_to_rgbe(rgb:V3)->f32{
  let m=rgb[0].max(rgb[1]).max(rgb[2]);
  if m<1e-32{return 0.0;}
  let e=m.log2().ceil() as i32; let s=256.0/2f32.powi(e);
  let r=(rgb[0]*s)as u32; let g=(rgb[1]*s)as u32; let b=(rgb[2]*s)as u32;
  f32::from_bits(r|(g<<8)|(b<<16)|(((e+128)as u32)<<24))}
pub fn overwrite_rgbe(buffer:&mut [f32],at:usize,value:V3){
  if let Some(s)=buffer.get_mut(at){*s=rgb_to_rgbe(value);}}
pub fn overwrite_float(buffer:&mut [f32],at:usize,value:f32){
  if let Some(s)=buffer.get_mut(at){*s=value;}}
pub fn overwrite_float3(buffer:&mut [f32],at:usize,value:V3){
  for i in 0..3{overwrite_float(buffer,at+i,value[i]);}}
pub fn read_pass_float(buffer:&[f32],at:usize)->f32{buffer.get(at).copied().unwrap_or(0.0)}
pub fn read_pass_float3(buffer:&[f32],at:usize)->V3{
  [read_pass_float(buffer,at),read_pass_float(buffer,at+1),read_pass_float(buffer,at+2)]}
pub fn read_pass_float4(buffer:&[f32],at:usize)->V4{
  [read_pass_float(buffer,at),read_pass_float(buffer,at+1),read_pass_float(buffer,at+2),read_pass_float(buffer,at+3)]}
pub fn rgbe_to_rgb(packed:f32)->V3{
  let b=packed.to_bits(); let e=((b>>24)&0xFF)as i32; if e==0{return [0.0;3];}
  let s=2f32.powi(e-136);
  [((b&0xFF)as f32+0.5)*s,(((b>>8)&0xFF)as f32+0.5)*s,(((b>>16)&0xFF)as f32+0.5)*s]}
pub fn read_pass_rgbe(buffer:&[f32],at:usize)->V3{rgbe_to_rgb(read_pass_float(buffer,at))}
#[cfg(test)]mod tests{use super::*;
#[test]fn write_read(){let mut b=vec![0.0;8];write_pass_float3(&mut b,0,[1.0,2.0,3.0]);
write_pass_float4(&mut b,4,[1.0,1.0,1.0,1.0]);assert_eq!(read_pass_float3(&b,0),[1.0,2.0,3.0]);
overwrite_float(&mut b,0,9.0);assert_eq!(b[0],9.0);
overwrite_rgbe(&mut b,1,[1.0,0.5,0.25]);let rgb=read_pass_rgbe(&b,1);assert!((rgb[0]-1.0).abs()<0.01);}}
