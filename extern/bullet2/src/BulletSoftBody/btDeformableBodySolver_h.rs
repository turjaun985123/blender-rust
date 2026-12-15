//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableBodySolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license; written by Xuchen Han (Northwestern) per upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableBodySolver.h";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: btDeformableMultiBodyDynamicsWorld coupling and Eigen state vectors omitted; solver state, backup/revert, prediction and energy bookkeeping implemented (step in .cpp port)";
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

#[cfg(test)]
mod tests{use super::*;
 #[test]fn solver_state_roundtrip(){let mut body=SoftBodyState::new(1);
  body.add_node(Vec3::axis(1),1.0);
  let mut bodies=vec![body];
  let mut s=DeformableBodySolver::new();
  s.reinitialize(&bodies);assert!(s.check_initialized());
  assert_eq!(s.num_nodes,1);
  s.backup_velocity(&bodies);
  bodies[0].nodes[0].v=Vec3::axis(0);
  s.revert_velocity(&bodies);
  assert_eq!(bodies[0].nodes[0].v,Vec3::ZERO);
  s.update_energy(&bodies);assert!(s.energy>=0.0);}
}
