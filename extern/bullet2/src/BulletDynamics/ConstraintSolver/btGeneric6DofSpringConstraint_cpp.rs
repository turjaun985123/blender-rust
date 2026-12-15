//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpringConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpringConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: btGeneric6DofConstraint base getInfo Jacobian assembly not ported; spring update logic ported";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self::new(a.x*s,a.y*s,a.z*s,(angle*0.5).cos())}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn angle(self)->Scalar{2.0*clamp(self.normalized().w.abs(),-1.0,1.0).acos()}
 pub fn axis(self)->Vec3{let q=self.normalized();let s=(1.0-q.w*q.w).max(0.0).sqrt();
  if s<1e-9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(q.x/s,q.y/s,q.z/s)}}}
impl std::ops::Mul for Quat{type Output=Self;fn mul(self,o:Self)->Self{Self::new(
 self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
 self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
 self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
 self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z).normalized()}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();
  Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn inverse_apply(self,p:Vec3)->Vec3{self.rotation.conjugate().rotate(p-self.origin)}}

/// btGeneric6DofSpringConstraint: 6-dof constraint with per-axis
/// springs (the predecessor of Spring2, without servo motors).
#[derive(Clone,Debug,PartialEq)]
pub struct Generic6DofSpringConstraint{pub body_a:u64,pub body_b:u64,
 pub frame_a:Transform,pub frame_b:Transform,
 pub lower_limit:[Scalar;6],pub upper_limit:[Scalar;6],
 pub spring_enabled:[bool;6],pub equilibrium_point:[Scalar;6],
 pub stiffness:[Scalar;6],pub damping:[Scalar;6],
 pub current_position:[Scalar;6],pub use_frame_offset:bool}
impl Generic6DofSpringConstraint{
 pub fn new(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform)
  ->Self{Self{body_a,body_b,frame_a,frame_b,lower_limit:[0.0;6],
   upper_limit:[-1.0;6],spring_enabled:[false;6],
   equilibrium_point:[0.0;6],stiffness:[0.0;6],damping:[1.0;6],
   current_position:[0.0;6],use_frame_offset:false}}
 pub fn enable_spring(&mut self,axis:usize,on:bool){
  if axis<6{self.spring_enabled[axis]=on;}}
 pub fn set_stiffness(&mut self,axis:usize,k:Scalar){
  if axis<6{self.stiffness[axis]=k;}}
 pub fn set_damping(&mut self,axis:usize,d:Scalar){
  if axis<6{self.damping[axis]=d;}}
 pub fn set_equilibrium_point(&mut self,axis:usize,v:Scalar){
  if axis<6{self.equilibrium_point[axis]=v;}}
 pub fn set_equilibrium_point_all(&mut self){
  self.equilibrium_point=self.current_position;}
 pub fn is_spring_enabled(&self,axis:usize)->bool{
  axis<6&&self.spring_enabled[axis]}
 pub fn serialize_size(&self)->usize{576}}

impl Generic6DofSpringConstraint{
 /// Refresh current positions from world transforms (linear diff in
 /// A frame, angular diff as XYZ Euler angles).
 pub fn calculate_transforms(&mut self,ta:&Transform,tb:&Transform){
  let ca=Transform::new(ta.apply(self.frame_a.origin),
   ta.rotation*self.frame_a.rotation);
  let cb=Transform::new(tb.apply(self.frame_b.origin),
   tb.rotation*self.frame_b.rotation);
  let lin=ca.rotation.conjugate().rotate(cb.origin-ca.origin);
  let q=(ca.rotation.conjugate()*cb.rotation).normalized();
  let (x,y,z,w)=(q.x,q.y,q.z,q.w);
  let m00=1.0-2.0*(y*y+z*z);let m10=2.0*(x*y+z*w);
  let m20=2.0*(x*z-y*w);let m21=2.0*(y*z+x*w);let m22=1.0-2.0*(x*x+y*y);
  let ang=Vec3::new(m21.atan2(m22),(-m20).clamp(-1.0,1.0).asin(),
   m10.atan2(m00));
  for i in 0..3{self.current_position[i]=lin.axis(i);
   self.current_position[i+3]=ang.axis(i);}}
 /// internalUpdateSprings: spring force per axis,
 /// F = -k*(x-eq) - c*v, zero where disabled.
 pub fn spring_forces(&self,axis_velocities:[Scalar;6])->[Scalar;6]{
  let mut f=[0.0;6];
  for i in 0..6{if self.spring_enabled[i]{
   f[i]=-self.stiffness[i]
     *(self.current_position[i]-self.equilibrium_point[i])
    -self.damping[i]*axis_velocities[i];}}
  f}
 /// getInfo2 spring rows: (axis, target velocity) for enabled axes;
 /// limit rows for limited axes outside their range.
 pub fn build_rows(&self,axis_velocities:[Scalar;6],dt:Scalar)
  ->Vec<(usize,Scalar,Scalar,Scalar)>{
  let mut rows=Vec::new();if dt<=0.0{return rows;}
  let forces=self.spring_forces(axis_velocities);
  for i in 0..6{
   if self.spring_enabled[i]{
    rows.push((i,axis_velocities[i]+forces[i]*dt,
     Scalar::NEG_INFINITY,Scalar::INFINITY));}
   else if self.lower_limit[i]<=self.upper_limit[i]{
    let pos=self.current_position[i];
    if pos<self.lower_limit[i]{
     rows.push((i,(self.lower_limit[i]-pos)*0.2/dt,0.0,
      Scalar::INFINITY));}
    else if pos>self.upper_limit[i]{
     rows.push((i,(self.upper_limit[i]-pos)*0.2/dt,
      Scalar::NEG_INFINITY,0.0));}}}}
  rows}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn spring_pulls_to_equilibrium(){
  let mut c=Generic6DofSpringConstraint::new(1,2,Transform::IDENTITY,
   Transform::IDENTITY);
  c.enable_spring(0,true);c.set_stiffness(0,50.0);c.set_damping(0,0.0);
  let tb=Transform::new(Vec3::new(0.2,0.0,0.0),Quat::IDENTITY);
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  let f=c.spring_forces([0.0;6]);assert!((f[0]+10.0).abs()<1e-9);}
 #[test]fn equilibrium_capture(){
  let mut c=Generic6DofSpringConstraint::new(1,2,Transform::IDENTITY,
   Transform::IDENTITY);
  let tb=Transform::new(Vec3::new(0.2,0.0,0.0),Quat::IDENTITY);
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  c.set_equilibrium_point_all();
  c.enable_spring(0,true);c.set_stiffness(0,50.0);
  assert_eq!(c.spring_forces([0.0;6])[0],0.0);}}
