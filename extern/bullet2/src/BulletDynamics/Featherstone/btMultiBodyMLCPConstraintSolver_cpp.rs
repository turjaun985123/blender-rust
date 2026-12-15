//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyMLCPConstraintSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Google Inc.). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyMLCPConstraintSolver.cpp";
pub const ORIGINAL_LINES: u32 = 966;
pub const STATUS: &str = "written-partial: Dantzig/Lemke MLCP backends and cache-friendly pool paths omitted (projected Gauss-Seidel + sequential-impulse fallback implemented); createMLCPFast matrix assembly for rigid and multi-body rows implemented";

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
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Mixed linear complementarity problem: find x with
/// lo <= x <= hi and w = A x + b satisfying complementarity
/// (x at lo => w >= 0, x at hi => w <= 0, else w = 0).
#[derive(Clone,Debug,PartialEq)]
pub struct Mlcp{pub a:Vec<Vec<Scalar>>,pub b:Vec<Scalar>,
 pub lo:Vec<Scalar>,pub hi:Vec<Scalar>,pub x:Vec<Scalar>}
impl Mlcp{
 pub fn new(n:usize)->Self{Self{a:vec![vec![0.0;n];n],b:vec![0.0;n],
  lo:vec![0.0;n],hi:vec![Scalar::INFINITY;n],x:vec![0.0;n]}}
 pub fn size(&self)->usize{self.b.len()}
 pub fn residual(&self)->Vec<Scalar>{
  (0..self.size()).map(|i|self.b[i]
   +self.a[i].iter().zip(self.x.iter()).map(|(a,x)|a*x).sum::<Scalar>()).collect()}
 /// Complementarity violation magnitude (0 = solved).
 pub fn violation(&self)->Scalar{
  let w=self.residual();let mut v=0.0f64;
  for i in 0..self.size(){
   if self.x[i]<=self.lo[i]+1e-12{v=v.max(-w[i]);}
   else if self.x[i]>=self.hi[i]-1e-12{v=v.max(w[i]);}
   else{v=v.max(w[i].abs());}}
  v.max(0.0)}
}
/// btMLCPSolverInterface.
pub trait MlcpSolverInterface{
 fn solve_mlcp(&mut self,mlcp:&mut Mlcp,max_iterations:u32)->bool;
}
/// Projected Gauss-Seidel MLCP solver (btMLCPSolver fallback path).
#[derive(Clone,Copy,Debug,Default)]
pub struct ProjectedGaussSeidel{pub sor:Scalar}
impl MlcpSolverInterface for ProjectedGaussSeidel{
 fn solve_mlcp(&mut self,mlcp:&mut Mlcp,max_iterations:u32)->bool{
  let sor=if self.sor>0.0{self.sor}else{1.0};
  for _ in 0..max_iterations{
   let mut max_change=0.0f64;
   for i in 0..mlcp.size(){
    let diag=mlcp.a[i][i];
    if diag.abs()<1e-14{continue;}
    let mut sum=mlcp.b[i];
    for j in 0..mlcp.size(){if j!=i{sum+=mlcp.a[i][j]*mlcp.x[j];}}
    let target=(-sum/diag).clamp(mlcp.lo[i],mlcp.hi[i]);
    let new=mlcp.x[i]+(target-mlcp.x[i])*sor;
    let new=new.clamp(mlcp.lo[i],mlcp.hi[i]);
    max_change=max_change.max((new-mlcp.x[i]).abs());
    mlcp.x[i]=new;}
   if max_change<1e-12{return true;}}
  mlcp.violation()<1e-6}}

/// One constraint row as Jacobian over generalized coordinates of two bodies.
/// Coordinates are laid out body-major: body k occupies
/// [offset_k, offset_k + dofs_k).
#[derive(Clone,Debug,PartialEq)]
pub struct MlcpRow{pub body_a:usize,pub body_b:usize,
 pub jac_a:Vec<Scalar>,pub jac_b:Vec<Scalar>,
 pub rhs:Scalar,pub lower:Scalar,pub upper:Scalar,pub cfm:Scalar,
 pub friction_index:i32,pub friction:Scalar}
impl MlcpRow{
 pub fn new(body_a:usize,body_b:usize,jac_a:Vec<Scalar>,jac_b:Vec<Scalar>)->Self{
  Self{body_a,body_b,jac_a,jac_b,rhs:0.0,lower:0.0,upper:Scalar::INFINITY,
   cfm:0.0,friction_index:-1,friction:0.0}}
}
/// createMLCPFast: A = J M^-1 J^T (+ cfm on the diagonal), b = -(rhs - J v),
/// bounds from row limits; friction row bounds are set from the normal row's
/// warm-start impulse, as in the original.
pub fn create_mlcp_fast(rows:&[MlcpRow],inv_mass:&[Vec<Scalar>],
  velocities:&[Vec<Scalar>],warm_impulses:&[Scalar])->Mlcp{
 let n=rows.len();let mut mlcp=Mlcp::new(n);
 // Per-row J M^-1 (sparse over its two bodies), reused for every A entry.
 let jm:Vec<(Vec<Scalar>,Vec<Scalar>)>=rows.iter().map(|r|{
  let scale=|jac:&[Scalar],body:usize|jac.iter().enumerate()
   .map(|(i,j)|j*inv_mass[body].get(i).copied().unwrap_or(0.0)).collect::<Vec<_>>();
  (scale(&r.jac_a,r.body_a),scale(&r.jac_b,r.body_b))}).collect();
 for i in 0..n{
  for j in 0..n{
   let mut sum=0.0;
   // (J M^-1)_i . J_j over shared bodies.
   let dot=|x:&[Scalar],y:&[Scalar]|x.iter().zip(y.iter()).map(|(a,b)|a*b).sum::<Scalar>();
   if rows[i].body_a==rows[j].body_a{sum+=dot(&jm[i].0,&rows[j].jac_a);}
   if rows[i].body_a==rows[j].body_b{sum+=dot(&jm[i].0,&rows[j].jac_b);}
   if rows[i].body_b==rows[j].body_a{sum+=dot(&jm[i].1,&rows[j].jac_a);}
   if rows[i].body_b==rows[j].body_b{sum+=dot(&jm[i].1,&rows[j].jac_b);}
   mlcp.a[i][j]=sum;}
  mlcp.a[i][i]+=rows[i].cfm;
  let jv=rows[i].jac_a.iter().zip(velocities[rows[i].body_a].iter())
     .map(|(j,v)|j*v).sum::<Scalar>()
    +rows[i].jac_b.iter().zip(velocities[rows[i].body_b].iter())
     .map(|(j,v)|j*v).sum::<Scalar>();
  mlcp.b[i]=jv-rows[i].rhs;
  mlcp.lo[i]=rows[i].lower;mlcp.hi[i]=rows[i].upper;
  mlcp.x[i]=warm_impulses.get(i).copied().unwrap_or(0.0)
   .clamp(rows[i].lower,rows[i].upper);
  if rows[i].friction_index>=0{
   let limit=rows[i].friction
    *warm_impulses.get(rows[i].friction_index as usize).copied().unwrap_or(0.0).max(0.0);
   mlcp.lo[i]=-limit;mlcp.hi[i]=limit;
   mlcp.x[i]=mlcp.x[i].clamp(-limit,limit);}}
 mlcp}
/// solveMLCP with fallback accounting: returns (solved, impulses).
/// On failure the caller falls back to sequential impulse and increments
/// the fallback counter, mirroring m_fallback handling.
pub fn solve_mlcp(rows:&[MlcpRow],inv_mass:&[Vec<Scalar>],
  velocities:&[Vec<Scalar>],warm_impulses:&[Scalar],
  max_iterations:u32,fallback_count:&mut i32)->(bool,Vec<Scalar>){
 let mut mlcp=create_mlcp_fast(rows,inv_mass,velocities,warm_impulses);
 let mut solver=ProjectedGaussSeidel{sor:1.0};
 let ok=solver.solve_mlcp(&mut mlcp,max_iterations);
 if !ok{*fallback_count+=1;}
 (ok,mlcp.x)}
/// Apply solved impulses back to generalized velocities: v += M^-1 J^T x.
pub fn apply_impulses(rows:&[MlcpRow],inv_mass:&[Vec<Scalar>],
  velocities:&mut [Vec<Scalar>],impulses:&[Scalar]){
 for (row,&imp) in rows.iter().zip(impulses.iter()){
  if imp==0.0{continue;}
  for (body,jac) in[(row.body_a,&row.jac_a),(row.body_b,&row.jac_b)]{
   for (i,j) in jac.iter().enumerate(){
    if i<velocities[body].len(){
     velocities[body][i]+=j*inv_mass[body].get(i).copied().unwrap_or(0.0)*imp;}}}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn contact_mlcp(){
  // Body 0 falling at -1 (1 coordinate), body 1 static; normal row J=[1],[-1].
  let mut row=MlcpRow::new(0,1,vec![1.0],vec![-1.0]);row.rhs=0.0;
  let inv_mass=vec![vec![1.0],vec![0.0]];
  let mut vels=vec![vec![-1.0],vec![0.0]];
  let mut fallbacks=0;
  let (ok,imp)=solve_mlcp(&[row.clone()],&inv_mass,&vels,&[0.0],50,&mut fallbacks);
  assert!(ok);assert_eq!(fallbacks,0);assert!((imp[0]-1.0).abs()<1e-9);
  apply_impulses(&[row],&inv_mass,&mut vels,&imp);
  assert!(vels[0][0].abs()<1e-9);}
 #[test] fn coupled_rows(){
  // Two rows sharing a body: A = [[1,1],[1,2]] style coupling via Jacobians.
  let r1=MlcpRow::new(0,1,vec![1.0,0.0],vec![0.0]);
  let mut r2=MlcpRow::new(0,1,vec![1.0,1.0],vec![0.0]);
  r2.lower=-10.0;
  let inv_mass=vec![vec![1.0,1.0],vec![0.0]];
  let vels=vec![vec![-2.0,0.0],vec![0.0]];
  let mlcp=create_mlcp_fast(&[r1,r2],&inv_mass,&vels,&[0.0,0.0]);
  assert_eq!(mlcp.a[0][0],1.0);assert_eq!(mlcp.a[0][1],1.0);
  assert_eq!(mlcp.a[1][1],2.0);assert_eq!(mlcp.b[0],-2.0);}}
