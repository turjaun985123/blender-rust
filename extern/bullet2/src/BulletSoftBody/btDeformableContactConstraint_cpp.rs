//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableContactConstraint.cpp` (Blender upstream 7d892b4e).
//! Constraint solves: anchor projection, rigid contact with Coulomb friction, split impulse.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableContactConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 720;
pub const STATUS: &str = "written-partial: rigid-body/multibody impulse application and strain-limiting face impulse detail omitted (impulses returned/accumulated instead); anchor, rigid normal+friction, split-impulse and face-node constraint solves implemented";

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

/// Outcome of a solve: residual squared plus impulse for the rigid side.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolveOutcome{pub residual_square:Scalar,pub rigid_impulse:Vec3,
 pub binding:bool,pub is_static:bool}
/// Node anchor: impulse = c0 * (vb - va) drives relative velocity to zero;
/// node velocity changes by -c2 * impulse. Residual is |vr|^4 upstream.
pub fn solve_node_anchor(node_velocity:&mut Vec3,anchor_velocity:Vec3,
  c0:Mat3,c2:Scalar)->SolveOutcome{
 let vr=*node_velocity-anchor_velocity;
 let dn=vr.dot(vr);
 let impulse=c0.mul_vec(vr);
 *node_velocity-=impulse*c2;
 SolveOutcome{residual_square:dn*dn,rigid_impulse:impulse,
  binding:true,is_static:false}}
/// Deformable-vs-rigid contact solve (normal + friction), shared by node
/// and face variants. `vb` is updated through the accumulated dv; the
/// caller applies `rigid_impulse` to the rigid/multibody side.
pub struct RigidContactSolver{
 pub contact:RigidContactData,
 pub total_normal_dv:Vec3,pub total_tangent_dv:Vec3,
 pub penetration:Scalar,pub total_split_impulse:Scalar,
 pub binding:bool,pub is_static:bool}
impl RigidContactSolver{
 pub fn new(contact:RigidContactData)->Self{
  Self{penetration:contact.penetration,contact,
   total_normal_dv:Vec3::ZERO,total_tangent_dv:Vec3::ZERO,
   total_split_impulse:0.0,binding:false,is_static:false}}
 pub fn set_penetration_scale(&mut self,scale:Scalar){self.penetration*=scale;}
 pub fn solve(&mut self,va:Vec3,vb:&mut Vec3,info:&ContactSolverInfo)->SolveOutcome{
  let n=self.contact.cti.normal;
  let vr=*vb-va;
  let mut dn=vr.dot(n)+self.total_normal_dv.dot(n)*info.deformable_cfm;
  if self.penetration>0.0{dn+=self.penetration/info.time_step;}
  if !info.split_impulse{
   dn+=self.penetration*info.deformable_erp/info.time_step;}
  let mut drive=vr+self.total_normal_dv*info.deformable_cfm;
  if self.penetration>0.0{drive+=n*(self.penetration/info.time_step);}
  if !info.split_impulse{
   drive+=n*(self.penetration*info.deformable_erp/info.time_step);}
  let impulse=self.contact.c0.mul_vec(drive);
  let impulse_normal=self.contact.c0.mul_vec(n*dn);
  let impulse_tangent=impulse-impulse_normal;
  self.binding=true;
  let residual_square=dn*dn;
  let old_tangent_dv=self.total_tangent_dv;
  self.total_normal_dv-=self.contact.c5.mul_vec(impulse_normal);
  self.total_tangent_dv-=self.contact.c5.mul_vec(impulse_tangent);
  let mut applied_tangent=impulse_tangent;
  if self.total_normal_dv.dot(n)<0.0{
   // Separating: no binding, no friction.
   self.binding=false;self.is_static=false;
   self.total_normal_dv=Vec3::ZERO;self.total_tangent_dv=Vec3::ZERO;
   applied_tangent=Vec3::ZERO;
  }else if self.total_normal_dv.length()*self.contact.friction
      <self.total_tangent_dv.length(){
   // Dynamic friction: clamp tangent dv to the Coulomb cone.
   self.is_static=false;
   let limit=self.total_normal_dv.length()*self.contact.friction;
   self.total_tangent_dv=if self.total_tangent_dv.length()<1e-12{Vec3::ZERO}
    else{self.total_tangent_dv.normalized()*limit};
   if let Some(inv_c5)=self.contact.c5.inverse(){
    applied_tangent=inv_c5.mul_vec(old_tangent_dv-self.total_tangent_dv);}
  }else{
   self.is_static=true; // static friction holds
  }
  let total_impulse=impulse_normal+applied_tangent;
  *vb-=self.contact.c5.mul_vec(total_impulse);
  SolveOutcome{residual_square,rigid_impulse:total_impulse,
   binding:self.binding,is_static:self.is_static}}
 /// Split impulse: positional correction only, clamped per step.
 pub fn solve_split_impulse(&mut self,va_split:Vec3,vb_split:&mut Vec3,
   info:&ContactSolverInfo)->SolveOutcome{
  let n=self.contact.cti.normal;
  let vr=*vb_split-va_split;
  let max_correction=info.deformable_max_error_reduction;
  let mut dn=vr.dot(n)+self.penetration*info.deformable_erp/info.time_step;
  if self.total_split_impulse+dn>max_correction{
   dn=max_correction-self.total_split_impulse;}
  if self.total_split_impulse+dn<-max_correction{
   dn=-max_correction-self.total_split_impulse;}
  self.total_split_impulse+=dn;
  let impulse=self.contact.c0.mul_vec(n*dn);
  *vb_split-=self.contact.c5.mul_vec(impulse);
  SolveOutcome{residual_square:dn*dn,rigid_impulse:impulse,
   binding:self.binding,is_static:self.is_static}}
}
/// Face-node contact: same normal/friction structure, both sides deformable.
/// Returns (residual^2, dv_node, dv_face[3]).
pub fn solve_face_node(normal:Vec3,friction:Scalar,penetration:Scalar,
  inv_mass_node:Scalar,inv_mass_face:Scalar,bary:Vec3,
  node_velocity:&mut Vec3,face_velocities:&mut [Vec3;3],
  total_normal_dv:&mut Vec3,total_tangent_dv:&mut Vec3,
  info:&ContactSolverInfo)->(Scalar,Vec3,[Vec3;3]){
 let n=normal.normalized();
 let face_v=face_velocities[0]*bary.x+face_velocities[1]*bary.y
  +face_velocities[2]*bary.z;
 let vr=*node_velocity-face_v;
 let mut dn=vr.dot(n);
 if penetration>0.0{dn+=penetration*info.deformable_erp/info.time_step;}
 let denom=inv_mass_node+inv_mass_face*(bary.x*bary.x+bary.y*bary.y+bary.z*bary.z);
 if denom<=0.0||dn>=0.0&&penetration<=0.0{
  return (dn*dn,Vec3::ZERO,[Vec3::ZERO;3]);}
 let lambda=-dn/denom;
 let impulse_n=n*lambda;
 // Friction: cancel tangent relative velocity inside Coulomb cone.
 let vt=vr-n*vr.dot(n);
 let mut impulse_t=vt*(-1.0/denom);
 let max_t=friction*lambda.abs();
 if impulse_t.length()>max_t&&impulse_t.length()>0.0{
  impulse_t=impulse_t.normalized()*max_t;}
 let impulse=impulse_n+impulse_t;
 let dv_node=impulse*inv_mass_node;
 *node_velocity+=dv_node;
 let mut dv_face=[Vec3::ZERO;3];
 for i in 0..3{
  dv_face[i]=impulse*(-inv_mass_face*bary.axis(i));
  face_velocities[i]+=dv_face[i];}
 *total_normal_dv+=impulse_n*inv_mass_node;
 *total_tangent_dv+=impulse_t*inv_mass_node;
 (dn*dn,dv_node,dv_face)}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn anchor_kills_relative_velocity(){
  let mut v=Vec3::new(1.0,2.0,0.0);
  let out=solve_node_anchor(&mut v,Vec3::ZERO,Mat3::IDENTITY,1.0);
  assert_eq!(v,Vec3::ZERO);
  assert_eq!(out.residual_square,25.0);}
 #[test] fn rigid_contact_stops_penetration_velocity(){
  // Node inv mass 1, rigid static: c0=I, c5=I.
  let data=RigidContactData::new(Vec3::new(0.0,1.0,0.0),1.0,0.0,0.5,0.0);
  let mut solver=RigidContactSolver::new(data);
  let mut vb=Vec3::new(0.0,-2.0,0.0);
  let info=ContactSolverInfo::default();
  let out=solver.solve(Vec3::ZERO,&mut vb,&info);
  assert!(out.binding);
  assert!(vb.y.abs()<1e-9,"vb={vb:?}");}
 #[test] fn friction_clamps_tangent(){
  let data=RigidContactData::new(Vec3::new(0.0,1.0,0.0),1.0,0.0,0.1,0.0);
  let mut solver=RigidContactSolver::new(data);
  let mut vb=Vec3::new(5.0,-1.0,0.0);
  let info=ContactSolverInfo::default();
  let out=solver.solve(Vec3::ZERO,&mut vb,&info);
  assert!(!out.is_static); // sliding: dynamic friction
  assert!(vb.x<5.0&&vb.x>4.0,"vb={vb:?}");}
 #[test] fn split_impulse_clamped(){
  let data=RigidContactData::new(Vec3::new(0.0,1.0,0.0),1.0,0.0,0.5,10.0);
  let mut solver=RigidContactSolver::new(data);
  let mut vb=Vec3::ZERO;
  let info=ContactSolverInfo::default();
  solver.solve_split_impulse(Vec3::ZERO,&mut vb,&info);
  assert!(solver.total_split_impulse
   <=info.deformable_max_error_reduction+1e-12);}
 #[test] fn face_node_momentum_exchange(){
  let mut node_v=Vec3::new(0.0,-1.0,0.0);
  let mut face_v=[Vec3::ZERO;3];
  let (mut tn,mut tt)=(Vec3::ZERO,Vec3::ZERO);
  let info=ContactSolverInfo::default();
  let (res,dv_node,_)=solve_face_node(Vec3::new(0.0,1.0,0.0),0.0,0.0,
   1.0,1.0,Vec3::new(1.0/3.0,1.0/3.0,1.0/3.0),
   &mut node_v,&mut face_v,&mut tn,&mut tt,&info);
  assert_eq!(res,1.0);assert!(dv_node.y>0.0);assert!(node_v.y>-1.0);}
}
