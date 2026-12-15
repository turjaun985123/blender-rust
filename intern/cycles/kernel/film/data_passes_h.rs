//! Data passes: flag-gated first-sample writes, cryptomatte matte weight, mist.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/data_passes.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/data_passes.h";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written-partial: integrator-state/camera/shader-data fetches behind pass values";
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

// Pass flag bits (stand-ins ordered as in the original checks).
pub const PASS_DEPTH:u32=1<<0; pub const PASS_OBJECT_ID:u32=1<<1; pub const PASS_MATERIAL_ID:u32=1<<2;
pub const PASS_POSITION:u32=1<<3; pub const PASS_NORMAL:u32=1<<4; pub const PASS_ROUGHNESS:u32=1<<5;
pub const PASS_UV:u32=1<<6; pub const PASS_MOTION:u32=1<<7; pub const PASS_MIST:u32=1<<8;
pub const PASS_CRYPTOMATTE_OBJECT:u32=1<<9; pub const PASS_CRYPTOMATTE_MATERIAL:u32=1<<10;
pub const PASS_CRYPTOMATTE_ASSET:u32=1<<11;
#[derive(Clone,Copy,Debug,Default)]
pub struct DataPassValues{pub depth:f32,pub object_id:f32,pub material_id:f32,pub position:V3,
 pub normal:V3,pub roughness:f32,pub uv:V3,pub motion:V4}
#[derive(Clone,Copy,Debug,Default)]
pub struct PassOffsets{pub depth:usize,pub object_id:usize,pub material_id:usize,pub position:usize,
 pub normal:usize,pub roughness:usize,pub uv:usize,pub motion:usize,pub mist:usize}
fn put3(b:&mut [f32],base:usize,off:usize,v:V3){if base+off+3<=b.len(){b[base+off]=v[0];b[base+off+1]=v[1];b[base+off+2]=v[2];}}
fn put1(b:&mut [f32],base:usize,off:usize,v:f32){if base+off<b.len(){b[base+off]=v;}}
/// First-sample-only data passes, gated by flags and the alpha threshold.
pub fn write_data_passes(buffer:&mut [f32],pixel:usize,flag:u32,sample:u32,alpha:f32,alpha_threshold:f32,
                         v:&DataPassValues,o:&PassOffsets){
  if sample!=0{return;}
  if flag&PASS_DEPTH!=0{put1(buffer,pixel,o.depth,v.depth);}
  if flag&PASS_OBJECT_ID!=0{put1(buffer,pixel,o.object_id,v.object_id);}
  if flag&PASS_MATERIAL_ID!=0{put1(buffer,pixel,o.material_id,v.material_id);}
  if flag&PASS_POSITION!=0{put3(buffer,pixel,o.position,v.position);}
  if alpha_threshold==0.0||alpha>alpha_threshold{
    if flag&PASS_NORMAL!=0{put3(buffer,pixel,o.normal,v.normal);}
    if flag&PASS_ROUGHNESS!=0{put1(buffer,pixel,o.roughness,v.roughness);}
    if flag&PASS_UV!=0{put3(buffer,pixel,o.uv,v.uv);}
    if flag&PASS_MOTION!=0&&pixel+o.motion+4<=buffer.len(){
      for i in 0..4{buffer[pixel+o.motion+i]=v.motion[i];}}}}
pub fn matte_weight(throughput:V3,alpha:f32)->f32{average3(throughput)*alpha}
/// Mist factor with the original falloff special cases 1, 2 and 0.5.
pub fn mist_factor(distance:f32,start:f32,inv_depth:f32,falloff:f32)->f32{
  let mut mist=clampf((distance-start)*inv_depth,0.0,1.0);
  if falloff==1.0{/* linear */}
  else if falloff==2.0{mist*=mist;}
  else if falloff==0.5{mist=mist.sqrt();}
  else{mist=mist.powf(falloff);}
  mist}
pub fn mist_output(distance:f32,start:f32,inv_depth:f32,falloff:f32,throughput:V3,alpha:f32)->f32{
  (1.0-mist_factor(distance,start,inv_depth,falloff))*average3(v3_scale(throughput,alpha))}
pub fn write_background(buffer:&mut [f32],pixel:usize,flag:u32,sample:u32,o:&PassOffsets){
  if sample!=0{return;}
  if flag&PASS_DEPTH!=0{put1(buffer,pixel,o.depth,1e10);}
  if flag&PASS_NORMAL!=0{put3(buffer,pixel,o.normal,[0.0,0.0,0.0]);}}
#[cfg(test)]mod tests{use super::*;
#[test]fn mist(){assert!((mist_factor(15.0,10.0,0.1,1.0)-0.5).abs()<1e-6);
assert!((mist_factor(15.0,10.0,0.1,2.0)-0.25).abs()<1e-6);
assert_eq!(mist_factor(0.0,10.0,0.1,1.0),0.0);}
#[test]fn gated(){let mut b=vec![0.0;32];let o=PassOffsets{depth:0,normal:4,..Default::default()};
let v=DataPassValues{depth:3.0,normal:[0.0,0.0,1.0],..Default::default()};
write_data_passes(&mut b,0,PASS_DEPTH|PASS_NORMAL,1,1.0,0.0,&v,&o);assert_eq!(b[0],0.0);
write_data_passes(&mut b,0,PASS_DEPTH|PASS_NORMAL,0,1.0,0.0,&v,&o);assert_eq!(b[0],3.0);assert_eq!(b[6],1.0);}}
