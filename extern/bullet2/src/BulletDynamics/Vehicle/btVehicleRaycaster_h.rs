//! Rust port of `extern/bullet2/src/BulletDynamics/Vehicle/btVehicleRaycaster.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Vehicle/btVehicleRaycaster.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn axis(i:usize)->Self{match i%3{0=>Self::new(1.0,0.0,0.0),1=>Self::new(0.0,1.0,0.0),_=>Self::new(0.0,0.0,1.0)}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quat{
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::default()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn mul(self,o:Self)->Self{Self{
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(v)* (2.0*self.w)+q.cross(q.cross(v))*2.0}
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct VehicleRaycasterResult{
 pub hit_point_in_world:Vec3,pub hit_normal_in_world:Vec3,
 pub dist_fraction:Scalar,pub ground_object:Option<u64>}
/// btVehicleRaycaster interface.
pub trait VehicleRaycaster{
 fn cast_ray(&self,from:Vec3,to:Vec3)->Option<VehicleRaycasterResult>;
}
/// A ground plane segment set raycaster (default vehicle raycaster over
/// simple analytic shapes: planes and spheres).
#[derive(Clone,Debug,Default)]
pub struct DefaultVehicleRaycaster{
 pub planes:Vec<(Vec3,Scalar,u64)>, // (normal, d, object id): n.x = d
 pub spheres:Vec<(Vec3,Scalar,u64)>}
impl DefaultVehicleRaycaster{
 pub fn new()->Self{Self::default()}
 pub fn add_plane(&mut self,normal:Vec3,d:Scalar,id:u64){
  self.planes.push((normal.normalized(),d,id));}
 pub fn add_sphere(&mut self,center:Vec3,radius:Scalar,id:u64){
  self.spheres.push((center,radius,id));}
}
impl VehicleRaycaster for DefaultVehicleRaycaster{
 fn cast_ray(&self,from:Vec3,to:Vec3)->Option<VehicleRaycasterResult>{
  let dir=to-from;let len=dir.length();if len<1e-12{return None;}
  let d=dir*(1.0/len);let mut best:Option<VehicleRaycasterResult>=None;
  let mut consider=|t:Scalar,normal:Vec3,id:u64|{
   if t>=0.0&&t<=len&&(best.is_none()||t/len<best.unwrap().dist_fraction){
    best=Some(VehicleRaycasterResult{hit_point_in_world:from+d*t,
     hit_normal_in_world:normal,dist_fraction:t/len,ground_object:Some(id)});}};
  for &(n,dist,id) in &self.planes{
   let denom=n.dot(d);if denom.abs()<1e-12{continue;}
   let t=(dist-n.dot(from))/denom;consider(t,n,id);}
  for &(c,r,id) in &self.spheres{
   let oc=from-c;let b=oc.dot(d);let cc=oc.length2()-r*r;
   let disc=b*b-cc;if disc<0.0{continue;}
   let t=-b-disc.sqrt();if t>=0.0{
    consider(t,(from+d*t-c).normalized(),id);}}
  best}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn ray_hits_ground_plane(){let mut r=DefaultVehicleRaycaster::new();
  r.add_plane(Vec3::axis(1),0.0,7);
  let hit=r.cast_ray(Vec3::new(0.0,2.0,0.0),Vec3::new(0.0,-2.0,0.0)).unwrap();
  assert!((hit.dist_fraction-0.5).abs()<1e-9);
  assert_eq!(hit.ground_object,Some(7));}
 #[test]fn ray_misses(){let r=DefaultVehicleRaycaster::new();
  assert!(r.cast_ray(Vec3::ZERO,Vec3::axis(1)).is_none());}
}
