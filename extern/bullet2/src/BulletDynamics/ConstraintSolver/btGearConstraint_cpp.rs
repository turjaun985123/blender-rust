//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGearConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGearConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 52;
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

/// getInfo2 core: one angular row (Jacobian axis_a on A,
/// ratio*axis_b on B) with rhs from ERP positional error, plus the
/// optional linear row along the axes.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GearRow{pub jac_ang_a:Vec3,pub jac_ang_b:Vec3,
 pub jac_lin_a:Vec3,pub jac_lin_b:Vec3,pub rhs:Scalar,pub cfm:Scalar}
impl GearConstraint{
 pub fn build_rows(&self,angle_error:Scalar,dt:Scalar)->Vec<GearRow>{
  let rhs=if dt>0.0{-self.erp*angle_error/dt}else{0.0};
  let mut rows=vec![GearRow{jac_ang_a:self.axis_a,
   jac_ang_b:self.axis_b*self.ratio,jac_lin_a:Vec3::ZERO,
   jac_lin_b:Vec3::ZERO,rhs,cfm:self.cfm}];
  if self.linear_coupling{
   rows.push(GearRow{jac_ang_a:Vec3::ZERO,jac_ang_b:Vec3::ZERO,
    jac_lin_a:self.axis_a,jac_lin_b:self.axis_b*self.ratio,
    rhs:0.0,cfm:self.cfm});}
  rows}
 /// Solve the angular row: impulse delta driving constraint velocity
 /// to rhs, given summed inverse inertia along the axes.
 pub fn solve(&mut self,ang_a:Vec3,ang_b:Vec3,inv_inertia_a:Scalar,
  inv_inertia_b:Scalar,rhs:Scalar)->Scalar{
  let denom=inv_inertia_a+self.ratio*self.ratio*inv_inertia_b+self.cfm;
  if denom<1e-12{return 0.0;}
  let delta=(rhs-self.constraint_velocity(ang_a,ang_b))/denom;
  self.accumulated_impulse+=delta;delta}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn solve_zeroes_velocity(){let mut g=GearConstraint::new(1,2,
   Vec3::new(0.0,0.0,1.0),Vec3::new(0.0,0.0,1.0),1.0);
  let d=g.solve(Vec3::new(0.0,0.0,3.0),Vec3::ZERO,1.0,1.0,0.0);
  assert!((d+1.5).abs()<1e-9);}
 #[test]fn rows(){let mut g=GearConstraint::new(1,2,Vec3::new(1.0,0.0,0.0),
   Vec3::new(1.0,0.0,0.0),2.0);
  assert_eq!(g.build_rows(0.0,1.0/60.0).len(),1);
  g.linear_coupling=true;
  assert_eq!(g.build_rows(0.0,1.0/60.0).len(),2);}}
