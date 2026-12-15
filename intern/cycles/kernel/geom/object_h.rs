//! Object transforms, object/particle properties, BVH direction helpers.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/object.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/object.h";
pub const ORIGINAL_LINES: u32 = 516;
pub const STATUS: &str = "written-partial: kernel object-array fetches, particle attribute arrays, BVH instance stack wiring";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum ObjectTransform{WorldToObject=0,ObjectToWorld=1}
pub const OBJECT_PASS_MOTION_PRE:i32=0; pub const OBJECT_PASS_MOTION_POST:i32=1;
/// Row-major 3x4 affine transform.
pub type Transform=[f32;12];
pub const IDENTITY:Transform=[1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0];
pub fn transform_point(t:&Transform,p:V3)->V3{
  [t[0]*p[0]+t[1]*p[1]+t[2]*p[2]+t[3],
   t[4]*p[0]+t[5]*p[1]+t[6]*p[2]+t[7],
   t[8]*p[0]+t[9]*p[1]+t[10]*p[2]+t[11]]}
pub fn transform_dir(t:&Transform,d:V3)->V3{
  [t[0]*d[0]+t[1]*d[1]+t[2]*d[2],t[4]*d[0]+t[5]*d[1]+t[6]*d[2],t[8]*d[0]+t[9]*d[1]+t[10]*d[2]]}
pub fn transform_normal(t:&Transform,n:V3)->V3{v3_norm(transform_dir(t,n))}
pub fn determinant(t:&Transform)->f32{
  t[0]*(t[5]*t[10]-t[6]*t[9])-t[1]*(t[4]*t[10]-t[6]*t[8])+t[2]*(t[4]*t[9]-t[5]*t[8])}
pub fn inverse(t:&Transform)->Option<Transform>{
  let det=determinant(t);if det==0.0{return None;}
  let inv=1.0/det;
  let a=[(t[5]*t[10]-t[6]*t[9])*inv,(t[2]*t[9]-t[1]*t[10])*inv,(t[1]*t[6]-t[2]*t[5])*inv,
         (t[6]*t[8]-t[4]*t[10])*inv,(t[0]*t[10]-t[2]*t[8])*inv,(t[2]*t[4]-t[0]*t[6])*inv,
         (t[4]*t[9]-t[5]*t[8])*inv,(t[1]*t[8]-t[0]*t[9])*inv,(t[0]*t[5]-t[1]*t[4])*inv];
  let tr=[t[3],t[7],t[11]];
  let it=[-(a[0]*tr[0]+a[1]*tr[1]+a[2]*tr[2]),-(a[3]*tr[0]+a[4]*tr[1]+a[5]*tr[2]),-(a[6]*tr[0]+a[7]*tr[1]+a[8]*tr[2])];
  Some([a[0],a[1],a[2],it[0],a[3],a[4],a[5],it[1],a[6],a[7],a[8],it[2]])}
pub fn interpolate_transform(a:&Transform,b:&Transform,t:f32)->Transform{
  let mut r=[0.0;12];for i in 0..12{r[i]=a[i]+(b[i]-a[i])*t;}r}
pub fn fetch_transform_motion(steps:&[Transform],time:f32)->Transform{
  if steps.is_empty(){return IDENTITY;}
  if steps.len()==1{return steps[0];}
  let x=clampf(time,0.0,1.0)*(steps.len()-1)as f32;
  let i=(x.floor()as usize).min(steps.len()-2);
  interpolate_transform(&steps[i],&steps[i+1],x-i as f32)}
pub fn negative_scale_applied(object_flag:u32,flag_negative_scale:u32)->bool{object_flag&flag_negative_scale!=0}
#[derive(Clone,Copy,Debug,Default)]
pub struct ObjectProps{pub location:V3,pub color:V3,pub alpha:f32,pub pass_id:f32,
 pub lightgroup:i32,pub random_number:f32,pub particle_id:i32,pub volume_density:f32,
 pub cryptomatte_id:f32,pub cryptomatte_asset_id:f32}
pub fn shader_pass_id(shader_pass_id:f32)->i32{shader_pass_id as i32}
#[derive(Clone,Copy,Debug,Default)]
pub struct ParticleProps{pub index:u32,pub age:f32,pub lifetime:f32,pub size:f32,
 pub rotation:V4,pub location:V3,pub velocity:V3,pub angular_velocity:V3}
/// Clamp near-zero direction components so BVH slab tests stay finite.
pub fn bvh_clamp_direction(dir:V3)->V3{
  let mut r=dir;
  for i in 0..3{if r[i].abs()<1e-20{r[i]=if r[i]<0.0{-1e-20}else{1e-20};}}
  r}
pub fn bvh_inverse_direction(dir:V3)->V3{
  let d=bvh_clamp_direction(dir);[1.0/d[0],1.0/d[1],1.0/d[2]]}
#[derive(Clone,Debug,Default)]
pub struct InstanceStack{pub stack:Vec<(i32,Transform)>}
impl InstanceStack{
  pub fn push(&mut self,object:i32,t:Transform){self.stack.push((object,t));}
  pub fn pop(&mut self)->Option<(i32,Transform)>{self.stack.pop()}
  pub fn depth(&self)->usize{self.stack.len()}}
#[cfg(test)]mod tests{use super::*;
#[test]fn xform(){let t=[2.0,0.0,0.0,1.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0];
assert_eq!(transform_point(&t,[1.0,2.0,3.0]),[3.0,2.0,3.0]);
let inv=inverse(&t).unwrap();assert_eq!(transform_point(&inv,[3.0,2.0,3.0]),[1.0,2.0,3.0]);
assert_eq!(bvh_inverse_direction([2.0,0.0,-1.0])[0],0.5);
let mut s=InstanceStack::default();s.push(1,IDENTITY);assert_eq!(s.depth(),1);assert!(s.pop().is_some());}}
