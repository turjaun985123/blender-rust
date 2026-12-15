//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btFixedConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btFixedConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";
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

/// btFixedConstraint: welds two bodies at a fixed relative transform.
/// Implemented upstream as a 6-dof constraint with all limits locked;
/// here the locked relative transform and error measure are explicit.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FixedConstraint{pub body_a:u64,pub body_b:u64,
 pub frame_a:Transform,pub frame_b:Transform,pub use_frame_offset:bool}
impl FixedConstraint{
 pub fn new(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform)
  ->Self{Self{body_a,body_b,frame_a,frame_b,use_frame_offset:false}}
 /// All six axes locked: linear and angular limits are zero-width.
 pub fn linear_limits(&self)->(Vec3,Vec3){(Vec3::ZERO,Vec3::ZERO)}
 pub fn angular_limits(&self)->(Vec3,Vec3){(Vec3::ZERO,Vec3::ZERO)}
 pub fn num_rows(&self)->usize{6}
 /// Positional error between the two anchor frames in world space.
 pub fn anchor_error(&self,ta:&Transform,tb:&Transform)->Vec3{
  tb.apply(self.frame_b.origin)-ta.apply(self.frame_a.origin)}
 /// Angular error angle between anchor orientations.
 pub fn angular_error(&self,ta:&Transform,tb:&Transform)->Scalar{
  let qa=ta.rotation*self.frame_a.rotation;
  let qb=tb.rotation*self.frame_b.rotation;
  (qa.conjugate()*qb).angle()}
 pub fn serialize_size(&self)->usize{192}}

/// Constructor behaviour: frames are stored as given; with
/// use_frame_offset the relative transform is folded into frame_b so
/// the constraint space coincides with body A's frame.
pub fn make_fixed(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform,
 use_frame_offset:bool)->FixedConstraint{
 let mut c=FixedConstraint::new(body_a,body_b,frame_a,frame_b);
 c.use_frame_offset=use_frame_offset;
 if use_frame_offset{
  // frame_b := frame_a^-1 * frame_b (rotation and origin)
  let inv=frame_a.inverse();
  c.frame_b=Transform::new(inv.apply(frame_b.origin),
   inv.rotation*frame_b.rotation);}
 c}
/// Correction velocities (linear, angular) driving anchor error to
/// zero over one step with the given ERP — the 6 locked rows' rhs.
pub fn correction_rhs(c:&FixedConstraint,ta:&Transform,tb:&Transform,
 erp:Scalar,dt:Scalar)->(Vec3,Vec3){
 if dt<=0.0{return (Vec3::ZERO,Vec3::ZERO);}
 let lin=-c.anchor_error(ta,tb)*(erp/dt);
 let qa=ta.rotation*c.frame_a.rotation;
 let qb=tb.rotation*c.frame_b.rotation;
 let err=(qa.conjugate()*qb).normalized();
 let ang=err.axis()*(-err.angle()*erp/dt);
 (lin,ang)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn offset_folding(){let fa=Transform::new(Vec3::new(1.0,0.0,0.0),
   Quat::IDENTITY);
  let fb=Transform::new(Vec3::new(3.0,0.0,0.0),Quat::IDENTITY);
  let c=make_fixed(1,2,fa,fb,true);
  assert_eq!(c.frame_b.origin.x,2.0);}
 #[test]fn rhs_drives_to_zero(){let c=FixedConstraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY);
  let tb=Transform::new(Vec3::new(0.1,0.0,0.0),Quat::IDENTITY);
  let (lin,_)=correction_rhs(&c,&Transform::IDENTITY,&tb,0.2,1.0/60.0);
  assert!(lin.x<0.0);}}
