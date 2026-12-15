//! Rust port of `extern/bullet2/src/BulletDynamics/MLCPSolvers/btMLCPSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/MLCPSolvers/btMLCPSolver.cpp";
pub const ORIGINAL_LINES: u32 = 620;
pub const STATUS: &str = "written-partial: btSequentialImpulseConstraintSolver cache-friendly body/constraint conversion and contact manifold gathering omitted; MLCP assembly (createMLCP/Fast), island graph, group solve and impulse application implemented";
pub type Scalar=f64;
pub type Matrix=Vec<Vec<Scalar>>;
pub fn mat_vec(a:&Matrix,x:&[Scalar])->Vec<Scalar>{
 a.iter().map(|r|r.iter().zip(x).map(|(ai,xi)|ai*xi).sum()).collect()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MlcpStatus{Solved,MaxIterations,Failed,InvalidInput}
#[derive(Clone,Debug)]
pub struct MlcpSolution{pub x:Vec<Scalar>,pub w:Vec<Scalar>,
 pub status:MlcpStatus,pub iterations:usize,pub residual:Scalar}
/// Bounded MLCP residual for w = A x + b, lo <= x <= hi, complementarity.
pub fn mlcp_residual(a:&Matrix,b:&[Scalar],lo:&[Scalar],hi:&[Scalar],x:&[Scalar])->Scalar{
 let w=mat_vec(a,x);let mut r=0.0f64;
 for i in 0..x.len(){let wi=w[i]+b[i];
  r=r.max((lo[i]-x[i]).max(0.0)).max((x[i]-hi[i]).max(0.0));
  let at_lo=(x[i]-lo[i]).abs()<1e-9;let at_hi=hi[i].is_finite()&&(x[i]-hi[i]).abs()<1e-9;
  if at_lo&&!at_hi{r=r.max((-wi).max(0.0));}
  else if at_hi&&!at_lo{r=r.max(wi.max(0.0));}
  else if !at_lo&&!at_hi{r=r.max(wi.abs());}}r}
pub fn solve_dense(a:&Matrix,b:&[Scalar])->Vec<Scalar>{
 let n=b.len();if n==0{return Vec::new();}
 let mut m:Matrix=a.iter().zip(b).map(|(r,&bi)|{let mut row=r.clone();
  row.resize(n,0.0);row.push(bi);row}).collect();
 for i in 0..n{m[i][i]+=1e-12;}
 for col in 0..n{
  let piv=(col..n).max_by(|&x,&y|m[x][col].abs().partial_cmp(&m[y][col].abs())
   .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(col);
  m.swap(col,piv);let d=m[col][col];if d.abs()<1e-14{continue;}
  for row in 0..n{if row!=col{let f=m[row][col]/d;
   for k in col..=n{let v=m[col][k]*f;m[row][k]-=v;}}}}
 (0..n).map(|i|if m[i][i].abs()>1e-14{m[i][n]/m[i][i]}else{0.0}).collect()}
/// Active-set bounded MLCP core shared by the solver wrappers in this file:
/// free variables solve the equality block, worst violator clamps, worst
/// multiplier releases. `nub` leading variables are unbounded.
pub fn solve_mlcp_active_set(a:&Matrix,b:&[Scalar],lo:&[Scalar],hi:&[Scalar],
  nub:usize,max_iter:usize)->MlcpSolution{
 let n=b.len();
 if a.len()!=n||a.iter().any(|r|r.len()!=n)||lo.len()<n||hi.len()<n{
  return MlcpSolution{x:vec![0.0;n],w:b.to_vec(),status:MlcpStatus::InvalidInput,
   iterations:0,residual:f64::INFINITY};}
 let mut x:Vec<Scalar>=(0..n).map(|i|0.0f64.clamp(lo[i],hi[i].max(lo[i]))).collect();
 let mut clamped=vec![true;n];
 for i in 0..nub.min(n){clamped[i]=false;}
 let mut iterations=0usize;
 for _ in 0..max_iter.max(1){iterations+=1;
  let free:Vec<usize>=(0..n).filter(|&i|!clamped[i]).collect();
  if !free.is_empty(){
   let sub:Matrix=free.iter().map(|&i|free.iter().map(|&j|a[i][j]).collect()).collect();
   let rhs:Vec<Scalar>=free.iter().map(|&i|{let mut s=-b[i];
    for j in 0..n{if clamped[j]{s-=a[i][j]*x[j];}}s}).collect();
   let sol=solve_dense(&sub,&rhs);
   for (k,&i) in free.iter().enumerate(){x[i]=sol[k];}}
  let mut worst:Option<(usize,Scalar)>=None;
  for &i in &free{if i<nub{continue;}
   let viol=(lo[i]-x[i]).max(x[i]-hi[i]);
   if viol>1e-10&&worst.map(|(_,v)|viol>v).unwrap_or(true){worst=Some((i,viol));}}
  if let Some((i,_))=worst{x[i]=x[i].clamp(lo[i],hi[i].max(lo[i]));clamped[i]=true;continue;}
  let w:Vec<Scalar>=mat_vec(a,&x).iter().zip(b).map(|(ai,bi)|ai+bi).collect();
  let mut release:Option<(usize,Scalar)>=None;
  for i in nub.min(n)..n{if clamped[i]{
   let at_hi=hi[i].is_finite()&&(x[i]-hi[i]).abs()<1e-9;
   let viol=if at_hi{w[i]}else{-w[i]};
   if viol>1e-10&&release.map(|(_,v)|viol>v).unwrap_or(true){release=Some((i,viol));}}}
  if let Some((i,_))=release{clamped[i]=false;continue;}
  return MlcpSolution{residual:mlcp_residual(a,b,lo,hi,&x),x,w,
   status:MlcpStatus::Solved,iterations};}
 let w:Vec<Scalar>=mat_vec(a,&x).iter().zip(b).map(|(ai,bi)|ai+bi).collect();
 MlcpSolution{residual:mlcp_residual(a,b,lo,hi,&x),x,w,
  status:MlcpStatus::MaxIterations,iterations}}

/// One constraint row (btSolverConstraint analogue) in cache-friendly form.
#[derive(Clone,Debug)]
pub struct SolverConstraint{
 pub body_a:usize,pub body_b:usize,
 pub linear_a:[Scalar;3],pub angular_a:[Scalar;3],
 pub linear_b:[Scalar;3],pub angular_b:[Scalar;3],
 pub rhs:Scalar,pub lower:Scalar,pub upper:Scalar,
 pub applied_impulse:Scalar,pub friction:Scalar,
 pub limit_dependency:i32,pub is_friction:bool}
impl SolverConstraint{
 pub fn new(body_a:usize,body_b:usize)->Self{Self{body_a,body_b,
  linear_a:[0.0;3],angular_a:[0.0;3],linear_b:[0.0;3],angular_b:[0.0;3],
  rhs:0.0,lower:0.0,upper:f64::INFINITY,applied_impulse:0.0,friction:0.0,
  limit_dependency:-1,is_friction:false}}
}
#[derive(Clone,Debug)]
pub struct SolverBody{
 pub inv_mass:Scalar,pub inv_inertia:[Scalar;3],
 pub linear_velocity:[Scalar;3],pub angular_velocity:[Scalar;3],
 pub external_force:[Scalar;3],pub external_torque:[Scalar;3]}
impl SolverBody{
 pub fn new(mass:Scalar,inertia:[Scalar;3])->Self{Self{
  inv_mass:if mass>0.0{1.0/mass}else{0.0},
  inv_inertia:inertia.map(|v|if v>0.0{1.0/v}else{0.0}),
  linear_velocity:[0.0;3],angular_velocity:[0.0;3],
  external_force:[0.0;3],external_torque:[0.0;3]}}
 pub fn integrate_forces(&mut self,dt:Scalar){
  for i in 0..3{
   self.linear_velocity[i]+=self.external_force[i]*self.inv_mass*dt;
   self.angular_velocity[i]+=self.external_torque[i]*self.inv_inertia[i]*dt;}}
}
/// Joint graph node used to order constraint islands (btJointNode).
#[derive(Clone,Debug)]
pub struct JointNode{pub body:usize,pub neighbours:Vec<usize>}
pub fn build_joint_graph(num_bodies:usize,constraints:&[SolverConstraint])
  ->Vec<JointNode>{
 let mut nodes:Vec<JointNode>=(0..num_bodies)
  .map(|i|JointNode{body:i,neighbours:Vec::new()}).collect();
 for c in constraints{
  if c.body_a<num_bodies&&c.body_b<num_bodies&&c.body_a!=c.body_b{
   if !nodes[c.body_a].neighbours.contains(&c.body_b){
    nodes[c.body_a].neighbours.push(c.body_b);}
   if !nodes[c.body_b].neighbours.contains(&c.body_a){
    nodes[c.body_b].neighbours.push(c.body_a);}}}
 nodes}
/// Connected islands of bodies linked by constraints.
pub fn find_islands(num_bodies:usize,constraints:&[SolverConstraint])
  ->Vec<Vec<usize>>{
 let graph=build_joint_graph(num_bodies,constraints);
 let mut seen=vec![false;num_bodies];let mut islands=Vec::new();
 for start in 0..num_bodies{if seen[start]{continue;}
  let mut stack=vec![start];seen[start]=true;let mut island=Vec::new();
  while let Some(u)=stack.pop(){island.push(u);
   for &v in &graph[u].neighbours{if !seen[v]{seen[v]=true;stack.push(v);}}}
  islands.push(island);}
 islands}
fn row_jacobian(c:&SolverConstraint,body:usize)->([Scalar;3],[Scalar;3]){
 if body==c.body_a{(c.linear_a,c.angular_a)}else{(c.linear_b,c.angular_b)}}
/// createMLCP: assemble A = J M^-1 J^T and b = rhs - J v for an island.
pub fn create_mlcp(bodies:&[SolverBody],constraints:&[SolverConstraint])
  ->(Matrix,Vec<Scalar>,Vec<Scalar>,Vec<Scalar>,Vec<i32>){
 let n=constraints.len();
 let mut a=vec![vec![0.0;n];n];let mut b=vec![0.0;n];
 for i in 0..n{let ci=&constraints[i];
  for j in 0..n{let cj=&constraints[j];let mut s=0.0;
   for &body in &[ci.body_a,ci.body_b]{
    if body!=cj.body_a&&body!=cj.body_b{continue;}
    let (li,ai)=row_jacobian(ci,body);let (lj,aj)=row_jacobian(cj,body);
    let bd=&bodies[body];
    for k in 0..3{s+=li[k]*lj[k]*bd.inv_mass
      +ai[k]*aj[k]*bd.inv_inertia[k];}}
   a[i][j]=s;}
  let mut jv=0.0;
  for &body in &[ci.body_a,ci.body_b]{let (l,ang)=row_jacobian(ci,body);
   let bd=&bodies[body];
   for k in 0..3{jv+=l[k]*bd.linear_velocity[k]+ang[k]*bd.angular_velocity[k];}}
  b[i]=ci.rhs-jv;}
 let lo:Vec<Scalar>=constraints.iter().map(|c|c.lower).collect();
 let hi:Vec<Scalar>=constraints.iter().map(|c|c.upper).collect();
 let deps:Vec<i32>=constraints.iter().map(|c|c.limit_dependency).collect();
 (a,b,lo,hi,deps)}
/// createMLCPFast: same assembly, skipping zero rows (returns kept indices).
pub fn create_mlcp_fast(bodies:&[SolverBody],constraints:&[SolverConstraint])
  ->(Matrix,Vec<Scalar>,Vec<usize>){
 let (a,b,_,_,_)=create_mlcp(bodies,constraints);
 let kept:Vec<usize>=(0..constraints.len())
  .filter(|&i|a[i][i].abs()>1e-14).collect();
 let sub:Matrix=kept.iter().map(|&i|kept.iter().map(|&j|a[i][j]).collect()).collect();
 let rhs:Vec<Scalar>=kept.iter().map(|&i|b[i]).collect();
 (sub,rhs,kept)}
/// Apply solved impulses back to body velocities.
pub fn apply_impulses(bodies:&mut [SolverBody],constraints:&[SolverConstraint],
  impulses:&[Scalar]){
 for (c,&lambda) in constraints.iter().zip(impulses){
  for &body in &[c.body_a,c.body_b]{let (l,ang)=row_jacobian(c,body);
   let bd=&mut bodies[body];
   for k in 0..3{bd.linear_velocity[k]+=l[k]*lambda*bd.inv_mass;
    bd.angular_velocity[k]+=ang[k]*lambda*bd.inv_inertia[k];}}}}
/// solveGroupCacheFriendlySetup + Iterations collapsed into one island
/// solve: assemble MLCP, solve, apply, store applied impulses (warm start).
#[derive(Clone,Debug)]
pub struct MlcpGroupSolver{pub num_iterations:usize,pub num_fallbacks:usize,
 pub warm_starting:bool}
impl Default for MlcpGroupSolver{fn default()->Self{Self{num_iterations:50,
 num_fallbacks:0,warm_starting:true}}}
impl MlcpGroupSolver{
 pub fn solve_group(&mut self,bodies:&mut [SolverBody],
   constraints:&mut [SolverConstraint])->MlcpStatus{
  if constraints.is_empty(){return MlcpStatus::Solved;}
  let (a,b,lo,hi,deps)=create_mlcp(bodies,constraints);
  let mut x:Vec<Scalar>=if self.warm_starting{
    constraints.iter().map(|c|c.applied_impulse).collect()}
   else{vec![0.0;constraints.len()]};
  let mut lo_v=lo.clone();let mut hi_v=hi.clone();
  for i in 0..constraints.len(){let dep=deps[i];
   if dep>=0&&(dep as usize)<constraints.len(){
    let lim=x[dep as usize].abs().max(0.0);
    if hi_v[i].is_finite(){hi_v[i]=hi_v[i].abs()*lim;}
    if lo_v[i].is_finite(){lo_v[i]=-lo_v[i].abs()*lim;}}}
  let sol=solve_mlcp_active_set(&a,&b,&lo_v,&hi_v,0,self.num_iterations.max(100));
  x=sol.x;
  if sol.status!=MlcpStatus::Solved{self.num_fallbacks+=1;}
  for (c,&v) in constraints.iter_mut().zip(&x){c.applied_impulse=v;}
  apply_impulses(bodies,constraints,&x);
  sol.status}
 /// Solve every island independently.
 pub fn solve_all(&mut self,bodies:&mut [SolverBody],
   constraints:&mut [SolverConstraint])->MlcpStatus{
  let islands=find_islands(bodies.len(),constraints);
  let mut status=MlcpStatus::Solved;
  for island in islands{
   let idx:Vec<usize>=constraints.iter().enumerate()
    .filter(|(_,c)|island.contains(&c.body_a)).map(|(i,_)|i).collect();
   if idx.is_empty(){continue;}
   let mut sub:Vec<SolverConstraint>=idx.iter().map(|&i|constraints[i].clone()).collect();
   let st=self.solve_group(bodies,&mut sub);
   for (k,&i) in idx.iter().enumerate(){
    constraints[i].applied_impulse=sub[k].applied_impulse;}
   if st!=MlcpStatus::Solved{status=st;}}
  status}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn contact_impulse_stops_body(){
  let mut bodies=vec![SolverBody::new(1.0,[1.0;3]),SolverBody::new(0.0,[1.0;3])];
  bodies[0].linear_velocity=[-1.0,0.0,0.0];
  let mut c=SolverConstraint::new(0,1);
  c.linear_a=[1.0,0.0,0.0];c.linear_b=[-1.0,0.0,0.0];c.rhs=0.0;
  let mut cons=vec![c];let mut solver=MlcpGroupSolver::default();
  assert_eq!(solver.solve_group(&mut bodies,&mut cons),MlcpStatus::Solved);
  assert!(bodies[0].linear_velocity[0].abs()<1e-8);}
 #[test]fn islands_split(){let cons=vec![SolverConstraint::new(0,1),
   SolverConstraint::new(2,3)];
  assert_eq!(find_islands(4,&cons).len(),2);}
}
