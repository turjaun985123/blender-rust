//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btBatchedConstraints.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btBatchedConstraints.h";
pub const ORIGINAL_LINES: u32 = 62;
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

/// One scalar constraint row (btSolverConstraint subset): Jacobian over
/// two bodies' linear/angular velocity, rhs, limits, accumulated impulse.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverRow{pub body_a:usize,pub body_b:usize,
 pub jac_lin_a:Vec3,pub jac_ang_a:Vec3,pub jac_lin_b:Vec3,pub jac_ang_b:Vec3,
 pub rhs:Scalar,pub lower_limit:Scalar,pub upper_limit:Scalar,
 pub applied_impulse:Scalar,pub friction:Scalar,pub cfm:Scalar}
impl SolverRow{
 pub fn new(body_a:usize,body_b:usize)->Self{Self{body_a,body_b,
  jac_lin_a:Vec3::ZERO,jac_ang_a:Vec3::ZERO,jac_lin_b:Vec3::ZERO,
  jac_ang_b:Vec3::ZERO,rhs:0.0,lower_limit:Scalar::NEG_INFINITY,
  upper_limit:Scalar::INFINITY,applied_impulse:0.0,friction:0.0,cfm:0.0}}}
/// Body velocity state the batched solver integrates impulses into.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BodyVelocity{pub linear:Vec3,pub angular:Vec3,
 pub inv_mass:Scalar,pub inv_inertia:Vec3}
/// btBatchedConstraints header surface: constraint batches are groups of
/// rows touching disjoint bodies, solvable in parallel.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BatchedConstraints{pub batches:Vec<Vec<usize>>,pub num_rows:usize}
impl BatchedConstraints{
 pub fn num_batches(&self)->usize{self.batches.len()}
 pub fn batch_size(&self,i:usize)->usize{self.batches.get(i).map_or(0,|b|b.len())}
 /// Verify the disjoint-body invariant of every batch.
 pub fn is_valid(&self,rows:&[SolverRow])->bool{
  self.batches.iter().all(|batch|{
   let mut seen=Vec::new();
   batch.iter().all(|&ri|{let r=&rows[ri];
    let ok=!seen.contains(&r.body_a)&&!seen.contains(&r.body_b);
    seen.push(r.body_a);seen.push(r.body_b);ok})})}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn validity(){let rows=vec![SolverRow::new(0,1),SolverRow::new(2,3)];
  let b=BatchedConstraints{batches:vec![vec![0,1]],num_rows:2};
  assert!(b.is_valid(&rows));}}
