//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableContactProjection.h` (Blender upstream 7d892b4e).
//! Contact projection: Lagrange-multiplier rows enforcing contact constraints in the CG solve.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableContactProjection.h";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written-partial: per-type constraint arrays (static/node-rigid/face-rigid/face-node/anchor) unified into Lagrange rows; projection state, counts and strain-limiting flag implemented (algorithms in the .cpp port)";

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

/// Lagrange-multiplier row for one contact constraint: up to 3 nodes,
/// up to 3 constraint directions (normal + tangents when static).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LagrangeMultiplier{
 pub num_constraints:usize,pub num_nodes:usize,
 pub weights:[Scalar;3],pub dirs:[Vec3;3],pub indices:[usize;3],
 pub binding:bool,pub is_static:bool,pub friction:Scalar}
impl Default for LagrangeMultiplier{
 fn default()->Self{Self{num_constraints:0,num_nodes:0,weights:[0.0;3],
  dirs:[Vec3::ZERO;3],indices:[0;3],binding:false,is_static:false,friction:0.0}}}
impl LagrangeMultiplier{
 pub fn node_row(node:usize,normal:Vec3,binding:bool,is_static:bool,friction:Scalar)->Self{
  let n=normal.normalized();
  let t1=if n.x.abs()<0.9{Vec3::new(1.0,0.0,0.0).cross(n).normalized()}
   else{Vec3::new(0.0,1.0,0.0).cross(n).normalized()};
  Self{num_constraints:if is_static{3}else{1},num_nodes:1,
   weights:[1.0,0.0,0.0],dirs:[n,t1,n.cross(t1)],indices:[node,0,0],
   binding,is_static,friction}}
 pub fn face_row(face:[usize;3],bary:Vec3,normal:Vec3,binding:bool,
   is_static:bool,friction:Scalar)->Self{
  let mut r=Self::node_row(face[0],normal,binding,is_static,friction);
  r.num_nodes=3;r.indices=face;
  r.weights=[bary.x,bary.y,bary.z];r}
 /// Weighted velocity/position of the constrained point.
 pub fn gather(&self,x:&[Vec3])->Vec3{
  let mut acc=Vec3::ZERO;
  for i in 0..self.num_nodes.min(3){acc+=x[self.indices[i]]*self.weights[i];}
  acc}
 pub fn weight_norm2(&self)->Scalar{
  (0..self.num_nodes.min(3)).map(|i|self.weights[i]*self.weights[i]).sum()}
}

/// Constraint group tallies mirroring the original per-type arrays.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ConstraintCounts{
 pub static_constraints:usize,pub node_rigid:usize,pub face_rigid:usize,
 pub deformable:usize,pub node_anchor:usize}
impl ConstraintCounts{
 pub fn total(&self)->usize{self.static_constraints+self.node_rigid
  +self.face_rigid+self.deformable+self.node_anchor}
}
#[derive(Clone,Debug,Default)]
pub struct DeformableContactProjection{
 pub soft_body_count:usize,
 pub lagrange_multipliers:Vec<LagrangeMultiplier>,
 /// Reduced projection vectors, one per constraint direction.
 pub projections:Vec<Vec3>,
 pub counts:ConstraintCounts,
 pub use_strain_limiting:bool}
impl DeformableContactProjection{
 pub fn new(soft_body_count:usize)->Self{
  Self{soft_body_count,..Self::default()}}
 pub fn num_constraints(&self)->usize{self.lagrange_multipliers.len()}
 pub fn binding_count(&self)->usize{
  self.lagrange_multipliers.iter().filter(|r|r.binding).count()}
 pub fn static_count(&self)->usize{
  self.lagrange_multipliers.iter().filter(|r|r.is_static).count()}
 pub fn clear(&mut self){
  self.lagrange_multipliers.clear();self.projections.clear();
  self.counts=ConstraintCounts::default();}
 pub fn reinitialize(&mut self,node_updated:bool){
  if node_updated{self.clear();}}
 /// setProjection: reduced vectors are the constraint directions of
 /// binding rows (normal only when sliding, +tangents when static).
 pub fn set_projection(&mut self){
  self.projections.clear();
  for row in &self.lagrange_multipliers{
   if !row.binding{continue;}
   for d in 0..row.num_constraints.min(3){
    self.projections.push(row.dirs[d]);}}}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn rows_and_projection(){
  let mut p=DeformableContactProjection::new(2);
  p.lagrange_multipliers.push(LagrangeMultiplier::node_row(
   0,Vec3::new(0.0,1.0,0.0),true,true,0.5));
  p.lagrange_multipliers.push(LagrangeMultiplier::face_row(
   [1,2,3],Vec3::new(0.5,0.25,0.25),Vec3::new(0.0,1.0,0.0),true,false,0.5));
  p.lagrange_multipliers.push(LagrangeMultiplier::node_row(
   4,Vec3::new(0.0,1.0,0.0),false,false,0.5));
  assert_eq!(p.binding_count(),2);assert_eq!(p.static_count(),1);
  p.set_projection();
  assert_eq!(p.projections.len(),4); // 3 static dirs + 1 normal
  let x=vec![Vec3::ZERO,Vec3::new(2.0,0.0,0.0),Vec3::ZERO,Vec3::ZERO];
  assert_eq!(p.lagrange_multipliers[1].gather(&x),Vec3::new(1.0,0.0,0.0));
  p.reinitialize(true);assert_eq!(p.num_constraints(),0);}
 #[test] fn counts_total(){
  let c=ConstraintCounts{static_constraints:1,node_rigid:2,face_rigid:3,
   deformable:4,node_anchor:5};
  assert_eq!(c.total(),15);}
}
