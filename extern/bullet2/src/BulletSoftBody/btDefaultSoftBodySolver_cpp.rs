//! Rust port of `extern/bullet2/src/BulletSoftBody/btDefaultSoftBodySolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDefaultSoftBodySolver.cpp";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: OpenCL/DX11 GPU solver paths and btCollisionObjectWrapper plumbing omitted; CPU predict-motion, constraint projection, collision and copy-back implemented";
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
pub enum SoftBodySolverType{Default,Deformable}
/// Vertex buffer copy target (copySoftBodyToVertexBuffer analogue).
#[derive(Clone,Debug,Default)]
pub struct VertexBuffer{pub positions:Vec<[f32;3]>,pub normals:Vec<[f32;3]>}
pub fn copy_soft_body_to_vertex_buffer(body:&SoftBodyState,buf:&mut VertexBuffer){
 buf.positions.clear();buf.normals.clear();
 for n in &body.nodes{
  buf.positions.push([n.x.x as f32,n.x.y as f32,n.x.z as f32]);
  buf.normals.push([0.0,1.0,0.0]);}
 // Area-weighted face normals are unavailable without faces; use link dirs.
 for link in &body.links{
  let d=(body.nodes[link.b].x-body.nodes[link.a].x).normalized();
  for &i in &[link.a,link.b]{
   buf.normals[i][0]+=d.x as f32;buf.normals[i][1]+=d.y as f32;
   buf.normals[i][2]+=d.z as f32;}}
 for n in &mut buf.normals{let l=(n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
  if l>1e-9{n[0]/=l;n[1]/=l;n[2]/=l;}else{*n=[0.0,1.0,0.0];}}}
/// Distance-constraint projection for one link (XPBD-style compliance).
pub fn project_link(body:&mut SoftBodyState,link:SoftLink,compliance:Scalar,dt:Scalar){
 let (a,b)=(link.a,link.b);
 let delta=body.nodes[b].x-body.nodes[a].x;
 let dist=delta.length();if dist<1e-12{return;}
 let wa=body.nodes[a].inv_mass;let wb=body.nodes[b].inv_mass;
 let alpha=if dt>0.0{compliance/(dt*dt)}else{0.0};
 let denom=wa+wb+alpha;if denom<1e-14{return;}
 let lambda=-(dist-link.rest)/denom*link.stiffness.clamp(0.0,1.0);
 let corr=delta*(lambda/dist);
 body.nodes[a].x-=corr*wa;body.nodes[b].x+=corr*wb;}
pub fn predict_motion(body:&mut SoftBodyState,dt:Scalar){
 for n in &mut body.nodes{
  n.q=n.x;
  if n.pinned{n.v=Vec3::ZERO;continue;}
  n.v+=body.gravity*dt;
  n.v*= (1.0-body.damping*dt).clamp(0.0,1.0);
  n.x+=n.v*dt;}}
pub fn update_velocities(body:&mut SoftBodyState,dt:Scalar){
 if dt<=0.0{return;}
 for n in &mut body.nodes{
  if n.pinned{n.v=Vec3::ZERO;}else{n.v=(n.x-n.q)*(1.0/dt);}}}

/// btDefaultSoftBodySolver implementation (predict/solve/copy-back).
pub trait SoftBodySolver{
 fn solver_type(&self)->SoftBodySolverType;
 fn check_initialized(&self)->bool;
 fn update_soft_bodies(&mut self,bodies:&mut [SoftBodyState],dt:Scalar);
 fn optimize(&mut self,bodies:&[SoftBodyState]);
 fn copy_back_to_soft_bodies(&mut self,bodies:&mut [SoftBodyState]);
 fn solve_constraints(&mut self,bodies:&mut [SoftBodyState],dt:Scalar);
 fn predict_motion(&mut self,bodies:&mut [SoftBodyState],dt:Scalar);
 fn process_collision(&mut self,body:&mut SoftBodyState,plane_normal:Vec3,plane_d:Scalar);
}
#[derive(Clone,Debug)]
pub struct DefaultSoftBodySolver{
 pub iterations:usize,pub initialized:bool,pub compliance:Scalar,
 pub ground_friction:Scalar,pub last_energy:Scalar}
impl Default for DefaultSoftBodySolver{fn default()->Self{Self{
 iterations:10,initialized:false,compliance:0.0,ground_friction:0.5,
 last_energy:0.0}}}
impl DefaultSoftBodySolver{
 pub fn new()->Self{Self::default()}
 pub fn initialize(&mut self){self.initialized=true;}
}
impl SoftBodySolver for DefaultSoftBodySolver{
 fn solver_type(&self)->SoftBodySolverType{SoftBodySolverType::Default}
 fn check_initialized(&self)->bool{self.initialized}
 fn update_soft_bodies(&mut self,bodies:&mut [SoftBodyState],dt:Scalar){
  if !self.initialized{self.initialize();}
  self.predict_motion(bodies,dt);
  self.solve_constraints(bodies,dt);
  self.copy_back_to_soft_bodies(bodies);
  self.last_energy=bodies.iter().map(|b|b.kinetic_energy()).sum();}
 fn optimize(&mut self,_bodies:&[SoftBodyState]){self.initialized=true;}
 fn copy_back_to_soft_bodies(&mut self,bodies:&mut [SoftBodyState]){
  for b in bodies{for n in &mut b.nodes{n.q=n.x;}}}
 fn solve_constraints(&mut self,bodies:&mut [SoftBodyState],dt:Scalar){
  for body in bodies{
   for _ in 0..self.iterations{
    for i in 0..body.links.len(){let link=body.links[i];
     project_link(body,link,self.compliance,dt);}}
   update_velocities(body,dt);}}
 fn predict_motion(&mut self,bodies:&mut [SoftBodyState],dt:Scalar){
  for b in bodies{predict_motion(b,dt);}}
 fn process_collision(&mut self,body:&mut SoftBodyState,normal:Vec3,d:Scalar){
  let n=normal.normalized();
  for node in &mut body.nodes{
   let dist=n.dot(node.x)-d;
   if dist<0.0{node.x-=n*dist;
    let vn=n.dot(node.v);if vn<0.0{node.v-=n*vn;}
    let tangent=node.v-n*n.dot(node.v);
    node.v-=tangent*self.ground_friction.clamp(0.0,1.0);}}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn solver_steps_cloth(){let mut body=SoftBodyState::new(1);
  body.add_node(Vec3::ZERO,0.0);body.add_node(Vec3::new(1.0,0.0,0.0),1.0);
  body.add_link(0,1,1.0);
  let mut solver=DefaultSoftBodySolver::new();
  let mut bodies=vec![body];
  for _ in 0..60{solver.update_soft_bodies(&mut bodies,1.0/60.0);}
  let d=(bodies[0].nodes[1].x-bodies[0].nodes[0].x).length();
  assert!((d-1.0).abs()<0.05);}
}

/// Free entry mirroring the .cpp updateSoftBodies loop over solver bodies.
pub fn update_soft_bodies(solver:&mut DefaultSoftBodySolver,
  bodies:&mut [SoftBodyState],dt:Scalar){
 solver.update_soft_bodies(bodies,dt);}
pub fn solve_constraints(solver:&mut DefaultSoftBodySolver,
  bodies:&mut [SoftBodyState],dt:Scalar){
 solver.solve_constraints(bodies,dt);}
