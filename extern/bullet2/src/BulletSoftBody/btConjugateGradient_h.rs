//! Rust port of `extern/bullet2/src/BulletSoftBody/btConjugateGradient.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license; written by Xuchen Han (Northwestern) per upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btConjugateGradient.h";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: Eigen MatrixX template replaced by matrix-free operator closures; preconditioned/projected CG iteration implemented";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CgStatus{Converged,MaxIterations,Breakdown}
#[derive(Clone,Debug)]
pub struct CgResult{pub x:Vec<Scalar>,pub iterations:usize,
 pub residual:Scalar,status:CgStatus}
impl CgResult{pub fn status(&self)->CgStatus{self.status}}
/// btConjugateGradient: preconditioned CG over a matrix-free operator,
/// with optional projection applied to search directions (contact CG).
#[derive(Clone,Debug)]
pub struct ConjugateGradient{pub tolerance:Scalar,pub max_iterations:usize,
 pub use_preconditioner:bool}
impl Default for ConjugateGradient{fn default()->Self{Self{
 tolerance:1e-8,max_iterations:1000,use_preconditioner:true}}}
impl ConjugateGradient{
 pub fn new(tolerance:Scalar,max_iterations:usize)->Self{Self{
  tolerance,max_iterations,use_preconditioner:true}}
 pub fn reinitialize(&mut self,tolerance:Scalar,max_iterations:usize){
  self.tolerance=tolerance;self.max_iterations=max_iterations;}
 /// Solve A x = b. `apply` computes A*v; `precondition` applies M^-1
 /// (identity when None); `project` optionally projects directions.
 pub fn solve<F,G,H>(&self,apply:F,precondition:Option<G>,project:Option<H>,
   b:&[Scalar],x0:&[Scalar])->CgResult
 where F:Fn(&[Scalar])->Vec<Scalar>,G:Fn(&[Scalar])->Vec<Scalar>,
       H:Fn(&mut [Scalar]){
  let n=b.len();let mut x=x0.to_vec();x.resize(n,0.0);
  let ax=apply(&x);
  let mut r:Vec<Scalar>=b.iter().zip(&ax).map(|(bi,ai)|bi-ai).collect();
  if let Some(p)=&project{p(&mut r);}
  let mut z=match &precondition{Some(m)if self.use_preconditioner=>m(&r),
   _=>r.clone()};
  let mut p_dir=z.clone();let mut rz=dot(&r,&z);
  let b_norm=norm(b).max(1e-14);
  if norm(&r)/b_norm<self.tolerance{
   return CgResult{x,iterations:0,residual:norm(&r),status:CgStatus::Converged};}
  for iter in 1..=self.max_iterations{
   let ap=apply(&p_dir);
   let pap=dot(&p_dir,&ap);
   if pap.abs()<1e-18{return CgResult{x,iterations:iter,residual:norm(&r),
     status:CgStatus::Breakdown};}
   let alpha=rz/pap;
   for i in 0..n{x[i]+=alpha*p_dir[i];r[i]-=alpha*ap[i];}
   if let Some(p)=&project{let mut rc=r.clone();p(&mut rc);r=rc;}
   let residual=norm(&r);
   if residual/b_norm<self.tolerance{
    return CgResult{x,iterations:iter,residual,status:CgStatus::Converged};}
   z=match &precondition{Some(m)if self.use_preconditioner=>m(&r),_=>r.clone()};
   let rz_new=dot(&r,&z);let beta=rz_new/rz;rz=rz_new;
   for i in 0..n{p_dir[i]=z[i]+beta*p_dir[i];}
   if let Some(p)=&project{p(&mut p_dir);}}
  CgResult{x,iterations:self.max_iterations,residual:norm(&r),
   status:CgStatus::MaxIterations}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn cg_solves_spd(){let cg=ConjugateGradient::new(1e-10,100);
  let a=vec![vec![4.0,1.0],vec![1.0,3.0]];
  let res=cg.solve(|v|a.iter().map(|r|dot(r,v)).collect::<Vec<_>>(),
   None::<fn(&[Scalar])->Vec<Scalar>>,None::<fn(&mut [Scalar])>,
   &[1.0,2.0],&[0.0,0.0]);
  assert_eq!(res.status(),CgStatus::Converged);
  assert!((res.x[0]-1.0/11.0).abs()<1e-8);}
}
