//! Shader-data setup: transforms, sample/background/volume/displace entry points.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/shader_data.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/shader_data.h";
pub const ORIGINAL_LINES: u32 = 496;
pub const STATUS: &str = "written-partial: per-primitive setup fetches (triangle/curve/point/volume), closure allocation";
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

#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderData{pub p:V3,pub n:V3,pub ng:V3,pub i:V3,pub shader:i32,pub object:i32,
 pub prim:i32,pub u:f32,pub v:f32,pub ray_length:f32,pub time:f32,pub num_closure:i32,
 pub lcg_state:u32,pub object_flag:u32}
pub fn setup_object_transforms(object_flag:u32,has_transform:bool)->(bool,bool){
  (has_transform,object_flag!=0)}
pub fn setup_from_sample(p:V3,n:V3,ng:V3,wi:V3,shader:i32,object:i32,prim:i32,u:f32,v:f32,t:f32)->ShaderData{
  ShaderData{p,n,ng,i:v3_scale(wi,-1.0),shader,object,prim,u,v,ray_length:t,
    time:0.5,num_closure:0,lcg_state:0,object_flag:0}}
pub fn setup_from_background(dir:V3,shader:i32)->ShaderData{
  ShaderData{p:v3_scale(dir,1e10),n:v3_scale(dir,-1.0),ng:v3_scale(dir,-1.0),
    i:v3_scale(dir,-1.0),shader,object:-1,prim:-1,u:0.0,v:0.0,ray_length:1e10,
    time:0.5,num_closure:0,lcg_state:0,object_flag:0}}
pub fn setup_from_volume(p:V3,wi:V3,shader:i32,object:i32)->ShaderData{
  ShaderData{p,n:[0.0;3],ng:[0.0;3],i:v3_scale(wi,-1.0),shader,object,prim:-1,
    u:0.0,v:0.0,ray_length:0.0,time:0.5,num_closure:0,lcg_state:0,object_flag:0}}
pub fn setup_from_displace(sd:&mut ShaderData){sd.lcg_state=0;sd.num_closure=0;}
pub fn setup_from_curve(sd:&mut ShaderData,p:V3,n:V3){sd.p=p;sd.n=n;sd.ng=n;}
pub fn setup_wavelength(wavelength:f32)->f32{clampf(wavelength,380.0,780.0)}
pub fn facing(sd:&ShaderData)->bool{v3_dot(sd.ng,sd.i)>0.0}
pub fn flip_normal_if_backfacing(sd:&mut ShaderData){
  if !facing(sd){sd.n=v3_scale(sd.n,-1.0);}}
#[cfg(test)]mod tests{use super::*;
#[test]fn sd(){let mut sd=setup_from_sample([0.0;3],[0.0,0.0,1.0],[0.0,0.0,1.0],[0.0,0.0,-1.0],1,2,3,0.25,0.25,5.0);
assert!(facing(&sd));setup_from_displace(&mut sd);assert_eq!(sd.num_closure,0);
let bg=setup_from_background([0.0,0.0,1.0],7);assert_eq!(bg.object,-1);
assert_eq!(setup_wavelength(100.0),380.0);}}
