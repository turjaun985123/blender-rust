//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGearConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGearConstraint.h";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: btTypedConstraint base members and exact serialization byte layout not ported";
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

/// btGearConstraint: couples rotation of two bodies about given axes
/// with a gear ratio (angle_a + ratio * angle_b = constant), plus an
/// optional linear coupling along the axes.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GearConstraint{pub body_a:u64,pub body_b:u64,
 pub axis_a:Vec3,pub axis_b:Vec3,pub ratio:Scalar,
 pub accumulated_impulse:Scalar,pub cfm:Scalar,pub erp:Scalar,
 pub linear_coupling:bool}
impl GearConstraint{
 pub fn new(body_a:u64,body_b:u64,axis_a:Vec3,axis_b:Vec3,ratio:Scalar)
  ->Self{Self{body_a,body_b,axis_a:axis_a.normalized(),
   axis_b:axis_b.normalized(),ratio,accumulated_impulse:0.0,
   cfm:0.0,erp:0.0,linear_coupling:false}}
 pub fn set_axis_a(&mut self,axis:Vec3){self.axis_a=axis.normalized();}
 pub fn set_axis_b(&mut self,axis:Vec3){self.axis_b=axis.normalized();}
 pub fn set_ratio(&mut self,ratio:Scalar){self.ratio=ratio;}
 pub fn ratio(&self)->Scalar{self.ratio}
 pub fn set_cfm(&mut self,cfm:Scalar){self.cfm=cfm;}
 pub fn set_erp(&mut self,erp:Scalar){self.erp=erp;}
 /// Constraint-space velocity: omega_a.axis_a + ratio * omega_b.axis_b.
 pub fn constraint_velocity(&self,ang_a:Vec3,ang_b:Vec3)->Scalar{
  ang_a.dot(self.axis_a)+self.ratio*ang_b.dot(self.axis_b)}
 pub fn num_rows(&self)->usize{if self.linear_coupling{2}else{1}}
 pub fn serialize_size(&self)->usize{160}}

#[cfg(test)]mod tests{use super::*;
 #[test]fn velocity_coupling(){let g=GearConstraint::new(1,2,
   Vec3::new(0.0,0.0,1.0),Vec3::new(0.0,0.0,1.0),-2.0);
  // counter-rotating gears: omega_b = -omega_a/ratio... check sum zero
  let v=g.constraint_velocity(Vec3::new(0.0,0.0,2.0),Vec3::new(0.0,0.0,1.0));
  assert_eq!(v,0.0);}}
