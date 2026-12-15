//! Rust port of Bullet LinearMath `btQuaternion.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btQuaternion.h";
pub const ORIGINAL_LINES: u32 = 1021;
pub const STATUS: &str = "written-partial: SIMD serialize/double data structs and btQuaternionFloatData layout unported; quaternion algebra implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}
/// btQuaternion (x,y,z,w), unit quaternions for rotation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtQuaternion{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Default for BtQuaternion{fn default()->Self{Self::identity()}}
impl BtQuaternion{
 pub fn new(x:f32,y:f32,z:f32,w:f32)->Self{Self{x,y,z,w}}
 pub fn identity()->Self{Self::new(0.0,0.0,0.0,1.0)}
 pub fn from_axis_angle(axis:Vec3,angle:f32)->Self{
  let a=axis.normalized();let s=(angle*0.5).sin();
  Self::new(a.x*s,a.y*s,a.z*s,(angle*0.5).cos())}
 pub fn from_euler(yaw:f32,pitch:f32,roll:f32)->Self{
  // YPR order matching btMatrix3x3::setEulerYPR convention
  let qy=Self::from_axis_angle(Vec3::new(0.0,1.0,0.0),yaw);
  let qp=Self::from_axis_angle(Vec3::new(0.0,0.0,1.0),pitch);
  let qr=Self::from_axis_angle(Vec3::new(1.0,0.0,0.0),roll);
  qy.mul(qp).mul(qr)}
 pub fn axis(&self)->Vec3{
  let s=(1.0-self.w*self.w).max(0.0).sqrt();
  if s<1e-6{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(self.x/s,self.y/s,self.z/s)}}
 pub fn angle(&self)->f32{2.0*self.w.clamp(-1.0,1.0).acos()}
 pub fn length2(&self)->f32{self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w}
 pub fn length(&self)->f32{self.length2().sqrt()}
 pub fn normalized(&self)->Self{let l=self.length();
  if l>0.0{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::identity()}}
 pub fn conjugate(&self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn inverse(&self)->Self{let l2=self.length2();
  if l2>0.0{let c=self.conjugate();Self::new(c.x/l2,c.y/l2,c.z/l2,c.w/l2)}
  else{Self::identity()}}
 pub fn dot(&self,o:&Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 pub fn mul(&self,o:Self)->Self{Self::new(
  self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z)}
 pub fn scale(&self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s,self.w*s)}
 pub fn add(&self,o:&Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w)}
 pub fn neg(&self)->Self{self.scale(-1.0)}
 pub fn rotate(&self,v:Vec3)->Vec3{
  let q=Vec3::new(self.x,self.y,self.z);
  v.add(q.cross(v).scale(2.0*self.w)).add(q.cross(q.cross(v)).scale(2.0))}
 /// Angle between rotations, in [0, pi].
 pub fn angle_between(&self,o:&Self)->f32{
  let d=self.dot(o).abs().clamp(0.0,1.0);2.0*d.acos()}
 pub fn slerp(&self,o:&Self,t:f32)->Self{
  let mut dot=self.dot(o);
  let mut end=*o;
  if dot<0.0{dot=-dot;end=end.neg();}
  if dot>0.9995{ // nlerp fallback for tiny angles
   return self.add(&end.add(&self.neg()).scale(t)).normalized();}
  let theta=dot.clamp(-1.0,1.0).acos();
  let sin_theta=theta.sin();
  let a=((1.0-t)*theta).sin()/sin_theta;
  let b=(t*theta).sin()/sin_theta;
  self.scale(a).add(&end.scale(b))}
 /// Shortest-arc rotation taking unit `from` to unit `to`.
 pub fn shortest_arc(from:Vec3,to:Vec3)->Self{
  let f=from.normalized();let t=to.normalized();
  let d=f.dot(t);
  if d<-0.999999{ // opposite: any orthogonal axis
   let helper=if f.x.abs()<0.9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(0.0,1.0,0.0)};
   return Self::from_axis_angle(f.cross(helper),std::f32::consts::PI);}
  let c=f.cross(t);
  Self::new(c.x,c.y,c.z,1.0+d).normalized()}
 pub fn farthest(&self,candidates:&[Self])->Option<usize>{
  candidates.iter().enumerate()
   .min_by(|a,b|self.dot(a.1).abs().partial_cmp(&self.dot(b.1).abs()).unwrap())
   .map(|(i,_)|i)}
 pub fn nearest(&self,candidates:&[Self])->Option<usize>{
  candidates.iter().enumerate()
   .max_by(|a,b|self.dot(a.1).abs().partial_cmp(&self.dot(b.1).abs()).unwrap())
   .map(|(i,_)|i)}
 pub fn serialize_f32(&self)->[f32;4]{[self.x,self.y,self.z,self.w]}
 pub fn deserialize_f32(d:[f32;4])->Self{Self::new(d[0],d[1],d[2],d[3])}
 pub fn serialize_f64(&self)->[f64;4]{
  [self.x as f64,self.y as f64,self.z as f64,self.w as f64]}
}
impl std::ops::Mul for BtQuaternion{type Output=Self;
 fn mul(self,o:Self)->Self{BtQuaternion::mul(&self,o)}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn rotate_and_slerp(){
  let q=BtQuaternion::from_axis_angle(Vec3::new(0.0,0.0,1.0),std::f32::consts::FRAC_PI_2);
  let v=q.rotate(Vec3::new(1.0,0.0,0.0));
  assert!(v.x.abs()<1e-6&&(v.y-1.0).abs()<1e-6);
  let half=BtQuaternion::identity().slerp(&q,0.5);
  assert!((half.angle()-std::f32::consts::FRAC_PI_4).abs()<1e-5);
  let arc=BtQuaternion::shortest_arc(Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0));
  let r=arc.rotate(Vec3::new(1.0,0.0,0.0));
  assert!(r.x.abs()<1e-6&&(r.y-1.0).abs()<1e-6);
  assert!((q.mul(q.inverse()).w-1.0).abs()<1e-6);}}
