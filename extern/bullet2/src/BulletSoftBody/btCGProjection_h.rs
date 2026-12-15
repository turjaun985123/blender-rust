//! Rust port of `extern/bullet2/src/BulletSoftBody/btCGProjection.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license; written by Xuchen Han (Northwestern) per upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btCGProjection.h";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: Eigen sparse matrix (MatrixX) storage replaced by sparse row list; contact constraint type, append/replace/reinitialize/setIndices and null-space projection implemented";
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftNode{pub x:Vec3,pub q:Vec3,pub v:Vec3,pub f:Vec3,
 pub inv_mass:Scalar,pub pinned:bool}
impl SoftNode{pub fn new(x:Vec3,mass:Scalar)->Self{Self{x,q:x,v:Vec3::ZERO,
 f:Vec3::ZERO,inv_mass:if mass>0.0{1.0/mass}else{0.0},pinned:mass<=0.0}}
 pub fn mass(&self)->Scalar{if self.inv_mass>0.0{1.0/self.inv_mass}else{0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftLink{pub a:usize,pub b:usize,pub rest:Scalar,pub stiffness:Scalar}
#[derive(Clone,Debug,Default)]
pub struct SoftBodyState{pub nodes:Vec<SoftNode>,pub links:Vec<SoftLink>,
 pub gravity:Vec3,pub damping:Scalar,pub id:u64}
impl SoftBodyState{
 pub fn new(id:u64)->Self{Self{nodes:Vec::new(),links:Vec::new(),
  gravity:Vec3::new(0.0,-9.81,0.0),damping:0.0,id}}
 pub fn add_node(&mut self,x:Vec3,mass:Scalar)->usize{
  self.nodes.push(SoftNode::new(x,mass));self.nodes.len()-1}
 pub fn add_link(&mut self,a:usize,b:usize,stiffness:Scalar)->Option<usize>{
  if a>=self.nodes.len()||b>=self.nodes.len(){return None;}
  let rest=(self.nodes[a].x-self.nodes[b].x).length();
  self.links.push(SoftLink{a,b,rest,stiffness});Some(self.links.len()-1)}
 pub fn total_mass(&self)->Scalar{self.nodes.iter().map(|n|n.mass()).sum()}
 pub fn center_of_mass(&self)->Vec3{let mut c=Vec3::ZERO;let mut m=0.0;
  for n in &self.nodes{c+=n.x*n.mass();m+=n.mass();}
  if m>0.0{c*(1.0/m)}else{Vec3::ZERO}}
 pub fn kinetic_energy(&self)->Scalar{self.nodes.iter()
  .map(|n|0.5*n.mass()*n.v.length2()).sum()}
 pub fn bounds(&self)->(Vec3,Vec3){let mut lo=Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY);
  let mut hi=-lo;for n in &self.nodes{
   lo=Vec3::new(lo.x.min(n.x.x),lo.y.min(n.x.y),lo.z.min(n.x.z));
   hi=Vec3::new(hi.x.max(n.x.x),hi.y.max(n.x.y),hi.z.max(n.x.z));}
  if self.nodes.is_empty(){(Vec3::ZERO,Vec3::ZERO)}else{(lo,hi)}}
}
pub fn flatten_positions(bodies:&[SoftBodyState])->Vec<Scalar>{
 let mut out=Vec::new();for b in bodies{for n in &b.nodes{
  out.extend_from_slice(&[n.x.x,n.x.y,n.x.z]);}}out}
pub fn flatten_velocities(bodies:&[SoftBodyState])->Vec<Scalar>{
 let mut out=Vec::new();for b in bodies{for n in &b.nodes{
  out.extend_from_slice(&[n.v.x,n.v.y,n.v.z]);}}out}
pub fn unflatten_positions(bodies:&mut [SoftBodyState],data:&[Scalar]){
 let mut i=0;for b in bodies{for n in &mut b.nodes{
  if i+2<data.len(){n.x=Vec3::new(data[i],data[i+1],data[i+2]);}i+=3;}}}
pub fn dot(a:&[Scalar],b:&[Scalar])->Scalar{a.iter().zip(b).map(|(x,y)|x*y).sum()}
pub fn norm(a:&[Scalar])->Scalar{dot(a,a).sqrt()}

/// One deformable contact constraint row: normal direction at a node,
/// with friction directions and Lagrange multiplier state.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DeformableContactConstraint{
 pub node:usize,pub normal:Vec3,pub tangent:Vec3,pub bitangent:Vec3,
 pub penetration:Scalar,pub friction:Scalar,pub lambda:Scalar,
 pub lambda_tangent:Scalar,pub lambda_bitangent:Scalar,pub rigid_id:Option<u64>}
impl DeformableContactConstraint{
 pub fn new(node:usize,normal:Vec3,penetration:Scalar,friction:Scalar)->Self{
  let n=normal.normalized();
  let t=if n.x.abs()<0.9{Vec3::axis(0)}else{Vec3::axis(1)};
  let tangent=(t-n*n.dot(t)).normalized();
  Self{node,normal:n,tangent,bitangent:n.cross(tangent),penetration,
   friction,lambda:0.0,lambda_tangent:0.0,lambda_bitangent:0.0,rigid_id:None}}
}
/// btCGProjection: projection operator P applied inside CG so iterates
/// stay in the null space of active contact constraints. Rows are stored
/// sparsely as (global dof, coefficient) triples per constraint.
#[derive(Clone,Debug,Default)]
pub struct CgProjection{
 pub constraints:Vec<DeformableContactConstraint>,
 pub indices:Vec<usize>,pub num_dofs:usize,pub enabled:bool}
impl CgProjection{
 pub fn new(num_dofs:usize)->Self{Self{constraints:Vec::new(),
  indices:Vec::new(),num_dofs,enabled:true}}
 pub fn append(&mut self,c:DeformableContactConstraint)->usize{
  self.constraints.push(c);self.set_indices();self.constraints.len()-1}
 pub fn replace(&mut self,idx:usize,c:DeformableContactConstraint)->bool{
  if idx>=self.constraints.len(){return false;}
  self.constraints[idx]=c;self.set_indices();true}
 pub fn reinitialize(&mut self,num_dofs:usize){
  self.constraints.clear();self.indices.clear();self.num_dofs=num_dofs;}
 /// Global dof indices touched by constraints (setIndices).
 pub fn set_indices(&mut self){self.indices.clear();
  for c in &self.constraints{for k in 0..3{
   let dof=c.node*3+k;if !self.indices.contains(&dof){self.indices.push(dof);}}}
  self.indices.sort_unstable();}
 fn row(&self,c:&DeformableContactConstraint)->[(usize,Scalar);3]{
  [(c.node*3,c.normal.x),(c.node*3+1,c.normal.y),(c.node*3+2,c.normal.z)]}
 /// Project vector x: remove normal components at constrained nodes
 /// (x <- x - J^T (J J^T)^-1 J x, diagonal approximation per constraint,
 /// exact when constraints touch distinct nodes).
 pub fn project(&self,x:&mut [Scalar]){
  if !self.enabled{return;}
  for c in &self.constraints{
   let row=self.row(c);
   let mut jx=0.0;let mut jj=0.0;
   for &(dof,coef) in &row{if dof<x.len(){jx+=coef*x[dof];jj+=coef*coef;}}
   if jj<1e-14{continue;}
   let scale=jx/jj;
   for &(dof,coef) in &row{if dof<x.len(){x[dof]-=coef*scale;}}}}
 /// Residual of constraint satisfaction J x for each constraint.
 pub fn constraint_residuals(&self,x:&[Scalar])->Vec<Scalar>{
  self.constraints.iter().map(|c|self.row(c).iter()
   .map(|&(dof,coef)|coef*x.get(dof).copied().unwrap_or(0.0)).sum()).collect()}
 pub fn is_projected(&self,x:&[Scalar],tol:Scalar)->bool{
  self.constraint_residuals(x).iter().all(|r|r.abs()<=tol)}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn projection_removes_normal(){let mut p=CgProjection::new(3);
  p.append(DeformableContactConstraint::new(0,Vec3::axis(1),0.1,0.5));
  let mut x=vec![1.0,2.0,3.0];p.project(&mut x);
  assert!(x[1].abs()<1e-12&&x[0]==1.0&&x[2]==3.0);
  assert!(p.is_projected(&x,1e-12));}
 #[test]fn replace_and_reinit(){let mut p=CgProjection::new(6);
  let i=p.append(DeformableContactConstraint::new(0,Vec3::axis(0),0.0,0.0));
  assert!(p.replace(i,DeformableContactConstraint::new(1,Vec3::axis(2),0.0,0.0)));
  assert_eq!(p.indices,vec![3,4,5]);p.reinitialize(3);
  assert!(p.constraints.is_empty());}
}
