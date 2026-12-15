//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableContactProjection.cpp` (Blender upstream 7d892b4e).
//! Projection algorithms: build rows, project positions, iterate velocity constraints, friction.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableContactProjection.cpp";
pub const ORIGINAL_LINES: u32 = 639;
pub const STATUS: &str = "written-partial: btSoftBody contact-list traversal and strain-limiting projection detail omitted; constraint setup from contact records, position projection, velocity update, split impulse, dynamic friction and constraint checking implemented";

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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ProjectionInfo{pub time_step:Scalar,pub erp:Scalar,pub cfm:Scalar}
impl Default for ProjectionInfo{
 fn default()->Self{Self{time_step:1.0/60.0,erp:0.2,cfm:0.0}}}
/// A detected contact handed to setConstraints.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ContactRecord{
 Static{node:usize},
 NodeRigid{node:usize,normal:Vec3,binding:bool,is_static:bool,friction:Scalar,penetration:Scalar},
 FaceRigid{face:[usize;3],bary:Vec3,normal:Vec3,binding:bool,is_static:bool,friction:Scalar,penetration:Scalar},
 FaceNode{node:usize,face:[usize;3],bary:Vec3,normal:Vec3,friction:Scalar,penetration:Scalar},
 Anchor{node:usize,normal:Vec3}}
#[derive(Clone,Debug,Default)]
pub struct ContactProjection{
 pub rows:Vec<LagrangeMultiplier>,
 pub penetrations:Vec<Scalar>,
 pub use_strain_limiting:bool}
impl ContactProjection{
 pub fn new()->Self{Self::default()}
 /// setConstraints + setLagrangeMultiplier: one row per contact;
 /// anchors/static nodes bind in all directions.
 pub fn set_constraints(&mut self,contacts:&[ContactRecord]){
  self.rows.clear();self.penetrations.clear();
  for c in contacts{
   match *c{
    ContactRecord::Static{node}=>{
     self.rows.push(LagrangeMultiplier::node_row(
      node,Vec3::new(0.0,1.0,0.0),true,true,0.0));
     self.penetrations.push(0.0);}
    ContactRecord::NodeRigid{node,normal,binding,is_static,friction,penetration}=>{
     self.rows.push(LagrangeMultiplier::node_row(node,normal,binding,is_static,friction));
     self.penetrations.push(penetration);}
    ContactRecord::FaceRigid{face,bary,normal,binding,is_static,friction,penetration}=>{
     self.rows.push(LagrangeMultiplier::face_row(face,bary,normal,binding,is_static,friction));
     self.penetrations.push(penetration);}
    ContactRecord::FaceNode{node,face:_,bary:_,normal,friction,penetration}=>{
     self.rows.push(LagrangeMultiplier::node_row(node,normal,true,false,friction));
     self.penetrations.push(penetration);}
    ContactRecord::Anchor{node,normal}=>{
     self.rows.push(LagrangeMultiplier::node_row(node,normal,true,true,0.0));
     self.penetrations.push(0.0);}}}}
 pub fn reinitialize(&mut self,node_updated:bool){
  if node_updated{self.rows.clear();self.penetrations.clear();}}
 /// project: remove constrained components of the position stack so
 /// weighted point displacement along each direction vanishes.
 pub fn project(&self,x:&mut [Vec3]){
  for row in &self.rows{
   if !row.binding{continue;}
   let w2=row.weight_norm2();if w2<=0.0{continue;}
   for d in 0..row.num_constraints.min(3){
    let dir=row.dirs[d];
    let violation=row.gather(x).dot(dir);
    let lambda=violation/w2;
    for i in 0..row.num_nodes.min(3){
     x[row.indices[i]]-=dir*(lambda*row.weights[i]);}}}}
 /// update: iterate velocity constraints (Gauss-Seidel), returning the
 /// largest residual squared. Penetration adds an ERP bias velocity.
 pub fn update(&self,v:&mut [Vec3],info:&ProjectionInfo,iterations:usize)->Scalar{
  let mut worst:Scalar=0.0;
  for _ in 0..iterations{
   worst=0.0;
   for (r,row) in self.rows.iter().enumerate(){
    if !row.binding{continue;}
    let w2=row.weight_norm2();if w2<=0.0{continue;}
    for d in 0..row.num_constraints.min(3){
     let dir=row.dirs[d];
     let mut vn=row.gather(v).dot(dir);
     if d==0&&self.penetrations[r]>0.0{
      vn+=self.penetrations[r]*info.erp/info.time_step;}
     worst=worst.max(vn*vn);
     if d==0&&vn>=0.0&&self.penetrations[r]<=0.0{continue;}
     let lambda=vn/w2*(1.0-info.cfm);
     for i in 0..row.num_nodes.min(3){
      v[row.indices[i]]-=dir*(lambda*row.weights[i]);}}}}
  worst}
 /// solveSplitImpulse: positional velocity correction, clamped.
 pub fn solve_split_impulse(&self,v_split:&mut [Vec3],info:&ProjectionInfo,
   max_correction:Scalar)->Scalar{
  let mut worst:Scalar=0.0;
  for (r,row) in self.rows.iter().enumerate(){
   if !row.binding||self.penetrations[r]<=0.0{continue;}
   let w2=row.weight_norm2();if w2<=0.0{continue;}
   let dir=row.dirs[0];
   let target=(self.penetrations[r]*info.erp/info.time_step)
    .min(max_correction/info.time_step);
   let vn=row.gather(v_split).dot(dir);
   let lambda=(vn-target)/w2;
   worst=worst.max((vn-target)*(vn-target));
   for i in 0..row.num_nodes.min(3){
    v_split[row.indices[i]]-=dir*(lambda*row.weights[i]);}}
  worst}
 /// applyDynamicFriction: for sliding (non-static) binding rows, remove
 /// up to mu*|normal force| of tangent force at the constrained nodes.
 pub fn apply_dynamic_friction(&self,f:&mut [Vec3]){
  for row in &self.rows{
   if !row.binding||row.is_static||row.friction<=0.0{continue;}
   let n=row.dirs[0];
   let point_force=row.gather(f);
   let normal_mag=point_force.dot(n).abs();
   let tangent=point_force-n*point_force.dot(n);
   let t_len=tangent.length();
   if t_len<=0.0{continue;}
   let remove=t_len.min(row.friction*normal_mag);
   let delta=tangent.normalized()*remove;
   let w2=row.weight_norm2();if w2<=0.0{continue;}
   for i in 0..row.num_nodes.min(3){
    f[row.indices[i]]-=delta*(row.weights[i]/w2);}}}
 /// checkConstraints: worst violation of binding rows in stack x.
 pub fn check_constraints(&self,x:&[Vec3])->Scalar{
  let mut worst:Scalar=0.0;
  for row in &self.rows{
   if !row.binding{continue;}
   for d in 0..row.num_constraints.min(3){
    worst=worst.max(row.gather(x).dot(row.dirs[d]).abs());}}
  worst}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->ContactProjection{
  let mut p=ContactProjection::new();
  p.set_constraints(&[
   ContactRecord::NodeRigid{node:0,normal:Vec3::new(0.0,1.0,0.0),
    binding:true,is_static:false,friction:0.5,penetration:0.0},
   ContactRecord::Anchor{node:1,normal:Vec3::new(0.0,1.0,0.0)}]);
  p}
 #[test] fn project_removes_normal_displacement(){
  let p=fixture();
  let mut x=vec![Vec3::new(1.0,-2.0,0.0),Vec3::new(3.0,4.0,5.0)];
  p.project(&mut x);
  assert_eq!(x[0],Vec3::new(1.0,0.0,0.0)); // tangent kept
  assert_eq!(x[1],Vec3::ZERO);              // anchor fully projected
  assert!(p.check_constraints(&x)<1e-12);}
 #[test] fn update_stops_inward_velocity(){
  let p=fixture();
  let mut v=vec![Vec3::new(1.0,-2.0,0.0),Vec3::new(1.0,1.0,1.0)];
  let info=ProjectionInfo::default();
  p.update(&mut v,&info,4);
  assert!(v[0].y.abs()<1e-9);assert_eq!(v[0].x,1.0);
  assert_eq!(v[1],Vec3::ZERO);}
 #[test] fn dynamic_friction_caps_tangent_force(){
  let p=fixture();
  // Normal force 10, tangent 10, mu=0.5 -> remove 5 of tangent.
  let mut f=vec![Vec3::new(10.0,10.0,0.0),Vec3::ZERO];
  p.apply_dynamic_friction(&mut f);
  assert_eq!(f[0],Vec3::new(5.0,10.0,0.0));}
 #[test] fn split_impulse_pushes_out(){
  let mut p=ContactProjection::new();
  p.set_constraints(&[ContactRecord::NodeRigid{node:0,
   normal:Vec3::new(0.0,1.0,0.0),binding:true,is_static:false,
   friction:0.5,penetration:0.06}]);
  let mut v=vec![Vec3::ZERO];
  let info=ProjectionInfo::default();
  p.solve_split_impulse(&mut v,&info,1.0);
  assert!(v[0].y>0.0);}
}
