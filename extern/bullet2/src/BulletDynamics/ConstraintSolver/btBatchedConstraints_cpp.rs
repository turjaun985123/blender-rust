//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btBatchedConstraints.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btBatchedConstraints.cpp";
pub const ORIGINAL_LINES: u32 = 1084;
pub const STATUS: &str = "written-partial: SIMD row layout, thread-pool dispatch and Jacobian assembly from btRigidBody/btTypedConstraint not ported; batching + PGS core ported";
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
pub struct SolverRow{pub body_a:usize,pub body_b:usize,
 pub jac_lin_a:Vec3,pub jac_ang_a:Vec3,pub jac_lin_b:Vec3,pub jac_ang_b:Vec3,
 pub rhs:Scalar,pub lower_limit:Scalar,pub upper_limit:Scalar,
 pub applied_impulse:Scalar,pub friction:Scalar,pub cfm:Scalar}
impl SolverRow{pub fn new(body_a:usize,body_b:usize)->Self{Self{body_a,body_b,
 jac_lin_a:Vec3::ZERO,jac_ang_a:Vec3::ZERO,jac_lin_b:Vec3::ZERO,
 jac_ang_b:Vec3::ZERO,rhs:0.0,lower_limit:Scalar::NEG_INFINITY,
 upper_limit:Scalar::INFINITY,applied_impulse:0.0,friction:0.0,cfm:0.0}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BodyVelocity{pub linear:Vec3,pub angular:Vec3,
 pub inv_mass:Scalar,pub inv_inertia:Vec3}
impl BodyVelocity{
 fn apply_impulse(&mut self,lin:Vec3,ang:Vec3,lambda:Scalar){
  self.linear+=lin*(lambda*self.inv_mass);
  self.angular+=Vec3::new(ang.x*self.inv_inertia.x,
   ang.y*self.inv_inertia.y,ang.z*self.inv_inertia.z)*lambda;}}
/// Effective mass denominator J M^-1 J^T + cfm for a row.
pub fn row_denominator(row:&SolverRow,a:&BodyVelocity,b:&BodyVelocity)->Scalar{
 let term=|jac_lin:Vec3,jac_ang:Vec3,body:&BodyVelocity|{
  jac_lin.length2()*body.inv_mass
  +jac_ang.x*jac_ang.x*body.inv_inertia.x
  +jac_ang.y*jac_ang.y*body.inv_inertia.y
  +jac_ang.z*jac_ang.z*body.inv_inertia.z};
 term(row.jac_lin_a,row.jac_ang_a,a)+term(row.jac_lin_b,row.jac_ang_b,b)
  +row.cfm}
/// Current constraint-space velocity J.v for a row.
pub fn row_velocity(row:&SolverRow,a:&BodyVelocity,b:&BodyVelocity)->Scalar{
 row.jac_lin_a.dot(a.linear)+row.jac_ang_a.dot(a.angular)
 +row.jac_lin_b.dot(b.linear)+row.jac_ang_b.dot(b.angular)}
/// Greedy graph colouring of rows into batches whose bodies are
/// disjoint (the batching btBatchedConstraints performs so batches can
/// run on worker threads without write conflicts).
pub fn build_batches(rows:&[SolverRow])->Vec<Vec<usize>>{
 let mut batches:Vec<Vec<usize>>=Vec::new();
 let mut batch_bodies:Vec<Vec<usize>>=Vec::new();
 for (i,row) in rows.iter().enumerate(){
  let mut placed=false;
  for (bi,bodies) in batch_bodies.iter_mut().enumerate(){
   if !bodies.contains(&row.body_a)&&!bodies.contains(&row.body_b){
    bodies.push(row.body_a);bodies.push(row.body_b);
    batches[bi].push(i);placed=true;break;}}
  if !placed{batches.push(vec![i]);
   batch_bodies.push(vec![row.body_a,row.body_b]);}}
 batches}
/// One projected Gauss-Seidel sweep over all rows, batch by batch.
/// Rows inside a batch are independent, so order within a batch does
/// not affect the result (the property upstream parallelises on).
pub fn solve_iteration(rows:&mut [SolverRow],bodies:&mut [BodyVelocity],
 batches:&[Vec<usize>],sor:Scalar){
 for batch in batches{for &ri in batch{
  let row=rows[ri];
  let (a,b)=(bodies[row.body_a],bodies[row.body_b]);
  let denom=row_denominator(&row,&a,&b);
  if denom<1e-12{continue;}
  let delta=(row.rhs-row_velocity(&row,&a,&b))/denom*sor;
  let old=row.applied_impulse;
  let new=clamp(old+delta,row.lower_limit,row.upper_limit);
  let applied=new-old;
  rows[ri].applied_impulse=new;
  if applied!=0.0{
   // split borrow: apply to each body in turn
   let (ja_l,ja_a,jb_l,jb_a)=(row.jac_lin_a,row.jac_ang_a,
    row.jac_lin_b,row.jac_ang_b);
   bodies[row.body_a].apply_impulse(ja_l,ja_a,applied);
   bodies[row.body_b].apply_impulse(jb_l,jb_a,applied);}}}}
/// Warm-start: re-apply accumulated impulses before iterating.
pub fn warm_start(rows:&[SolverRow],bodies:&mut [BodyVelocity],factor:Scalar){
 for row in rows{if row.applied_impulse!=0.0{
  let lambda=row.applied_impulse*factor;
  bodies[row.body_a].apply_impulse(row.jac_lin_a,row.jac_ang_a,lambda);
  bodies[row.body_b].apply_impulse(row.jac_lin_b,row.jac_ang_b,lambda);}}}
/// Full batched solve: batch, warm-start, iterate.
pub fn solve_batched(rows:&mut [SolverRow],bodies:&mut [BodyVelocity],
 iterations:u32,sor:Scalar,warmstarting_factor:Scalar)->usize{
 let batches=build_batches(rows);
 if warmstarting_factor>0.0{warm_start(rows,bodies,warmstarting_factor);}
 for _ in 0..iterations{solve_iteration(rows,bodies,&batches,sor);}
 batches.len()}
/// Largest absolute row-velocity residual (convergence measure).
pub fn max_residual(rows:&[SolverRow],bodies:&[BodyVelocity])->Scalar{
 rows.iter().map(|r|(row_velocity(r,&bodies[r.body_a],&bodies[r.body_b])
  -r.rhs).abs()).fold(0.0,Scalar::max)}
#[cfg(test)]mod tests{use super::*;
 fn body()->BodyVelocity{BodyVelocity{linear:Vec3::ZERO,angular:Vec3::ZERO,
  inv_mass:1.0,inv_inertia:Vec3::new(1.0,1.0,1.0)}}
 #[test]fn disjoint_rows_share_batch(){let rows=vec![SolverRow::new(0,1),
   SolverRow::new(2,3),SolverRow::new(0,2)];
  let batches=build_batches(&rows);
  assert_eq!(batches.len(),2);assert_eq!(batches[0].len(),2);}
 #[test]fn solves_to_rhs(){let mut rows=vec![SolverRow::new(0,1)];
  rows[0].jac_lin_a=Vec3::new(1.0,0.0,0.0);
  rows[0].jac_lin_b=Vec3::new(-1.0,0.0,0.0);rows[0].rhs=2.0;
  let mut bodies=vec![body(),body()];
  solve_batched(&mut rows,&mut bodies,10,1.0,0.0);
  assert!(max_residual(&rows,&bodies)<1e-9);}
 #[test]fn limits_clamp_impulse(){let mut rows=vec![SolverRow::new(0,1)];
  rows[0].jac_lin_a=Vec3::new(1.0,0.0,0.0);rows[0].rhs=100.0;
  rows[0].upper_limit=1.0;
  let mut bodies=vec![body(),body()];
  solve_batched(&mut rows,&mut bodies,5,1.0,0.0);
  assert_eq!(rows[0].applied_impulse,1.0);}}
