//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btContactConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btContactConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: btPersistentManifold iteration and rigid-body Jacobian assembly not ported; row setup/solve core ported";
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

/// A contact point as the constraint solver sees it (btManifoldPoint
/// subset): normal, penetration depth (negative = penetrating),
/// friction/restitution, accumulated impulses for warmstarting.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ManifoldPoint{pub point_a:Vec3,pub point_b:Vec3,pub normal:Vec3,
 pub distance:Scalar,pub combined_friction:Scalar,
 pub combined_restitution:Scalar,pub applied_impulse:Scalar,
 pub applied_impulse_lateral1:Scalar,pub applied_impulse_lateral2:Scalar,
 pub lateral_friction_dir1:Vec3,pub lateral_friction_dir2:Vec3,
 pub contact_motion1:Scalar,pub contact_motion2:Scalar,
 pub contact_cfm1:Scalar,pub contact_cfm2:Scalar,pub life_time:i32}
impl Default for ManifoldPoint{fn default()->Self{Self{
 point_a:Vec3::ZERO,point_b:Vec3::ZERO,normal:Vec3::new(0.0,1.0,0.0),
 distance:0.0,combined_friction:0.3,combined_restitution:0.0,
 applied_impulse:0.0,applied_impulse_lateral1:0.0,
 applied_impulse_lateral2:0.0,lateral_friction_dir1:Vec3::ZERO,
 lateral_friction_dir2:Vec3::ZERO,contact_motion1:0.0,contact_motion2:0.0,
 contact_cfm1:0.0,contact_cfm2:0.0,life_time:0}}}
impl ManifoldPoint{
 pub fn penetration(&self)->Scalar{(-self.distance).max(0.0)}
 /// Orthonormal friction basis tangent to the contact normal
 /// (btPlaneSpace1 equivalent).
 pub fn compute_friction_directions(&mut self){
  let n=self.normal.normalized();
  let helper=if n.y.abs()<0.9{Vec3::new(0.0,1.0,0.0)}
   else{Vec3::new(1.0,0.0,0.0)};
  self.lateral_friction_dir1=n.cross(helper).normalized();
  self.lateral_friction_dir2=n.cross(self.lateral_friction_dir1)
   .normalized();}}
/// btContactConstraint declaration: builds solver rows from a manifold.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactConstraint{pub body_a:u64,pub body_b:u64,
 pub erp:Scalar,pub cfm:Scalar}
impl ContactConstraint{
 pub fn new(body_a:u64,body_b:u64)->Self{Self{body_a,body_b,erp:0.2,cfm:0.0}}}

/// Solver parameters needed to build contact rows (btContactSolverInfo
/// subset).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverParams{pub erp:Scalar,pub erp2:Scalar,pub time_step:Scalar,
 pub split_impulse:bool,pub split_threshold:Scalar,
 pub max_error_reduction:Scalar,pub restitution_velocity_threshold:Scalar,
 pub global_cfm:Scalar,pub warmstarting_factor:Scalar}
impl Default for SolverParams{fn default()->Self{Self{erp:0.2,erp2:0.8,
 time_step:1.0/60.0,split_impulse:false,split_threshold:-0.04,
 max_error_reduction:20.0,restitution_velocity_threshold:0.2,
 global_cfm:0.0,warmstarting_factor:0.85}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RowKind{Normal,Friction1,Friction2}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactRow{pub direction:Vec3,pub rhs:Scalar,pub lower:Scalar,
 pub upper:Scalar,pub kind:RowKind,pub cfm:Scalar}
/// setupContactConstraint: normal row rhs combines restitution bounce
/// (only above the velocity threshold) and penetration correction;
/// friction rows are bounded by mu * normal impulse at solve time,
/// here emitted with unit bounds scaled by the caller.
pub fn setup_contact_rows(point:&ManifoldPoint,rel_vel_normal:Scalar,
 params:&SolverParams)->Vec<ContactRow>{
 let mut rows=Vec::new();
 let mut rhs=0.0;
 if rel_vel_normal< -params.restitution_velocity_threshold{
  rhs+=-point.combined_restitution*rel_vel_normal;}
 let depth=point.penetration();
 if depth>0.0{
  let erp=if params.split_impulse
    &&point.distance<params.split_threshold{params.erp2}else{params.erp};
  rhs+=clamp(erp*depth/params.time_step,0.0,params.max_error_reduction);}
 rows.push(ContactRow{direction:point.normal.normalized(),rhs,
  lower:0.0,upper:Scalar::INFINITY,kind:RowKind::Normal,
  cfm:params.global_cfm});
 for (dir,kind) in[(point.lateral_friction_dir1,RowKind::Friction1),
  (point.lateral_friction_dir2,RowKind::Friction2)]{
  if dir.length2()>0.5{
   rows.push(ContactRow{direction:dir,rhs:0.0,
    lower:-point.combined_friction,upper:point.combined_friction,
    kind,cfm:params.global_cfm});}}
 rows}
/// One sequential-impulse solve of a row: delta impulse clamped so the
/// accumulated impulse stays in [lower,upper] (friction bounds are
/// pre-scaled by normal impulse by the caller).
pub fn solve_row(row:&ContactRow,rel_vel:Vec3,inv_mass_sum:Scalar,
 accumulated:Scalar)->Scalar{
 if inv_mass_sum<1e-12{return 0.0;}
 let vel=row.direction.dot(rel_vel);
 let delta=(row.rhs-vel)/(inv_mass_sum+row.cfm);
 clamp(accumulated+delta,row.lower,row.upper)-accumulated}
/// Warm-start impulse from the previous frame's accumulated values.
pub fn warm_start_impulse(point:&ManifoldPoint,params:&SolverParams)->Vec3{
 let f=params.warmstarting_factor;
 point.normal.normalized()*(point.applied_impulse*f)
  +point.lateral_friction_dir1*(point.applied_impulse_lateral1*f)
  +point.lateral_friction_dir2*(point.applied_impulse_lateral2*f)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn penetration_rhs_positive(){let mut p=ManifoldPoint::default();
  p.distance=-0.05;p.compute_friction_directions();
  let rows=setup_contact_rows(&p,0.0,&SolverParams::default());
  assert_eq!(rows.len(),3);assert!(rows[0].rhs>0.0);
  assert_eq!(rows[0].lower,0.0);}
 #[test]fn restitution_only_when_fast(){let mut p=ManifoldPoint::default();
  p.combined_restitution=0.5;p.compute_friction_directions();
  let slow=setup_contact_rows(&p,-0.1,&SolverParams::default());
  let fast=setup_contact_rows(&p,-2.0,&SolverParams::default());
  assert_eq!(slow[0].rhs,0.0);assert!((fast[0].rhs-1.0).abs()<1e-9);}
 #[test]fn friction_clamped(){let row=ContactRow{direction:Vec3::new(1.0,0.0,0.0),
   rhs:0.0,lower:-0.3,upper:0.3,kind:RowKind::Friction1,cfm:0.0};
  let d=solve_row(&row,Vec3::new(10.0,0.0,0.0),1.0,0.0);
  assert_eq!(d,-0.3);}}
