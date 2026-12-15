//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableContactConstraint.h` (Blender upstream 7d892b4e).
//! Contact constraint hierarchy for deformable bodies: static, anchor, rigid, face-node.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableContactConstraint.h";
pub const ORIGINAL_LINES: u32 = 284;
pub const STATUS: &str = "written-partial: btSoftBody node/face and rigid/multibody pointers replaced by indices, velocities and precomputed contact coefficients; constraint hierarchy, static constraint and velocity accessors implemented (solvers in the .cpp port)";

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
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Row-major 3x3 matrix (btMatrix3x3 analogue); columns are deformation images.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub r:[Vec3;3]}
impl Mat3{
 pub const ZERO:Self=Self{r:[Vec3::ZERO;3]};
 pub const IDENTITY:Self=Self{r:[Vec3{x:1.0,y:0.0,z:0.0},Vec3{x:0.0,y:1.0,z:0.0},Vec3{x:0.0,y:0.0,z:1.0}]};
 pub fn from_columns(c0:Vec3,c1:Vec3,c2:Vec3)->Self{Self{r:[Vec3::new(c0.x,c1.x,c2.x),Vec3::new(c0.y,c1.y,c2.y),Vec3::new(c0.z,c1.z,c2.z)]}}
 pub fn column(self,i:usize)->Vec3{Vec3::new(self.r[0].axis(i),self.r[1].axis(i),self.r[2].axis(i))}
 pub fn transpose(self)->Self{Self::from_columns(self.r[0],self.r[1],self.r[2])}
 pub fn trace(self)->Scalar{self.r[0].x+self.r[1].y+self.r[2].z}
 pub fn determinant(self)->Scalar{self.column(0).dot(self.column(1).cross(self.column(2)))}
 pub fn frobenius2(self)->Scalar{self.r.iter().map(|v|v.length2()).sum()}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.r[0].dot(v),self.r[1].dot(v),self.r[2].dot(v))}
 pub fn inverse(self)->Option<Self>{let d=self.determinant();if d.abs()<1e-14{return None;}
  let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Some(Self{r:[b.cross(c)*(1.0/d),c.cross(a)*(1.0/d),a.cross(b)*(1.0/d)]})}
 pub fn cofactor(self)->Self{let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Self::from_columns(b.cross(c),c.cross(a),a.cross(b))}
 pub fn scaled(self,s:Scalar)->Self{Self{r:[self.r[0]*s,self.r[1]*s,self.r[2]*s]}}
 pub fn diag(v:Vec3)->Self{Self{r:[Vec3::new(v.x,0.0,0.0),Vec3::new(0.0,v.y,0.0),Vec3::new(0.0,0.0,v.z)]}}
 pub fn outer(a:Vec3,b:Vec3)->Self{Self{r:[b*a.x,b*a.y,b*a.z]}}
}
impl std::ops::Add for Mat3{type Output=Self;fn add(self,o:Self)->Self{Self{r:[self.r[0]+o.r[0],self.r[1]+o.r[1],self.r[2]+o.r[2]]}}}
impl std::ops::Sub for Mat3{type Output=Self;fn sub(self,o:Self)->Self{Self{r:[self.r[0]-o.r[0],self.r[1]-o.r[1],self.r[2]-o.r[2]]}}}
impl std::ops::Mul for Mat3{type Output=Self;fn mul(self,o:Self)->Self{
 Self::from_columns(self.mul_vec(o.column(0)),self.mul_vec(o.column(1)),self.mul_vec(o.column(2)))}}
impl std::ops::Mul<Scalar> for Mat3{type Output=Self;fn mul(self,s:Scalar)->Self{self.scaled(s)}}
pub fn mat_dot(a:Mat3,b:Mat3)->Scalar{a.r.iter().zip(b.r.iter()).map(|(x,y)|x.dot(*y)).sum()}

/// Solver-wide parameters (btContactSolverInfo subset used here).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactSolverInfo{
 pub time_step:Scalar,pub split_impulse:bool,
 pub deformable_erp:Scalar,pub deformable_cfm:Scalar,
 pub deformable_max_error_reduction:Scalar}
impl Default for ContactSolverInfo{
 fn default()->Self{Self{time_step:1.0/60.0,split_impulse:false,
  deformable_erp:0.2,deformable_cfm:0.0,deformable_max_error_reduction:0.2}}}
/// Contact point info (btSoftBody::sCti subset).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Cti{pub normal:Vec3,pub offset:Scalar,pub bary:Vec3,
 pub collision_object:Option<u64>}
impl Default for Cti{
 fn default()->Self{Self{normal:Vec3::new(0.0,1.0,0.0),offset:0.0,
  bary:Vec3::ZERO,collision_object:None}}}
/// Precomputed contact coefficients (DeformableRigidContact subset):
/// c0 impulse matrix, c1 relative anchor, c3 friction, c5 inverse-mass
/// matrix of the deformable side, tangents t1/t2.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidContactData{
 pub cti:Cti,pub c0:Mat3,pub c1:Vec3,pub friction:Scalar,pub c5:Mat3,
 pub t1:Vec3,pub t2:Vec3,pub penetration:Scalar}
impl RigidContactData{
 pub fn new(normal:Vec3,inv_mass_deformable:Scalar,inv_mass_rigid:Scalar,
   friction:Scalar,penetration:Scalar)->Self{
  let n=normal.normalized();
  let t1=if n.x.abs()<0.9{Vec3::new(1.0,0.0,0.0).cross(n).normalized()}
   else{Vec3::new(0.0,1.0,0.0).cross(n).normalized()};
  let total=inv_mass_deformable+inv_mass_rigid;
  Self{cti:Cti{normal:n,..Cti::default()},c1:Vec3::ZERO,friction,penetration,
   c0:if total>0.0{Mat3::IDENTITY.scaled(1.0/total)}else{Mat3::ZERO},
   c5:Mat3::IDENTITY.scaled(inv_mass_deformable),t1,t2:n.cross(t1)}}}

/// Abstract contact constraint (btDeformableContactConstraint).
pub trait DeformableContactConstraint{
 fn is_static(&self)->bool;
 fn normal(&self)->Vec3;
 fn solve_constraint(&mut self,info:&ContactSolverInfo)->Scalar;
 fn va(&self)->Vec3; // velocity of object A (rigid side)
 fn vb(&self)->Vec3; // velocity of object B (deformable side)
 fn dv(&self,node:usize)->Vec3;
 fn apply_impulse(&mut self,impulse:Vec3);
 fn set_penetration_scale(&mut self,scale:Scalar);
 fn relative_velocity(&self)->Vec3{self.vb()-self.va()}
 fn normal_velocity(&self)->Scalar{self.relative_velocity().dot(self.normal())}
}
/// Pinned node: every velocity zero, impulse ignored.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DeformableStaticConstraint{pub node:usize}
impl DeformableContactConstraint for DeformableStaticConstraint{
 fn is_static(&self)->bool{false}
 fn normal(&self)->Vec3{Vec3::ZERO}
 fn solve_constraint(&mut self,_info:&ContactSolverInfo)->Scalar{0.0}
 fn va(&self)->Vec3{Vec3::ZERO}
 fn vb(&self)->Vec3{Vec3::ZERO}
 fn dv(&self,_node:usize)->Vec3{Vec3::ZERO}
 fn apply_impulse(&mut self,_impulse:Vec3){}
 fn set_penetration_scale(&mut self,_scale:Scalar){}
}
/// Node anchored to a rigid body point (DeformableNodeRigidAnchor).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NodeAnchorConstraint{
 pub node:usize,pub node_velocity:Vec3,pub anchor_velocity:Vec3,
 pub c0:Mat3,pub c1:Vec3,pub c2:Scalar,pub normal:Vec3,pub is_static:bool}
impl NodeAnchorConstraint{
 pub fn new(node:usize,c0:Mat3,c2:Scalar,normal:Vec3)->Self{
  Self{node,node_velocity:Vec3::ZERO,anchor_velocity:Vec3::ZERO,
   c0,c1:Vec3::ZERO,c2,normal,is_static:false}}
}
/// Shared state of deformable-vs-rigid constraints.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidContactConstraint{
 pub contact:RigidContactData,
 pub total_normal_dv:Vec3,pub total_tangent_dv:Vec3,
 pub penetration:Scalar,pub total_split_impulse:Scalar,
 pub binding:bool,pub is_static:bool,
 pub rigid_velocity:Vec3,pub split_rigid_velocity:Vec3}
impl RigidContactConstraint{
 pub fn new(contact:RigidContactData)->Self{
  Self{penetration:contact.penetration,contact,
   total_normal_dv:Vec3::ZERO,total_tangent_dv:Vec3::ZERO,
   total_split_impulse:0.0,binding:false,is_static:false,
   rigid_velocity:Vec3::ZERO,split_rigid_velocity:Vec3::ZERO}}
 pub fn set_penetration_scale(&mut self,scale:Scalar){self.penetration*=scale;}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NodeRigidContactConstraint{
 pub base:RigidContactConstraint,pub node:usize,
 pub node_velocity:Vec3,pub node_split_velocity:Vec3,pub dv_accum:Vec3}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FaceRigidContactConstraint{
 pub base:RigidContactConstraint,pub face:[usize;3],pub bary:Vec3,
 pub node_velocities:[Vec3;3],pub node_split_velocities:[Vec3;3],
 pub dv_accum:[Vec3;3],pub use_strain_limiting:bool}
impl FaceRigidContactConstraint{
 /// Face velocity at the contact point (barycentric blend).
 pub fn face_velocity(&self)->Vec3{
  self.node_velocities[0]*self.bary.x+self.node_velocities[1]*self.bary.y
  +self.node_velocities[2]*self.bary.z}
 pub fn face_split_velocity(&self)->Vec3{
  self.node_split_velocities[0]*self.bary.x
  +self.node_split_velocities[1]*self.bary.y
  +self.node_split_velocities[2]*self.bary.z}
}
/// Deformable face vs deformable node.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FaceNodeContactConstraint{
 pub node:usize,pub face:[usize;3],pub bary:Vec3,pub normal:Vec3,
 pub friction:Scalar,pub penetration:Scalar,
 pub node_velocity:Vec3,pub face_node_velocities:[Vec3;3],
 pub total_normal_dv:Vec3,pub total_tangent_dv:Vec3,
 pub dv_node:Vec3,pub dv_face:[Vec3;3],pub inv_mass_node:Scalar,
 pub inv_mass_face:Scalar,pub is_static:bool}
impl FaceNodeContactConstraint{
 pub fn face_velocity(&self)->Vec3{
  self.face_node_velocities[0]*self.bary.x
  +self.face_node_velocities[1]*self.bary.y
  +self.face_node_velocities[2]*self.bary.z}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn static_constraint_is_inert(){
  let mut c=DeformableStaticConstraint{node:3};
  assert_eq!(c.solve_constraint(&ContactSolverInfo::default()),0.0);
  c.apply_impulse(Vec3::new(1.0,2.0,3.0));
  assert_eq!(c.vb(),Vec3::ZERO);assert_eq!(c.dv(3),Vec3::ZERO);}
 #[test] fn contact_data_tangents_orthonormal(){
  let d=RigidContactData::new(Vec3::new(0.0,2.0,0.0),0.5,0.5,0.4,0.01);
  assert!((d.cti.normal.length()-1.0).abs()<1e-12);
  assert!(d.t1.dot(d.cti.normal).abs()<1e-12);
  assert!(d.t2.dot(d.cti.normal).abs()<1e-12);
  assert_eq!(d.c0.r[0].x,1.0);}
 #[test] fn face_velocity_barycentric(){
  let base=RigidContactConstraint::new(
   RigidContactData::new(Vec3::new(0.0,1.0,0.0),1.0,0.0,0.5,0.0));
  let f=FaceRigidContactConstraint{base,face:[0,1,2],
   bary:Vec3::new(0.5,0.25,0.25),
   node_velocities:[Vec3::new(2.0,0.0,0.0),Vec3::new(0.0,4.0,0.0),Vec3::ZERO],
   node_split_velocities:[Vec3::ZERO;3],dv_accum:[Vec3::ZERO;3],
   use_strain_limiting:false};
  assert_eq!(f.face_velocity(),Vec3::new(1.0,1.0,0.0));}
}
