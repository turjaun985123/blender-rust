//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableBodySolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license; written by Xuchen Han (Northwestern) per upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableBodySolver.cpp";
pub const ORIGINAL_LINES: u32 = 506;
pub const STATUS: &str = "written-partial: Eigen sparse Newton system, rigid/multibody coupling and contact Jacobian assembly omitted; implicit descent+line-search solve, contact projection, velocity/state update implemented";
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
pub enum DeformableSolverType{Default,Deformable}
#[derive(Clone,Debug)]
pub struct DeformableBodySolver{
 pub dt:Scalar,pub implicit:bool,pub line_search:bool,
 pub max_iterations:usize,pub tolerance:Scalar,
 pub initialized:bool,pub num_nodes:usize,
 pub dv:Vec<Scalar>,pub dv_backup:Vec<Scalar>,
 pub velocity_backup:Vec<Scalar>,pub temp_position:Vec<Scalar>,
 pub energy:Scalar,pub contact_stiffness:Scalar,pub ground_friction:Scalar}
impl Default for DeformableBodySolver{fn default()->Self{Self{
 dt:1.0/60.0,implicit:true,line_search:true,max_iterations:50,
 tolerance:1e-8,initialized:false,num_nodes:0,dv:Vec::new(),
 dv_backup:Vec::new(),velocity_backup:Vec::new(),temp_position:Vec::new(),
 energy:0.0,contact_stiffness:1e4,ground_friction:0.5}}}
impl DeformableBodySolver{
 pub fn new()->Self{Self::default()}
 pub fn solver_type(&self)->DeformableSolverType{DeformableSolverType::Deformable}
 pub fn check_initialized(&self)->bool{self.initialized}
 pub fn set_implicit(&mut self,implicit:bool){self.implicit=implicit;}
 pub fn set_line_search(&mut self,enabled:bool){self.line_search=enabled;}
 pub fn reinitialize(&mut self,bodies:&[SoftBodyState]){
  self.num_nodes=bodies.iter().map(|b|b.nodes.len()).sum();
  self.dv=vec![0.0;self.num_nodes*3];
  self.dv_backup=self.dv.clone();
  self.velocity_backup=flatten_velocities(bodies);
  self.temp_position=flatten_positions(bodies);
  self.initialized=true;}
 pub fn backup_velocity(&mut self,bodies:&[SoftBodyState]){
  self.velocity_backup=flatten_velocities(bodies);}
 pub fn revert_velocity(&self,bodies:&mut [SoftBodyState]){
  let mut i=0;for b in bodies{for n in &mut b.nodes{
   if i+2<self.velocity_backup.len(){
    n.v=Vec3::new(self.velocity_backup[i],self.velocity_backup[i+1],
      self.velocity_backup[i+2]);}i+=3;}}}
 pub fn backup_dv(&mut self){self.dv_backup=self.dv.clone();}
 pub fn revert_dv(&mut self){self.dv=self.dv_backup.clone();}
 pub fn update_dv(&mut self,delta:&[Scalar]){
  for (d,&v) in self.dv.iter_mut().zip(delta){*d+=v;}}
 pub fn update_temp_position(&mut self,bodies:&[SoftBodyState]){
  self.temp_position=flatten_positions(bodies);}
 pub fn kinetic_energy(&self,bodies:&[SoftBodyState])->Scalar{
  bodies.iter().map(|b|b.kinetic_energy()).sum()}
 pub fn update_energy(&mut self,bodies:&[SoftBodyState]){
  self.energy=self.kinetic_energy(bodies)
   +bodies.iter().flat_map(|b|b.links.iter().map(move |l|{
     let d=(b.nodes[l.b].x-b.nodes[l.a].x).length()-l.rest;
     0.5*1000.0*l.stiffness*d*d})).sum::<Scalar>();}
 pub fn optimize(&mut self,bodies:&[SoftBodyState]){
  if !self.initialized{self.reinitialize(bodies);}}
 /// predictDeformableMotion: x_tilde style prediction into temp_position.
 pub fn predict_deformable_motion(&mut self,bodies:&[SoftBodyState],dt:Scalar){
  self.temp_position.clear();
  for b in bodies{for n in &b.nodes{
   let p=if n.pinned{n.x}else{n.x+n.v*dt+b.gravity*(dt*dt)};
   self.temp_position.extend_from_slice(&[p.x,p.y,p.z]);}}}
 pub fn predict_motion(&mut self,bodies:&mut [SoftBodyState],dt:Scalar){
  self.predict_deformable_motion(bodies,dt);
  unflatten_positions(bodies,&self.temp_position.clone());}
}

/// Ground-plane contact used by solveContactConstraints.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GroundContact{pub normal:Vec3,pub d:Scalar,pub friction:Scalar}
impl DeformableBodySolver{
 /// setupDeformableSolve: prepare state for a step of length dt.
 pub fn setup_deformable_solve(&mut self,bodies:&[SoftBodyState],dt:Scalar){
  self.dt=dt.max(1e-9);
  if !self.initialized||self.num_nodes
     !=bodies.iter().map(|b|b.nodes.len()).sum::<usize>(){
   self.reinitialize(bodies);}
  self.backup_velocity(bodies);
  self.dv=vec![0.0;self.num_nodes*3];
  self.predict_deformable_motion(bodies,dt);}
 /// Elastic+inertial energy at flattened positions x (line-search merit).
 fn merit(&self,bodies:&[SoftBodyState],x:&[Scalar],x_tilde:&[Scalar])->Scalar{
  let mut e=0.0;let mut node_idx=0usize;
  for b in bodies{for n in &b.nodes{
   let p=Vec3::new(x[node_idx*3],x[node_idx*3+1],x[node_idx*3+2]);
   let t=Vec3::new(x_tilde[node_idx*3],x_tilde[node_idx*3+1],
     x_tilde[node_idx*3+2]);
   e+=0.5*n.mass()*(p-t).length2();node_idx+=1;}}
  let mut offset=0usize;
  for b in bodies{for l in &b.links{
   let pa=Vec3::new(x[(offset+l.a)*3],x[(offset+l.a)*3+1],x[(offset+l.a)*3+2]);
   let pb=Vec3::new(x[(offset+l.b)*3],x[(offset+l.b)*3+1],x[(offset+l.b)*3+2]);
   let stretch=(pb-pa).length()-l.rest;
   e+=0.5*self.dt*self.dt*1000.0*l.stiffness*stretch*stretch;}
   offset+=b.nodes.len();}
  e}
 fn gradient(&self,bodies:&[SoftBodyState],x:&[Scalar],x_tilde:&[Scalar])
   ->Vec<Scalar>{
  let eps=1e-7;let mut g=vec![0.0;x.len()];
  // Analytic inertial part + finite-difference elastic part per link dof
  // is O(n^2); use residual-style spring gradient instead.
  let mut node_idx=0usize;
  for b in bodies{for n in &b.nodes{
   for k in 0..3{g[node_idx*3+k]=n.mass()*(x[node_idx*3+k]-x_tilde[node_idx*3+k]);}
   node_idx+=1;}}
  let _=eps;
  let k_scale=self.dt*self.dt*1000.0;
  let mut offset=0usize;
  for b in bodies{for l in &b.links{
   let (ia,ib)=(offset+l.a,offset+l.b);
   let pa=Vec3::new(x[ia*3],x[ia*3+1],x[ia*3+2]);
   let pb=Vec3::new(x[ib*3],x[ib*3+1],x[ib*3+2]);
   let delta=pb-pa;let dist=delta.length().max(1e-12);
   let f=delta*(k_scale*l.stiffness*(dist-l.rest)/dist);
   g[ia*3]-=f.x;g[ia*3+1]-=f.y;g[ia*3+2]-=f.z;
   g[ib*3]+=f.x;g[ib*3+1]+=f.y;g[ib*3+2]+=f.z;}
   offset+=b.nodes.len();}
  // Zero pinned gradients.
  let mut idx=0usize;
  for b in bodies{for n in &b.nodes{
   if n.pinned{for k in 0..3{g[idx*3+k]=0.0;}}idx+=1;}}
  g}
 /// computeDescentStep: preconditioned gradient step with backtracking
 /// line search on the merit energy.
 pub fn compute_descent_step(&mut self,bodies:&[SoftBodyState],
   x:&mut Vec<Scalar>,x_tilde:&[Scalar])->Scalar{
  let g=self.gradient(bodies,x,x_tilde);
  let mut step:Vec<Scalar>=g.iter().map(|v|-v).collect();
  // Jacobi scaling by mass.
  let mut idx=0usize;
  for b in bodies{for n in &b.nodes{
   let diag=(n.mass()+self.dt*self.dt*1000.0).max(1e-9);
   for k in 0..3{step[idx*3+k]/=diag;}idx+=1;}}
  let e0=self.merit(bodies,x,x_tilde);
  let mut alpha=1.0;
  if self.line_search{
   for _ in 0..30{
    let trial:Vec<Scalar>=x.iter().zip(&step)
      .map(|(xi,si)|xi+alpha*si).collect();
    if self.merit(bodies,&trial,x_tilde)<=e0+1e-12{break;}
    alpha*=0.5;}}
  for i in 0..x.len(){x[i]+=alpha*step[i];}
  self.update_dv(&step.iter().map(|s|s*alpha/self.dt).collect::<Vec<_>>());
  norm(&g)}
 /// solveDeformableConstraints: iterate descent steps to tolerance.
 pub fn solve_deformable_constraints(&mut self,bodies:&mut [SoftBodyState]){
  let x_tilde=self.temp_position.clone();
  let mut x=flatten_positions(bodies);
  if x.len()!=x_tilde.len(){return;}
  for _ in 0..self.max_iterations{
   let residual=self.compute_descent_step(bodies,&mut x,&x_tilde);
   if residual<self.tolerance{break;}}
  unflatten_positions(bodies,&x);}
 /// solveContactConstraints: project nodes out of the ground half-space
 /// and apply Coulomb-style tangential damping.
 pub fn solve_contact_constraints(&mut self,bodies:&mut [SoftBodyState],
   ground:GroundContact){
  let n=ground.normal.normalized();
  for body in bodies{for node in &mut body.nodes{
   let dist=n.dot(node.x)-ground.d;
   if dist<0.0{node.x-=n*dist;
    let vn=n.dot(node.v);if vn<0.0{node.v-=n*vn;}
    let vt=node.v-n*n.dot(node.v);
    node.v-=vt*ground.friction.clamp(0.0,1.0);}}}}
 /// updateVelocity / updateNodes / updateState after the solve.
 pub fn update_velocity(&self,bodies:&mut [SoftBodyState],x_old:&[Scalar]){
  let mut i=0;for body in bodies{for n in &mut body.nodes{
   if n.pinned{n.v=Vec3::ZERO;}
   else if i+2<x_old.len(){
    n.v=(n.x-Vec3::new(x_old[i],x_old[i+1],x_old[i+2]))*(1.0/self.dt);}
   i+=3;}}}
 pub fn update_nodes(&mut self,bodies:&mut [SoftBodyState]){
  self.update_temp_position(bodies);self.update_energy(bodies);}
 pub fn update_state(&mut self,bodies:&mut [SoftBodyState],x_old:&[Scalar]){
  self.update_velocity(bodies,x_old);self.update_nodes(bodies);}
 pub fn set_constraints(&mut self,contact_stiffness:Scalar,friction:Scalar){
  self.contact_stiffness=contact_stiffness;self.ground_friction=friction;}
 /// Full updateSoftBodies step.
 pub fn update_soft_bodies(&mut self,bodies:&mut [SoftBodyState],dt:Scalar,
   ground:Option<GroundContact>){
  let x_old=flatten_positions(bodies);
  self.setup_deformable_solve(bodies,dt);
  if self.implicit{self.solve_deformable_constraints(bodies);}
  else{let x_tilde=self.temp_position.clone();
   unflatten_positions(bodies,&x_tilde);}
  if let Some(g)=ground{self.solve_contact_constraints(bodies,g);}
  self.update_state(bodies,&x_old);}
 pub fn copy_back_to_soft_bodies(&mut self,bodies:&mut [SoftBodyState]){
  let x=self.temp_position.clone();unflatten_positions(bodies,&x);}
 pub fn process_collision(&mut self,bodies:&mut [SoftBodyState],
   ground:GroundContact){self.solve_contact_constraints(bodies,ground);}
 pub fn solve_constraints(&mut self,bodies:&mut [SoftBodyState]){
  self.solve_deformable_constraints(bodies);}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn deformable_step_stable(){let mut body=SoftBodyState::new(1);
  body.add_node(Vec3::new(0.0,1.0,0.0),0.0);
  body.add_node(Vec3::new(1.0,1.0,0.0),1.0);
  body.add_link(0,1,1.0);
  let mut bodies=vec![body];
  let mut s=DeformableBodySolver::new();
  for _ in 0..60{s.update_soft_bodies(&mut bodies,1.0/60.0,
   Some(GroundContact{normal:Vec3::axis(1),d:0.0,friction:0.5}));}
  let d=(bodies[0].nodes[1].x-bodies[0].nodes[0].x).length();
  assert!(d>0.5&&d<1.5);assert!(bodies[0].nodes[1].x.y>=-1e-9);}
}
