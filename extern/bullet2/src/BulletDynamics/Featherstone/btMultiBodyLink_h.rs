//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyLink.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyLink.h";
pub const ORIGINAL_LINES: u32 = 300;
pub const STATUS: &str = "written-partial: spatial-algebra cache update (updateCacheMultiDof) reduced to r-vector/axis computation; collider pointer is an id";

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
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn from_axis_angle(axis:Vec3,angle:Scalar)->Self{let h=angle*0.5;let a=axis.normalized();
  Self::new(a.x*h.sin(),a.y*h.sin(),a.z*h.sin(),h.cos())}
 pub fn length2(self)->Scalar{self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w}
 pub fn normalized(self)->Self{let l=self.length2().sqrt();if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn mul(self,o:Self)->Self{Self::new(
  self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z)}
 pub fn rotate(self,v:Vec3)->Vec3{let qv=Vec3::new(self.x,self.y,self.z);
  v+qv.cross(qv.cross(v)+v*self.w)*2.0}
 /// Integrate angular velocity (world frame) over dt, as btTransformUtil does.
 pub fn integrate(self,ang_vel:Vec3,dt:Scalar)->Self{
  let dq=Self::new(ang_vel.x,ang_vel.y,ang_vel.z,0.0).mul(self);
  Self::new(self.x+dq.x*0.5*dt,self.y+dq.y*0.5*dt,self.z+dq.z*0.5*dt,self.w+dq.w*0.5*dt).normalized()}
 pub fn angle_to(self,o:Self)->Scalar{let d=(self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w).abs().min(1.0);2.0*d.acos()}
}

/// eFeatherstoneJointType.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FeatherstoneJointType{Revolute=0,Prismatic=1,Spherical=2,Planar=3,Fixed=4,Invalid=5}
impl FeatherstoneJointType{
 pub fn dof_count(&self)->usize{match self{Self::Revolute|Self::Prismatic=>1,
  Self::Spherical=>3,Self::Planar=>3,Self::Fixed|Self::Invalid=>0}}
 pub fn pos_var_count(&self)->usize{match self{Self::Revolute|Self::Prismatic=>1,
  Self::Spherical=>4,Self::Planar=>3,Self::Fixed|Self::Invalid=>0}}
}
pub const BT_MULTIBODYLINKFLAGS_DISABLE_PARENT_COLLISION:i32=1;
pub const BT_MULTIBODYLINKFLAGS_DISABLE_ALL_PARENT_COLLISION:i32=2;
/// Spatial joint axis (top = angular part, bottom = linear part).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SpatialAxis{pub top:Vec3,pub bottom:Vec3}
/// btMultibodyLink: one link of a Featherstone multi-body.
#[derive(Clone,Debug)]
pub struct MultiBodyLink{
 pub mass:Scalar,pub inertia_local:Vec3,pub parent:i32,
 pub d_vector:Vec3,pub e_vector:Vec3,
 pub joint_type:FeatherstoneJointType,pub axes:[SpatialAxis;6],
 pub dof_offset:i32,pub cfg_offset:i32,
 pub cached_r_vector:Vec3,pub cached_r_vector_interpolate:Vec3,
 pub applied_force:Vec3,pub applied_torque:Vec3,
 pub applied_constraint_force:Vec3,pub applied_constraint_torque:Vec3,
 pub joint_pos:[Scalar;7],pub joint_pos_interpolate:[Scalar;7],
 pub joint_torque:[Scalar;6],pub flags:i32,
 pub dof_count:i32,pub pos_var_count:i32,
 pub joint_damping:Scalar,pub joint_friction:Scalar,
 pub joint_lower_limit:Scalar,pub joint_upper_limit:Scalar,
 pub joint_max_force:Scalar,pub joint_max_velocity:Scalar,
 pub collider_id:Option<u64>,pub has_joint_feedback:bool,
 pub abs_frame_pos:Vec3,pub abs_frame_quat:Quat}
impl MultiBodyLink{
 pub fn new(mass:Scalar,inertia:Vec3,parent:i32,joint_type:FeatherstoneJointType,
   d_vector:Vec3,e_vector:Vec3)->Self{
  let mut link=Self{mass,inertia_local:inertia,parent,d_vector,e_vector,joint_type,
   axes:[SpatialAxis::default();6],dof_offset:0,cfg_offset:0,
   cached_r_vector:Vec3::ZERO,cached_r_vector_interpolate:Vec3::ZERO,
   applied_force:Vec3::ZERO,applied_torque:Vec3::ZERO,
   applied_constraint_force:Vec3::ZERO,applied_constraint_torque:Vec3::ZERO,
   joint_pos:[0.0;7],joint_pos_interpolate:[0.0;7],joint_torque:[0.0;6],flags:0,
   dof_count:joint_type.dof_count() as i32,pos_var_count:joint_type.pos_var_count() as i32,
   joint_damping:0.0,joint_friction:0.0,joint_lower_limit:0.0,joint_upper_limit:0.0,
   joint_max_force:0.0,joint_max_velocity:0.0,collider_id:None,
   has_joint_feedback:false,abs_frame_pos:Vec3::ZERO,abs_frame_quat:Quat::IDENTITY};
  link.update_cache();link}
 /// Set up the spatial axis for a 1-DOF joint (revolute: top=axis,
 /// bottom=axis x d; prismatic: top=0, bottom=axis), as setupAxes does.
 pub fn setup_axis(&mut self,axis:Vec3){
  let a=axis.normalized();
  self.axes[0]=match self.joint_type{
   FeatherstoneJointType::Revolute=>SpatialAxis{top:a,bottom:a.cross(self.d_vector)},
   FeatherstoneJointType::Prismatic=>SpatialAxis{top:Vec3::ZERO,bottom:a},
   _=>SpatialAxis{top:a,bottom:Vec3::ZERO}};}
 pub fn set_axis_top(&mut self,dof:usize,axis:Vec3){self.axes[dof].top=axis;}
 pub fn set_axis_bottom(&mut self,dof:usize,axis:Vec3){self.axes[dof].bottom=axis;}
 /// updateCacheMultiDof (1-DOF and fixed cases): cached r-vector from parent
 /// COM to this COM in local frame.
 pub fn update_cache(&mut self){
  self.cached_r_vector=match self.joint_type{
   FeatherstoneJointType::Revolute=>{
    let q=Quat::from_axis_angle(self.axes[0].top,self.joint_pos[0]);
    q.rotate(self.d_vector)+self.e_vector}
   FeatherstoneJointType::Prismatic=>
    self.d_vector+self.axes[0].bottom*self.joint_pos[0]+self.e_vector,
   _=>self.d_vector+self.e_vector};
  self.cached_r_vector_interpolate=self.cached_r_vector;}
 pub fn inv_mass(&self)->Scalar{if self.mass>0.0{1.0/self.mass}else{0.0}}
 pub fn clear_forces(&mut self){self.applied_force=Vec3::ZERO;self.applied_torque=Vec3::ZERO;
  self.applied_constraint_force=Vec3::ZERO;self.applied_constraint_torque=Vec3::ZERO;
  self.joint_torque=[0.0;6];}
 pub fn add_joint_torque(&mut self,dof:usize,t:Scalar){self.joint_torque[dof]+=t;}
 pub fn clamp_joint_pos(&mut self){
  if self.joint_lower_limit<self.joint_upper_limit{
   self.joint_pos[0]=self.joint_pos[0].clamp(self.joint_lower_limit,self.joint_upper_limit);}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn revolute_cache(){let mut l=MultiBodyLink::new(1.0,Vec3::new(1.0,1.0,1.0),-1,
   FeatherstoneJointType::Revolute,Vec3::new(1.0,0.0,0.0),Vec3::ZERO);
  l.setup_axis(Vec3::new(0.0,0.0,1.0));
  assert_eq!(l.axes[0].bottom,Vec3::new(0.0,1.0,0.0));
  l.joint_pos[0]=std::f64::consts::FRAC_PI_2;l.update_cache();
  assert!(l.cached_r_vector.x.abs()<1e-9&&(l.cached_r_vector.y-1.0).abs()<1e-9);}
 #[test] fn dof_counts(){assert_eq!(FeatherstoneJointType::Spherical.dof_count(),3);
  assert_eq!(FeatherstoneJointType::Spherical.pos_var_count(),4);
  assert_eq!(FeatherstoneJointType::Fixed.dof_count(),0);}}
