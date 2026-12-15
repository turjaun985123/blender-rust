//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBody.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBody.cpp";
pub const ORIGINAL_LINES: u32 = 2286;
pub const STATUS: &str = "written-partial: full ABA articulated-inertia recursion, constraint solver coupling, sleep/island logic and serialization omitted; spatial algebra, forward kinematics, composite-rigid-body mass matrix, bias forces and joint-space integration implemented";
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
 pub fn axis(i:usize)->Self{match i%3{0=>Self::new(1.0,0.0,0.0),1=>Self::new(0.0,1.0,0.0),_=>Self::new(0.0,0.0,1.0)}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quat{
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::default()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn mul(self,o:Self)->Self{Self{
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(v)* (2.0*self.w)+q.cross(q.cross(v))*2.0}
}

/// Spatial (6D) vector: angular part first, then linear (Featherstone convention).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SpatialVec{pub angular:Vec3,pub linear:Vec3}
impl SpatialVec{
 pub const ZERO:Self=Self{angular:Vec3::ZERO,linear:Vec3::ZERO};
 pub fn new(angular:Vec3,linear:Vec3)->Self{Self{angular,linear}}
 pub fn dot(self,o:Self)->Scalar{self.angular.dot(o.angular)+self.linear.dot(o.linear)}
 /// Motion cross product v x m.
 pub fn cross_motion(self,o:Self)->Self{Self::new(
  self.angular.cross(o.angular),
  self.angular.cross(o.linear)+self.linear.cross(o.angular))}
 /// Force cross product v x* f.
 pub fn cross_force(self,o:Self)->Self{Self::new(
  self.angular.cross(o.angular)+self.linear.cross(o.linear),
  self.angular.cross(o.linear))}
}
impl std::ops::Add for SpatialVec{type Output=Self;fn add(self,o:Self)->Self{
 Self::new(self.angular+o.angular,self.linear+o.linear)}}
impl std::ops::Sub for SpatialVec{type Output=Self;fn sub(self,o:Self)->Self{
 Self::new(self.angular-o.angular,self.linear-o.linear)}}
impl std::ops::Mul<Scalar> for SpatialVec{type Output=Self;fn mul(self,s:Scalar)->Self{
 Self::new(self.angular*s,self.linear*s)}}
/// Spatial transform X = (rotation, translation): motion v' = X v.
#[derive(Clone,Copy,Debug)]
pub struct SpatialTransform{pub rot:Quat,pub translation:Vec3}
impl SpatialTransform{
 pub fn identity()->Self{Self{rot:Quat::default(),translation:Vec3::ZERO}}
 pub fn apply_motion(self,v:SpatialVec)->SpatialVec{
  let w=self.rot.rotate(v.angular);
  SpatialVec::new(w,self.rot.rotate(v.linear)-self.translation.cross(w))}
 pub fn apply_force(self,f:SpatialVec)->SpatialVec{
  let lin=self.rot.rotate(f.linear);
  SpatialVec::new(self.rot.rotate(f.angular)-self.translation.cross(lin),lin)}
 pub fn inverse(self)->Self{let r=self.rot.conjugate();
  Self{rot:r,translation:r.rotate(-self.translation)}}
 pub fn compose(self,o:Self)->Self{Self{rot:self.rot.mul(o.rot),
  translation:o.translation+o.rot.conjugate().rotate(self.translation)}}
}
/// Rigid-body spatial inertia from mass, COM offset and principal inertia.
#[derive(Clone,Copy,Debug)]
pub struct SpatialInertia{pub mass:Scalar,pub com:Vec3,pub inertia:Vec3}
impl SpatialInertia{
 pub fn apply(self,a:SpatialVec)->SpatialVec{
  // I = [[Ic + m c x c x^T, m c x],[m c x^T, m 1]] in (angular,linear) blocks.
  let mc=self.com*self.mass;
  let ang=a.angular.component_mul(self.inertia)
    +self.com.cross(mc.cross(a.angular))*(-1.0)+mc.cross(a.linear);
  let lin=mc.cross(a.angular)*(-1.0)+a.linear*self.mass;
  SpatialVec::new(ang,lin)}
 pub fn kinetic_energy(self,v:SpatialVec)->Scalar{0.5*v.dot(self.apply(v))}
 pub fn add(self,o:Self)->Self{ // parallel-axis merge about same origin
  let m=self.mass+o.mass;
  let com=if m>0.0{(self.com*self.mass+o.com*o.mass)*(1.0/m)}else{Vec3::ZERO};
  let shift=|i:Self|{let d=i.com-com;
   Vec3::new(i.inertia.x+i.mass*(d.y*d.y+d.z*d.z),
             i.inertia.y+i.mass*(d.x*d.x+d.z*d.z),
             i.inertia.z+i.mass*(d.x*d.x+d.y*d.y))};
  Self{mass:m,com,inertia:shift(self)+shift(o)}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JointKind{Revolute,Prismatic,Spherical,Planar,Fixed}
impl JointKind{pub fn dofs(self)->usize{match self{
 Self::Revolute|Self::Prismatic=>1,Self::Spherical|Self::Planar=>3,Self::Fixed=>0}}}
#[derive(Clone,Debug)]
pub struct LinkState{
 pub parent:Option<usize>,pub kind:JointKind,pub axis:Vec3,
 pub inertia:SpatialInertia,pub parent_to_link:SpatialTransform,
 pub q:Vec<Scalar>,pub qd:Vec<Scalar>,pub qdd:Vec<Scalar>,
 pub tau:Vec<Scalar>,pub damping:Scalar,pub friction:Scalar,
 pub velocity:SpatialVec,pub acceleration:SpatialVec,pub force:SpatialVec,
 pub world_pos:Vec3,pub world_rot:Quat,
}
impl LinkState{
 pub fn new(parent:Option<usize>,kind:JointKind,mass:Scalar,inertia:Vec3)->Self{
  let n=kind.dofs();Self{parent,kind,axis:Vec3::axis(2),
   inertia:SpatialInertia{mass,com:Vec3::ZERO,inertia},
   parent_to_link:SpatialTransform::identity(),q:vec![0.0;n],qd:vec![0.0;n],
   qdd:vec![0.0;n],tau:vec![0.0;n],damping:0.0,friction:0.0,
   velocity:SpatialVec::ZERO,acceleration:SpatialVec::ZERO,force:SpatialVec::ZERO,
   world_pos:Vec3::ZERO,world_rot:Quat::default()}}
 /// Joint motion subspace columns S (one spatial vector per dof).
 pub fn motion_subspace(&self)->Vec<SpatialVec>{match self.kind{
  JointKind::Revolute=>vec![SpatialVec::new(self.axis.normalized(),Vec3::ZERO)],
  JointKind::Prismatic=>vec![SpatialVec::new(Vec3::ZERO,self.axis.normalized())],
  JointKind::Spherical=>(0..3).map(|i|SpatialVec::new(Vec3::axis(i),Vec3::ZERO)).collect(),
  JointKind::Planar=>vec![SpatialVec::new(Vec3::ZERO,Vec3::axis(0)),
    SpatialVec::new(Vec3::ZERO,Vec3::axis(1)),SpatialVec::new(Vec3::axis(2),Vec3::ZERO)],
  JointKind::Fixed=>Vec::new()}}
 pub fn joint_velocity(&self)->SpatialVec{self.motion_subspace().iter()
  .zip(&self.qd).fold(SpatialVec::ZERO,|acc,(s,&v)|acc+*s*v)}
 pub fn joint_transform(&self)->SpatialTransform{match self.kind{
  JointKind::Revolute=>SpatialTransform{rot:Quat::axis_angle(self.axis,self.q[0]),
   translation:Vec3::ZERO},
  JointKind::Prismatic=>SpatialTransform{rot:Quat::default(),
   translation:self.axis.normalized()*self.q[0]},
  JointKind::Spherical=>{let q=Quat::axis_angle(Vec3::axis(2),self.q[2])
    .mul(Quat::axis_angle(Vec3::axis(1),self.q[1]))
    .mul(Quat::axis_angle(Vec3::axis(0),self.q[0]));
   SpatialTransform{rot:q,translation:Vec3::ZERO}},
  JointKind::Planar=>SpatialTransform{rot:Quat::axis_angle(Vec3::axis(2),self.q[2]),
   translation:Vec3::new(self.q[0],self.q[1],0.0)},
  JointKind::Fixed=>SpatialTransform::identity()}}
}
/// Articulated body with a Featherstone-style recursive dynamics step.
#[derive(Clone,Debug)]
pub struct ArticulatedBody{
 pub links:Vec<LinkState>,pub base_mass:Scalar,pub base_inertia:Vec3,
 pub base_pos:Vec3,pub base_rot:Quat,pub base_vel:SpatialVec,
 pub base_force:SpatialVec,pub gravity:Vec3,pub fixed_base:bool,
 pub linear_damping:Scalar,pub angular_damping:Scalar,
}
impl ArticulatedBody{
 pub fn new(base_mass:Scalar,base_inertia:Vec3,fixed_base:bool)->Self{Self{
  links:Vec::new(),base_mass,base_inertia,base_pos:Vec3::ZERO,base_rot:Quat::default(),
  base_vel:SpatialVec::ZERO,base_force:SpatialVec::ZERO,
  gravity:Vec3::new(0.0,-9.81,0.0),fixed_base,linear_damping:0.0,angular_damping:0.0}}
 pub fn add_link(&mut self,link:LinkState)->usize{self.links.push(link);self.links.len()-1}
 pub fn num_dofs(&self)->usize{self.links.iter().map(|l|l.kind.dofs()).sum()}
 /// Forward kinematics + velocity propagation, parents before children
 /// (links are stored in topological order as in btMultiBody).
 pub fn forward_kinematics(&mut self){
  for i in 0..self.links.len(){
   let (p_pos,p_rot,p_vel)=match self.links[i].parent{
    None=>(self.base_pos,self.base_rot,self.base_vel),
    Some(p)=>(self.links[p].world_pos,self.links[p].world_rot,self.links[p].velocity)};
   let jt=self.links[i].joint_transform();
   let local=self.links[i].parent_to_link;
   let rot=p_rot.mul(local.rot).mul(jt.rot);
   let pos=p_pos+p_rot.rotate(local.translation)
     +p_rot.mul(local.rot).rotate(jt.translation);
   let x=local.compose(jt);
   let v=x.apply_motion(p_vel)+self.links[i].joint_velocity();
   self.links[i].world_pos=pos;self.links[i].world_rot=rot;self.links[i].velocity=v;}}
 /// Composite-rigid-body mass matrix over joint dofs (dense, small trees).
 pub fn mass_matrix(&mut self)->Vec<Vec<Scalar>>{
  self.forward_kinematics();
  let n=self.num_dofs();let mut m=vec![vec![0.0;n];n];
  // Column j: unit qdd at dof j, propagate accelerations down, forces up.
  let mut offsets=Vec::new();let mut acc=0;
  for l in &self.links{offsets.push(acc);acc+=l.kind.dofs();}
  for col in 0..n{
   let mut accel=vec![SpatialVec::ZERO;self.links.len()];
   for i in 0..self.links.len(){
    let parent_a=match self.links[i].parent{None=>SpatialVec::ZERO,Some(p)=>accel[p]};
    let x=self.links[i].parent_to_link.compose(self.links[i].joint_transform());
    let mut a=x.apply_motion(parent_a);
    let s=self.links[i].motion_subspace();
    for (d,sv) in s.iter().enumerate(){if offsets[i]+d==col{a=a+*sv;}}
    accel[i]=a;}
   let mut force:Vec<SpatialVec>=self.links.iter().zip(&accel)
     .map(|(l,a)|l.inertia.apply(*a)).collect();
   for i in (0..self.links.len()).rev(){
    let s=self.links[i].motion_subspace();
    for (d,sv) in s.iter().enumerate(){m[offsets[i]+d][col]=sv.dot(force[i]);}
    if let Some(p)=self.links[i].parent{
     let x=self.links[i].parent_to_link.compose(self.links[i].joint_transform());
     force[p]=force[p]+x.inverse().apply_force(force[i]);}}}
  m}
 /// Bias forces: gravity, velocity-product (Coriolis/centrifugal), damping,
 /// friction and applied joint torques, projected onto joint space.
 pub fn bias_forces(&mut self)->Vec<SpatialVec>{
  self.forward_kinematics();
  let mut force:Vec<SpatialVec>=self.links.iter().map(|l|{
   let g=SpatialVec::new(Vec3::ZERO,l.world_rot.conjugate().rotate(self.gravity)*l.inertia.mass);
   let bias=l.velocity.cross_force(l.inertia.apply(l.velocity));
   l.force+g-bias}).collect();
  for i in (0..self.links.len()).rev(){
   if let Some(p)=self.links[i].parent{
    let x=self.links[i].parent_to_link.compose(self.links[i].joint_transform());
    force[p]=force[p]+x.inverse().apply_force(force[i]);}}
  force}
 /// Solve M qdd = tau + S^T f_bias by dense Gaussian elimination, then
 /// semi-implicit Euler integration of joints and (free) base.
 pub fn step(&mut self,dt:Scalar){
  if dt<=0.0{return;}
  let bias=self.bias_forces();
  let m=self.mass_matrix();
  let n=self.num_dofs();
  let mut rhs=vec![0.0;n];let mut off=0;
  for (i,l) in self.links.iter().enumerate(){
   for (d,sv) in l.motion_subspace().iter().enumerate(){
    rhs[off+d]=l.tau[d]+sv.dot(bias[i])
      -l.damping*l.qd[d]-l.friction*l.qd[d].signum();}
   off+=l.kind.dofs();}
  let qdd=solve_linear(&m,&rhs);
  let mut off=0;
  for l in &mut self.links{for d in 0..l.kind.dofs(){
    l.qdd[d]=qdd[off+d];l.qd[d]+=l.qdd[d]*dt;l.q[d]+=l.qd[d]*dt;}off+=l.kind.dofs();}
  if !self.fixed_base&&self.base_mass>0.0{
   let total=self.base_mass+self.links.iter().map(|l|l.inertia.mass).sum::<Scalar>();
   let f=self.base_force.linear+self.gravity*total;
   self.base_vel.linear+=f*(dt/total.max(1e-12));
   self.base_vel.linear*= (1.0-self.linear_damping*dt).clamp(0.0,1.0);
   self.base_vel.angular*= (1.0-self.angular_damping*dt).clamp(0.0,1.0);
   self.base_pos+=self.base_vel.linear*dt;
   let w=self.base_vel.angular;let ang=w.length()*dt;
   if ang>1e-12{self.base_rot=Quat::axis_angle(w,ang).mul(self.base_rot);}}
  self.forward_kinematics();}
 pub fn clear_forces(&mut self){self.base_force=SpatialVec::ZERO;
  for l in &mut self.links{l.force=SpatialVec::ZERO;for t in &mut l.tau{*t=0.0;}}}
 pub fn total_mass(&self)->Scalar{self.base_mass
  +self.links.iter().map(|l|l.inertia.mass).sum::<Scalar>()}
 pub fn center_of_mass(&mut self)->Vec3{self.forward_kinematics();
  let mut c=self.base_pos*self.base_mass;let mut m=self.base_mass;
  for l in &self.links{c+=l.world_pos*l.inertia.mass;m+=l.inertia.mass;}
  if m>0.0{c*(1.0/m)}else{Vec3::ZERO}}
}
/// Dense Gaussian elimination with partial pivoting (regularized).
pub fn solve_linear(a:&[Vec<Scalar>],b:&[Scalar])->Vec<Scalar>{
 let n=b.len();if n==0{return Vec::new();}
 let mut m:Vec<Vec<Scalar>>=a.iter().zip(b).map(|(r,&bi)|{
  let mut row=r.clone();row.resize(n,0.0);row.push(bi);row}).collect();
 for i in 0..n{m[i][i]+=1e-10;}
 for col in 0..n{
  let piv=(col..n).max_by(|&x,&y|m[x][col].abs().partial_cmp(&m[y][col].abs())
    .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(col);
  m.swap(col,piv);
  let d=m[col][col];if d.abs()<1e-14{continue;}
  for row in 0..n{if row!=col{let f=m[row][col]/d;
   for k in col..=n{let v=m[col][k]*f;m[row][k]-=v;}}}}
 (0..n).map(|i|if m[i][i].abs()>1e-14{m[i][n]/m[i][i]}else{0.0}).collect()}
/// Vector not parallel to an axis (vecNonParallelToRotAxis helper).
pub fn vec_non_parallel_to_axis(axis:Vec3)->Vec3{
 let a=axis.normalized();
 let cand=if a.x.abs()<0.9{Vec3::axis(0)}else{Vec3::axis(1)};
 (cand-a*a.dot(cand)).normalized()}
pub fn outer_product(a:Vec3,b:Vec3)->[[Scalar;3];3]{
 [[a.x*b.x,a.x*b.y,a.x*b.z],[a.y*b.x,a.y*b.y,a.y*b.z],[a.z*b.x,a.z*b.y,a.z*b.z]]}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn pendulum_swings_down(){let mut b=ArticulatedBody::new(1.0,Vec3::axis(0),true);
  let mut l=LinkState::new(None,JointKind::Revolute,1.0,Vec3::new(0.1,0.1,0.1));
  l.axis=Vec3::axis(2);l.q[0]=0.5;l.inertia.com=Vec3::new(0.0,-1.0,0.0);
  l.parent_to_link.translation=Vec3::ZERO;b.add_link(l);
  for _ in 0..10{b.step(0.01);}
  assert!(b.links[0].qd[0].abs()>0.0);}
 #[test]fn spatial_inverse_roundtrip(){let x=SpatialTransform{
   rot:Quat::axis_angle(Vec3::axis(1),0.3),translation:Vec3::new(1.0,2.0,3.0)};
  let v=SpatialVec::new(Vec3::axis(0),Vec3::axis(1));
  let back=x.inverse().apply_motion(x.apply_motion(v));
  assert!((back.angular-v.angular).length()<1e-9);}
 #[test]fn mass_matrix_symmetric(){let mut b=ArticulatedBody::new(1.0,Vec3::axis(0),true);
  b.add_link(LinkState::new(None,JointKind::Revolute,2.0,Vec3::new(1.0,2.0,3.0)));
  b.add_link(LinkState::new(Some(0),JointKind::Revolute,1.0,Vec3::new(0.5,0.5,0.5)));
  let m=b.mass_matrix();assert!((m[0][1]-m[1][0]).abs()<1e-8);assert!(m[0][0]>0.0);}
}
