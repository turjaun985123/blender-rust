//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMousePickingForce.h` (Blender upstream 7d892b4e).
//! Mouse picking: zero-rest-length springs from a face's nodes to the cursor.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMousePickingForce.h";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: btSoftBody::Face pointer replaced by face node indices/weights; spring-to-mouse elastic/damping forces, differentials and energies implemented";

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

#[derive(Clone,Debug)]
pub struct DeformableMousePickingForce{
 pub elastic_stiffness:Scalar,pub damping_stiffness:Scalar,
 /// Face node indices the picking springs attach to.
 pub face_nodes:[usize;3],
 pub mouse_pos:Vec3,pub max_force:Scalar}
impl DeformableMousePickingForce{
 pub fn new(k:Scalar,d:Scalar,face_nodes:[usize;3],mouse_pos:Vec3,max_force:Scalar)->Self{
  Self{elastic_stiffness:k,damping_stiffness:d,face_nodes,mouse_pos,max_force}}
 pub fn with_default_max_force(k:Scalar,d:Scalar,face_nodes:[usize;3],mouse_pos:Vec3)->Self{
  Self::new(k,d,face_nodes,mouse_pos,0.3)}
 pub fn force_type_code(&self)->i32{6} // BT_MOUSE_PICKING_FORCE
 pub fn set_mouse_pos(&mut self,p:Vec3){self.mouse_pos=p;}
 fn clamp_force(&self,f:Vec3)->Vec3{
  let l=f.length();
  if self.max_force>0.0&&l>self.max_force{f*(self.max_force/l)}else{f}}
 /// Elastic: each face node springs toward the mouse (rest length 0),
 /// force clamped to max_force as in the picking interaction.
 pub fn add_scaled_elastic_force(&self,scale:Scalar,q:&[Vec3],force:&mut [Vec3]){
  for &id in &self.face_nodes{
   let f=(self.mouse_pos-q[id])*(scale*self.elastic_stiffness);
   force[id]+=self.clamp_force(f);}}
 /// Damping opposes node velocity, projected when moving away/toward.
 pub fn add_scaled_damping_force(&self,scale:Scalar,x:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  for &id in &self.face_nodes{
   let dir=(x[id]-self.mouse_pos).normalized();
   let f=dir*(-scale*self.damping_stiffness*v[id].dot(dir));
   force[id]+=f;}}
 pub fn add_scaled_forces(&self,scale:Scalar,x:&[Vec3],q:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_elastic_force(scale,q,force);
  self.add_scaled_damping_force(scale,x,v,force);}
 pub fn add_scaled_explicit_force(&self,scale:Scalar,x:&[Vec3],q:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_forces(scale,x,q,v,force);}
 /// Differential of the (unclamped) spring: -k dx at each face node;
 /// with rest length 0 the geometric stiffness term vanishes.
 pub fn add_scaled_elastic_force_differential(&self,scale:Scalar,_q:&[Vec3],dx:&[Vec3],df:&mut [Vec3]){
  for &id in &self.face_nodes{df[id]-=dx[id]*(scale*self.elastic_stiffness);}}
 pub fn add_scaled_damping_force_differential(&self,scale:Scalar,x:&[Vec3],dv:&[Vec3],df:&mut [Vec3]){
  let k=self.damping_stiffness*scale;
  for &id in &self.face_nodes{
   let dir=(x[id]-self.mouse_pos).normalized();
   df[id]-=dir*(k*dv[id].dot(dir));}}
 pub fn build_damping_force_differential_diagonal(&self,_s:Scalar,_d:&mut [Vec3]){}
 pub fn total_elastic_energy(&self,q:&[Vec3])->f64{
  self.face_nodes.iter().map(|&id|
   0.5*self.elastic_stiffness*(q[id]-self.mouse_pos).length2()).sum()}
 pub fn total_damping_energy(&self,x:&[Vec3],v:&[Vec3])->f64{
  self.face_nodes.iter().map(|&id|{
   let dir=(x[id]-self.mouse_pos).normalized();
   0.5*self.damping_stiffness*v[id].dot(dir).powi(2)}).sum()}
 /// Grab point (face centroid) and its distance to the cursor.
 pub fn grab_point(&self,x:&[Vec3])->Vec3{
  (x[self.face_nodes[0]]+x[self.face_nodes[1]]+x[self.face_nodes[2]])*(1.0/3.0)}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn springs_pull_toward_mouse_with_clamp(){
  let f=DeformableMousePickingForce::new(10.0,0.1,[0,1,2],Vec3::new(1.0,0.0,0.0),0.3);
  let q=vec![Vec3::ZERO,Vec3::ZERO,Vec3::ZERO];
  let mut force=vec![Vec3::ZERO;3];
  f.add_scaled_elastic_force(1.0,&q,&mut force);
  assert!((force[0].length()-0.3).abs()<1e-12);
  assert!(force[0].x>0.0);
  assert_eq!(f.total_elastic_energy(&q),15.0);}
 #[test] fn unclamped_when_max_force_zero(){
  let mut f=DeformableMousePickingForce::with_default_max_force(
   2.0,0.0,[0,1,2],Vec3::new(0.0,1.0,0.0));
  f.max_force=0.0;
  let q=vec![Vec3::ZERO;3];let mut force=vec![Vec3::ZERO;3];
  f.add_scaled_elastic_force(1.0,&q,&mut force);
  assert_eq!(force[1],Vec3::new(0.0,2.0,0.0));
  f.set_mouse_pos(Vec3::ZERO);
  assert_eq!(f.grab_point(&q),Vec3::ZERO);}
}
