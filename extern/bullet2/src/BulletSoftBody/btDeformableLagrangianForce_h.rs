//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableLagrangianForce.h` (Blender upstream 7d892b4e).
//! Abstract Lagrangian force over deformable soft bodies (gravity, springs, FEM).
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableLagrangianForce.h";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial: btSoftBody pointer identity/hash-map node indexing and stdout derivative diagnostics omitted; force-type enum, body registry, Ds operators and finite-difference derivative/Hessian checks implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum DeformableLagrangianForceType{
 Gravity=1,MassSpring=2,Corotated=3,NeoHookean=4,LinearElasticity=5,MousePicking=6}
impl DeformableLagrangianForceType{
 pub fn from_code(c:i32)->Option<Self>{Some(match c{1=>Self::Gravity,2=>Self::MassSpring,
  3=>Self::Corotated,4=>Self::NeoHookean,5=>Self::LinearElasticity,6=>Self::MousePicking,_=>return None})}
 pub fn is_elastic(self)->bool{matches!(self,Self::MassSpring|Self::Corotated|Self::NeoHookean|Self::LinearElasticity)}
}
/// Deterministic stand-in for the original rand()-based helper (seeded LCG),
/// so derivative tests are reproducible instead of process-global.
pub fn random_double(state:&mut u64,low:f64,high:f64)->f64{
 *state=state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
 let unit=((*state>>11) as f64)/((1u64<<53) as f64); low+unit*(high-low)}
pub type TvStack=Vec<Vec3>;
/// One registered soft body as seen by a force: identity plus node span.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ForceBody{pub id:u64,pub node_count:usize,pub gravity_factor:Scalar}
/// Shared base state of every Lagrangian force (btDeformableLagrangianForce).
#[derive(Clone,Debug,Default)]
pub struct LagrangianForceBase{
 pub soft_bodies:Vec<ForceBody>,
 /// Global index of each body's first node, rebuilt by `reinitialize`.
 pub node_offsets:Vec<usize>,
 /// Explicit node ordering when the solver supplies one (setIndices).
 pub node_order:Option<Vec<usize>>,
}
impl LagrangianForceBase{
 pub fn new()->Self{Self::default()}
 pub fn add_soft_body(&mut self,body:ForceBody){
  if !self.soft_bodies.iter().any(|b|b.id==body.id){self.soft_bodies.push(body);self.reinitialize(true);}}
 pub fn remove_soft_body(&mut self,id:u64){
  self.soft_bodies.retain(|b|b.id!=id);self.reinitialize(true);}
 pub fn reinitialize(&mut self,node_updated:bool){
  if !node_updated&&self.node_offsets.len()==self.soft_bodies.len(){return;}
  self.node_offsets.clear();let mut acc=0;
  for b in &self.soft_bodies{self.node_offsets.push(acc);acc+=b.node_count;}}
 pub fn num_nodes(&self)->usize{self.soft_bodies.iter().map(|b|b.node_count).sum()}
 pub fn set_indices(&mut self,order:Vec<usize>){self.node_order=Some(order);}
 /// Global index of local node `local` of body slot `slot`.
 pub fn global_index(&self,slot:usize,local:usize)->Option<usize>{
  let base=*self.node_offsets.get(slot)?;
  if local>=self.soft_bodies[slot].node_count{return None;}
  Some(match &self.node_order{Some(o)=>*o.get(base+local)?,None=>base+local})}
}
/// Ds: columns are edge vectors of a tetrahedron under displacement `dx`.
pub fn ds(id:[usize;4],dx:&[Vec3])->Mat3{
 Mat3::from_columns(dx[id[1]]-dx[id[0]],dx[id[2]]-dx[id[0]],dx[id[3]]-dx[id[0]])}
pub fn ds_from_velocity(v:[Vec3;4])->Mat3{
 Mat3::from_columns(v[1]-v[0],v[2]-v[0],v[3]-v[0])}
/// The interface every concrete force implements. `force`/`df` accumulate.
pub trait DeformableLagrangianForce{
 fn force_type(&self)->DeformableLagrangianForceType;
 fn base(&self)->&LagrangianForceBase;
 fn add_scaled_forces(&self,scale:Scalar,force:&mut TvStack);
 fn add_scaled_explicit_force(&self,scale:Scalar,force:&mut TvStack);
 fn add_scaled_damping_force(&self,scale:Scalar,force:&mut TvStack);
 fn add_scaled_elastic_force_differential(&self,scale:Scalar,dx:&TvStack,df:&mut TvStack);
 fn add_scaled_damping_force_differential(&self,scale:Scalar,dv:&TvStack,df:&mut TvStack);
 fn build_damping_force_differential_diagonal(&self,scale:Scalar,diag_a:&mut TvStack);
 fn add_scaled_hessian(&self,_scale:Scalar){}
 fn total_elastic_energy(&self,_dt:Scalar)->f64{0.0}
 fn total_damping_energy(&self,_dt:Scalar)->f64{0.0}
 fn total_energy(&self,dt:Scalar)->f64{self.total_elastic_energy(dt)+self.total_damping_energy(dt)}
}
/// Result of a finite-difference check (original printed ratios to stdout).
#[derive(Clone,Debug)]
pub struct DerivativeCheck{pub errors:Vec<f64>,pub ratios:Vec<f64>}
impl DerivativeCheck{
 pub fn converged(&self)->bool{self.ratios.iter().all(|r|*r>10.0)}
}
/// Central-difference check that `force` is the negative gradient of `energy`
/// along a random direction, halving epsilon each round (testDerivative).
pub fn test_derivative<F,E>(n:usize,force:F,energy:E,seed:u64)->DerivativeCheck
 where F:Fn(&[Vec3])->TvStack,E:Fn(&[Vec3])->f64{
 let mut rng=seed;let mut x=vec![Vec3::ZERO;n];let mut dir=vec![Vec3::ZERO;n];
 for i in 0..n{x[i]=Vec3::new(random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0));
  dir[i]=Vec3::new(random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0));}
 let f=force(&x);let dphi:f64=f.iter().zip(&dir).map(|(a,b)|-a.dot(*b)).sum();
 let mut errors=Vec::new();let mut eps=1e-2;
 for _ in 0..6{
  let xp:Vec<Vec3>=x.iter().zip(&dir).map(|(a,b)|*a+*b*eps).collect();
  let xm:Vec<Vec3>=x.iter().zip(&dir).map(|(a,b)|*a-*b*eps).collect();
  errors.push((energy(&xp)-energy(&xm)-2.0*eps*dphi).abs());eps*=0.5;}
 let ratios=errors.windows(2).filter(|w|w[1]>0.0).map(|w|w[0]/w[1]).collect();
 DerivativeCheck{errors,ratios}}
/// Central-difference check that `differential` matches force differences
/// (testHessian): error should shrink quadratically as epsilon halves.
pub fn test_hessian<F,D>(n:usize,force:F,differential:D,seed:u64)->DerivativeCheck
 where F:Fn(&[Vec3])->TvStack,D:Fn(&[Vec3],&[Vec3])->TvStack{
 let mut rng=seed;let mut x=vec![Vec3::ZERO;n];let mut dir=vec![Vec3::ZERO;n];
 for i in 0..n{x[i]=Vec3::new(random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0));
  dir[i]=Vec3::new(random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0),random_double(&mut rng,-1.0,1.0));}
 let df=differential(&x,&dir);let mut errors=Vec::new();let mut eps=1e-2;
 for _ in 0..6{
  let xp:Vec<Vec3>=x.iter().zip(&dir).map(|(a,b)|*a+*b*eps).collect();
  let xm:Vec<Vec3>=x.iter().zip(&dir).map(|(a,b)|*a-*b*eps).collect();
  let (fp,fm)=(force(&xp),force(&xm));
  let err:f64=(0..n).map(|i|((fp[i]-fm[i])/(2.0*eps)-df[i]).length2()).sum::<f64>().sqrt();
  errors.push(err);eps*=0.5;}
 let ratios=errors.windows(2).filter(|w|w[1]>0.0).map(|w|w[0]/w[1]).collect();
 DerivativeCheck{errors,ratios}}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn registry_offsets(){
  let mut b=LagrangianForceBase::new();
  b.add_soft_body(ForceBody{id:1,node_count:4,gravity_factor:1.0});
  b.add_soft_body(ForceBody{id:2,node_count:3,gravity_factor:0.5});
  b.add_soft_body(ForceBody{id:1,node_count:9,gravity_factor:1.0});
  assert_eq!(b.num_nodes(),7);assert_eq!(b.global_index(1,2),Some(6));
  assert_eq!(b.global_index(1,3),None);
  b.remove_soft_body(1);assert_eq!(b.num_nodes(),3);}
 #[test] fn ds_columns_are_edges(){
  let dx=vec![Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,2.0,0.0),Vec3::new(0.0,0.0,3.0)];
  let m=ds([0,1,2,3],&dx);assert_eq!(m.determinant(),6.0);}
 #[test] fn spring_derivative_converges(){
  // Energy 0.5*k*|x|^2, force -k*x: central difference is near-exact.
  let check=test_derivative(2,|x|vec![x[0]*-3.0,x[1]*-3.0],
   |x|1.5*(x[0].length2()+x[1].length2()),42);
  assert!(check.errors.iter().all(|e|*e<1e-6));}
 #[test] fn type_codes(){assert_eq!(DeformableLagrangianForceType::from_code(4),
  Some(DeformableLagrangianForceType::NeoHookean));}
}
