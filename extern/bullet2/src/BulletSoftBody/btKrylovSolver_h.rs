//! Rust port of `extern/bullet2/src/BulletSoftBody/btKrylovSolver.h` (Blender upstream 7d892b4e).
//! Krylov subspace solver base over stacks of Vec3 (TVStack).
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btKrylovSolver.h";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: MatrixX template parameter replaced by operator closure/trait; TVStack algebra, tolerance handling and a conjugate-gradient Krylov solver implemented";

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

pub type TvStack=Vec<Vec3>;
pub fn sub(a:&TvStack,b:&TvStack)->TvStack{a.iter().zip(b).map(|(x,y)|*x-*y).collect()}
pub fn squared_norm(a:&TvStack)->Scalar{a.iter().map(|v|v.length2()).sum()}
pub fn norm(a:&TvStack)->Scalar{squared_norm(a).sqrt()}
pub fn dot(a:&TvStack,b:&TvStack)->Scalar{a.iter().zip(b).map(|(x,y)|x.dot(*y)).sum()}
pub fn mult_and_add_to(s:Scalar,a:&TvStack,result:&mut TvStack){
 for (r,v) in result.iter_mut().zip(a){*r+=*v*s;}}
pub fn mult_and_add(s:Scalar,a:&TvStack,b:&TvStack)->TvStack{
 a.iter().zip(b).map(|(x,y)|*x*s+*y).collect()}
pub fn scale_stack(s:Scalar,a:&TvStack)->TvStack{a.iter().map(|v|*v*s).collect()}
/// Linear operator A applied to a stack (the MatrixX template argument).
pub trait KrylovOperator{fn apply(&self,x:&TvStack,out:&mut TvStack);}
impl<F:Fn(&TvStack,&mut TvStack)> KrylovOperator for F{
 fn apply(&self,x:&TvStack,out:&mut TvStack){self(x,out)}}
/// btKrylovSolver: iteration cap + tolerance shared by CG/CR variants.
#[derive(Clone,Copy,Debug)]
pub struct KrylovSolver{pub max_iterations:usize,pub tolerance:Scalar}
impl Default for KrylovSolver{
 fn default()->Self{Self{max_iterations:100,tolerance:1e-6}}}
impl KrylovSolver{
 pub fn new(max_iterations:usize,tolerance:Scalar)->Self{Self{max_iterations,tolerance}}
 pub fn set_tolerance(&mut self,tolerance:Scalar){self.tolerance=tolerance;}
 /// Relative residual ||b-Ax||/||b|| (absolute when b is zero).
 pub fn relative_residual(&self,op:&dyn KrylovOperator,x:&TvStack,b:&TvStack)->Scalar{
  let mut ax=vec![Vec3::ZERO;x.len()];op.apply(x,&mut ax);
  let r=norm(&sub(b,&ax));let nb=norm(b);
  if nb>0.0{r/nb}else{r}}
 pub fn converged(&self,op:&dyn KrylovOperator,x:&TvStack,b:&TvStack)->bool{
  self.relative_residual(op,x,b)<=self.tolerance}
 /// Conjugate gradient on the stack space; returns iterations used.
 /// `precondition` optionally applies M^-1 to the residual (identity if
 /// None). Stops early on non-positive curvature (indefinite operator).
 pub fn solve_conjugate_gradient(&self,op:&dyn KrylovOperator,
   precondition:Option<&dyn Fn(&TvStack,&mut TvStack)>,
   x:&mut TvStack,b:&TvStack)->usize{
  let n=b.len();
  if x.len()!=n{*x=vec![Vec3::ZERO;n];}
  let mut ax=vec![Vec3::ZERO;n];op.apply(x,&mut ax);
  let mut r=sub(b,&ax);
  let b_norm=norm(b).max(1e-30);
  if norm(&r)<=self.tolerance*b_norm{return 0;}
  let apply_pc=|r:&TvStack|->TvStack{match precondition{
   Some(pc)=>{let mut z=vec![Vec3::ZERO;n];pc(r,&mut z);z},
   None=>r.clone()}};
  let mut z=apply_pc(&r);
  let mut p=z.clone();
  let mut rz=dot(&r,&z);
  for it in 1..=self.max_iterations{
   let mut ap=vec![Vec3::ZERO;n];op.apply(&p,&mut ap);
   let pap=dot(&p,&ap);
   if pap<=0.0{return it;}
   let alpha=rz/pap;
   mult_and_add_to(alpha,&p,x);
   mult_and_add_to(-alpha,&ap,&mut r);
   if norm(&r)<=self.tolerance*b_norm{return it;}
   z=apply_pc(&r);
   let rz_new=dot(&r,&z);
   let beta=rz_new/rz;rz=rz_new;
   for i in 0..n{p[i]=z[i]+p[i]*beta;}}
  self.max_iterations}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn stack_algebra(){
  let a=vec![Vec3::new(1.0,2.0,3.0),Vec3::new(0.0,1.0,0.0)];
  let b=vec![Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)];
  assert_eq!(dot(&a,&b),2.0);
  assert_eq!(sub(&a,&b)[0],Vec3::new(0.0,2.0,3.0));
  assert_eq!(mult_and_add(2.0,&b,&a)[0],Vec3::new(3.0,2.0,3.0));
  assert!((norm(&b)-2.0f64.sqrt()).abs()<1e-12);}
 #[test] fn cg_solves_diagonal_system(){
  // A = diag(2,3,4) per component block; b chosen so x is known.
  let op=|x:&TvStack,out:&mut TvStack|{
   for (o,v) in out.iter_mut().zip(x){
    *o=Vec3::new(2.0*v.x,3.0*v.y,4.0*v.z);}};
  let b=vec![Vec3::new(2.0,6.0,12.0),Vec3::new(4.0,3.0,4.0)];
  let solver=KrylovSolver::new(50,1e-12);
  let mut x=vec![Vec3::ZERO;2];
  let iters=solver.solve_conjugate_gradient(&op,None,&mut x,&b);
  assert!(iters<=6);
  assert!((x[0]-Vec3::new(1.0,2.0,3.0)).length()<1e-9);
  assert!(solver.converged(&op,&x,&b));}
 #[test] fn cg_with_preconditioner(){
  let op=|x:&TvStack,out:&mut TvStack|{
   for (o,v) in out.iter_mut().zip(x){*o=*v*100.0;}};
  let pc=|r:&TvStack,z:&mut TvStack|{
   for (o,v) in z.iter_mut().zip(r){*o=*v*0.01;}};
  let b=vec![Vec3::new(100.0,0.0,0.0)];
  let mut x=vec![Vec3::ZERO;1];
  let iters=KrylovSolver::default()
   .solve_conjugate_gradient(&op,Some(&pc),&mut x,&b);
  assert_eq!(iters,1);assert!((x[0].x-1.0).abs()<1e-12);}
}
