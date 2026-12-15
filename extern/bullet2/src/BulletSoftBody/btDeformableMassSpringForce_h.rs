//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMassSpringForce.h` (Blender upstream 7d892b4e).
//! Mass-spring links (structural + bending) as a Lagrangian force.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMassSpringForce.h";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: btSoftBody link storage replaced by explicit link list; elastic/damping forces, differentials, damping diagonal and energies implemented";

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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SpringLink{pub nodes:[usize;2],pub rest_length:Scalar,pub bending:bool}
#[derive(Clone,Debug)]
pub struct DeformableMassSpringForce{
 pub momentum_conserving:bool,
 pub elastic_stiffness:Scalar,pub damping_stiffness:Scalar,pub bending_stiffness:Scalar,
 pub links:Vec<SpringLink>,pub node_count:usize}
impl Default for DeformableMassSpringForce{
 fn default()->Self{Self{momentum_conserving:false,elastic_stiffness:1.0,
  damping_stiffness:0.05,bending_stiffness:-1.0,links:Vec::new(),node_count:0}}}
impl DeformableMassSpringForce{
 pub fn new(k:Scalar,d:Scalar,conserve_angular:bool,bending_k:Scalar)->Self{
  Self{momentum_conserving:conserve_angular,elastic_stiffness:k,
   damping_stiffness:d,bending_stiffness:bending_k,..Self::default()}}
 pub fn force_type_code(&self)->i32{2} // BT_MASSSPRING_FORCE
 fn stiffness(&self,l:&SpringLink)->Scalar{
  if l.bending{self.bending_stiffness}else{self.elastic_stiffness}}
 /// Elastic: f = k (dir - dir_hat * rest) pulled back on both ends.
 /// Positions are the predicted positions q, as upstream.
 pub fn add_scaled_elastic_force(&self,scale:Scalar,q:&[Vec3],force:&mut [Vec3]){
  for l in &self.links{
   let dir=q[l.nodes[1]]-q[l.nodes[0]];
   let n=dir.length();
   let dir_n=if n>1e-12{dir*(1.0/n)}else{Vec3::ZERO};
   let f=(dir-dir_n*l.rest_length)*(scale*self.stiffness(l));
   force[l.nodes[0]]+=f;force[l.nodes[1]]-=f;}}
 /// Damping: viscous along the link; momentum-conserving variant projects
 /// relative velocity onto the link direction, plain variant is isotropic.
 pub fn add_scaled_damping_force(&self,scale:Scalar,x:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  for l in &self.links{
   let v_diff=v[l.nodes[1]]-v[l.nodes[0]];
   let f=if self.momentum_conserving{
     let dir=(x[l.nodes[1]]-x[l.nodes[0]]).normalized();
     dir*(scale*self.damping_stiffness*v_diff.dot(dir))}
    else{v_diff*(scale*self.damping_stiffness)};
   force[l.nodes[0]]+=f;force[l.nodes[1]]-=f;}}
 pub fn add_scaled_forces(&self,scale:Scalar,x:&[Vec3],q:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_elastic_force(scale,q,force);
  self.add_scaled_damping_force(scale,x,v,force);}
 pub fn add_scaled_explicit_force(&self,scale:Scalar,x:&[Vec3],q:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_forces(scale,x,q,v,force);}
 /// Elastic differential: k [I - (r/|d|)(I - d_hat d_hat^T)] dx_diff.
 pub fn add_scaled_elastic_force_differential(&self,scale:Scalar,q:&[Vec3],dx:&[Vec3],df:&mut [Vec3]){
  for l in &self.links{
   let dir=q[l.nodes[0]]-q[l.nodes[1]];
   let n=dir.length();
   let dx_diff=dx[l.nodes[0]]-dx[l.nodes[1]];
   let k=scale*self.stiffness(l);
   let scaled=if n>1e-12{
     let d_hat=dir*(1.0/n);
     let perp=dx_diff-d_hat*dx_diff.dot(d_hat);
     (dx_diff-perp*(l.rest_length/n))*k}
    else{dx_diff*k};
   df[l.nodes[0]]-=scaled;df[l.nodes[1]]+=scaled;}}
 pub fn add_scaled_damping_force_differential(&self,scale:Scalar,x:&[Vec3],dv:&[Vec3],df:&mut [Vec3]){
  let k=self.damping_stiffness*scale;
  for l in &self.links{
   let local=if self.momentum_conserving{
     let dir=(x[l.nodes[1]]-x[l.nodes[0]]).normalized();
     dir*(k*(dv[l.nodes[1]]-dv[l.nodes[0]]).dot(dir))}
    else{(dv[l.nodes[1]]-dv[l.nodes[0]])*k};
   df[l.nodes[0]]+=local;df[l.nodes[1]]-=local;}}
 /// Diagonal of the damping differential (for Jacobi preconditioning).
 pub fn build_damping_force_differential_diagonal(&self,scale:Scalar,x:&[Vec3],diag:&mut [Vec3]){
  let k=self.damping_stiffness*scale;
  for l in &self.links{
   let entry=if self.momentum_conserving{
     let dir=(x[l.nodes[1]]-x[l.nodes[0]]).normalized();
     Vec3::new(dir.x*dir.x,dir.y*dir.y,dir.z*dir.z)*k}
    else{Vec3::new(k,k,k)};
   diag[l.nodes[0]]+=entry;diag[l.nodes[1]]+=entry;}}
 pub fn total_elastic_energy(&self,q:&[Vec3])->f64{
  self.links.iter().map(|l|{
   let stretch=(q[l.nodes[1]]-q[l.nodes[0]]).length()-l.rest_length;
   0.5*self.stiffness(l)*stretch*stretch}).sum()}
 pub fn total_damping_energy(&self,x:&[Vec3],v:&[Vec3])->f64{
  self.links.iter().map(|l|{
   let v_diff=v[l.nodes[1]]-v[l.nodes[0]];
   let rate=if self.momentum_conserving{
     let dir=(x[l.nodes[1]]-x[l.nodes[0]]).normalized();
     v_diff.dot(dir).powi(2)}else{v_diff.length2()};
   0.5*self.damping_stiffness*rate}).sum()}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->DeformableMassSpringForce{
  let mut f=DeformableMassSpringForce::new(10.0,0.5,true,2.0);
  f.links.push(SpringLink{nodes:[0,1],rest_length:1.0,bending:false});
  f.node_count=2;f}
 #[test] fn stretched_spring_pulls_together(){
  let f=fixture();
  let q=vec![Vec3::ZERO,Vec3::new(2.0,0.0,0.0)];
  let mut force=vec![Vec3::ZERO;2];
  f.add_scaled_elastic_force(1.0,&q,&mut force);
  assert_eq!(force[0],Vec3::new(10.0,0.0,0.0));
  assert_eq!(force[1],Vec3::new(-10.0,0.0,0.0));
  assert_eq!(f.total_elastic_energy(&q),5.0);}
 #[test] fn differential_matches_finite_difference(){
  let f=fixture();
  let q=vec![Vec3::ZERO,Vec3::new(1.4,0.3,0.0)];
  let dx=vec![Vec3::new(0.1,0.0,0.0),Vec3::new(-0.2,0.5,0.1)];
  let mut df=vec![Vec3::ZERO;2];
  f.add_scaled_elastic_force_differential(1.0,&q,&dx,&mut df);
  let eps=1e-7;
  let qp:Vec<Vec3>=q.iter().zip(&dx).map(|(a,b)|*a+*b*eps).collect();
  let qm:Vec<Vec3>=q.iter().zip(&dx).map(|(a,b)|*a-*b*eps).collect();
  let (mut fp,mut fm)=(vec![Vec3::ZERO;2],vec![Vec3::ZERO;2]);
  f.add_scaled_elastic_force(1.0,&qp,&mut fp);
  f.add_scaled_elastic_force(1.0,&qm,&mut fm);
  for i in 0..2{assert!(((fp[i]-fm[i])/(2.0*eps)-df[i]).length()<1e-4);}}
 #[test] fn damping_diagonal_projection(){
  let f=fixture();
  let x=vec![Vec3::ZERO,Vec3::new(0.0,3.0,0.0)];
  let mut diag=vec![Vec3::ZERO;2];
  f.build_damping_force_differential_diagonal(2.0,&x,&mut diag);
  assert_eq!(diag[0],Vec3::new(0.0,1.0,0.0));}
}
