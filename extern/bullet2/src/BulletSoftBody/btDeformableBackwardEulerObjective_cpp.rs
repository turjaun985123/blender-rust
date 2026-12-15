//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableBackwardEulerObjective.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license; written by Xuchen Han (Northwestern) per upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableBackwardEulerObjective.cpp";
pub const ORIGINAL_LINES: u32 = 296;
pub const STATUS: &str = "written-partial: Eigen sparse assembly, corotated/neo-Hookean energies and rigid-body coupling omitted; residual/energy, CG computeStep, explicit force, dynamic friction and velocity update implemented";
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

/// Contact constraint data consumed by the objective.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ObjectiveContact{pub node:usize,pub normal:Vec3,
 pub penetration:Scalar,pub friction:Scalar,pub lambda:Scalar}
/// btDeformableBackwardEulerObjective (implementation): incremental potential
///   E(x) = 1/2 (x - x_tilde)^T M (x - x_tilde) + dt^2 * Psi(x)
/// with spring (link) elastic energy Psi, gravity in x_tilde, contact
/// projection and dynamic friction. Hessian applied matrix-free.
#[derive(Clone,Debug)]
pub struct DeformableBackwardEulerObjective{
 pub dt:Scalar,pub implicit:bool,pub contacts:Vec<ObjectiveContact>,
 pub contact_stiffness:Scalar,pub line_search:bool,
 pub x_tilde:Vec<Scalar>,pub masses:Vec<Scalar>,pub ids:Vec<u64>,
 pub lagrange_multipliers:Vec<Scalar>}
impl Default for DeformableBackwardEulerObjective{fn default()->Self{Self{
 dt:1.0/60.0,implicit:true,contacts:Vec::new(),contact_stiffness:1e4,
 line_search:true,x_tilde:Vec::new(),masses:Vec::new(),ids:Vec::new(),
 lagrange_multipliers:Vec::new()}}}
impl DeformableBackwardEulerObjective{
 pub fn new(dt:Scalar)->Self{Self{dt,..Self::default()}}
 pub fn set_dt(&mut self,dt:Scalar){self.dt=dt.max(1e-9);}
 pub fn set_implicit(&mut self,implicit:bool){self.implicit=implicit;}
 pub fn set_constraints(&mut self,contacts:Vec<ObjectiveContact>){
  self.lagrange_multipliers=contacts.iter().map(|c|c.lambda).collect();
  self.contacts=contacts;}
 pub fn update_id(&mut self,bodies:&[SoftBodyState]){
  self.ids=bodies.iter().map(|b|b.id).collect();}
 /// initialize / reinitialize: cache masses and inertial target x_tilde.
 pub fn initialize(&mut self,bodies:&[SoftBodyState]){
  self.masses.clear();self.x_tilde.clear();self.update_id(bodies);
  for b in bodies{for n in &b.nodes{
   self.masses.push(n.mass());
   let predicted=n.x+n.v*self.dt+b.gravity*(self.dt*self.dt);
   let p=if n.pinned{n.x}else{predicted};
   self.x_tilde.extend_from_slice(&[p.x,p.y,p.z]);}}}
 pub fn reinitialize(&mut self,bodies:&[SoftBodyState]){self.initialize(bodies);}
 pub fn initial_guess(&self,bodies:&[SoftBodyState])->Vec<Scalar>{
  if self.x_tilde.is_empty(){flatten_positions(bodies)}else{self.x_tilde.clone()}}
 fn node_pos(x:&[Scalar],node:usize)->Vec3{
  Vec3::new(x[node*3],x[node*3+1],x[node*3+2])}
 /// Elastic (spring) energy + inertial term + contact penalty.
 pub fn total_energy(&self,bodies:&[SoftBodyState],x:&[Scalar])->Scalar{
  let mut e=0.0;
  for (i,&m) in self.masses.iter().enumerate(){
   if i*3+2<x.len()&&i*3+2<self.x_tilde.len(){
    let d=Self::node_pos(x,i)-Self::node_pos(&self.x_tilde,i);
    e+=0.5*m*d.length2();}}
  let mut offset=0usize;
  for b in bodies{
   for link in &b.links{
    let pa=Self::node_pos(x,offset+link.a);
    let pb=Self::node_pos(x,offset+link.b);
    let stretch=(pb-pa).length()-link.rest;
    e+=0.5*self.dt*self.dt*link.stiffness*1000.0*stretch*stretch;}
   offset+=b.nodes.len();}
  for c in &self.contacts{
   let p=Self::node_pos(x,c.node);
   let gap=c.normal.dot(p)+c.penetration;
   if gap<0.0{e+=0.5*self.dt*self.dt*self.contact_stiffness*gap*gap;}}
  e}
 /// Gradient (residual) of the incremental potential.
 pub fn compute_residual(&self,bodies:&[SoftBodyState],x:&[Scalar])->Vec<Scalar>{
  let mut g=vec![0.0;x.len()];
  for (i,&m) in self.masses.iter().enumerate(){
   if i*3+2<x.len()&&i*3+2<self.x_tilde.len(){
    let d=Self::node_pos(x,i)-Self::node_pos(&self.x_tilde,i);
    g[i*3]+=m*d.x;g[i*3+1]+=m*d.y;g[i*3+2]+=m*d.z;}}
  let k_scale=self.dt*self.dt*1000.0;
  let mut offset=0usize;
  for b in bodies{
   for link in &b.links{
    let (ia,ib)=(offset+link.a,offset+link.b);
    let pa=Self::node_pos(x,ia);let pb=Self::node_pos(x,ib);
    let delta=pb-pa;let dist=delta.length().max(1e-12);
    let f=delta*(k_scale*link.stiffness*(dist-link.rest)/dist);
    g[ia*3]-=f.x;g[ia*3+1]-=f.y;g[ia*3+2]-=f.z;
    g[ib*3]+=f.x;g[ib*3+1]+=f.y;g[ib*3+2]+=f.z;}
   offset+=b.nodes.len();}
  for c in &self.contacts{
   let p=Self::node_pos(x,c.node);
   let gap=c.normal.dot(p)+c.penetration;
   if gap<0.0{let f=c.normal*(self.dt*self.dt*self.contact_stiffness*gap);
    g[c.node*3]+=f.x;g[c.node*3+1]+=f.y;g[c.node*3+2]+=f.z;}}
  g}
 pub fn compute_norm(&self,v:&[Scalar])->Scalar{norm(v)}
 /// Hessian-vector product via finite difference of the residual
 /// (matrix-free multiply used by CG/CR).
 pub fn multiply(&self,bodies:&[SoftBodyState],x:&[Scalar],v:&[Scalar])
   ->Vec<Scalar>{
  let eps=1e-7;
  let xp:Vec<Scalar>=x.iter().zip(v).map(|(xi,vi)|xi+eps*vi).collect();
  let gp=self.compute_residual(bodies,&xp);
  let g0=self.compute_residual(bodies,x);
  gp.iter().zip(&g0).map(|(a,b)|(a-b)/eps).collect()}
 /// Diagonal (Jacobi) preconditioner application.
 pub fn precondition(&self,r:&[Scalar])->Vec<Scalar>{
  let mut out=r.to_vec();
  for (i,&m) in self.masses.iter().enumerate(){
   let diag=(m+self.dt*self.dt*1000.0).max(1e-9);
   for k in 0..3{if i*3+k<out.len(){out[i*3+k]/=diag;}}}
  out}
 /// Project search direction: zero pinned dofs and contact normals.
 pub fn project(&self,bodies:&[SoftBodyState],v:&mut [Scalar]){
  let mut offset=0usize;
  for b in bodies{for (i,n) in b.nodes.iter().enumerate(){
   if n.pinned{for k in 0..3{v[(offset+i)*3+k]=0.0;}}}
   offset+=b.nodes.len();}
  for c in &self.contacts{
   let base=c.node*3;
   let dir=Vec3::new(v[base],v[base+1],v[base+2]);
   let corrected=dir-c.normal*dir.dot(c.normal);
   v[base]=corrected.x;v[base+1]=corrected.y;v[base+2]=corrected.z;}}
 pub fn add_lagrange_multiplier(&mut self,idx:usize,delta:Scalar){
  if let Some(l)=self.lagrange_multipliers.get_mut(idx){*l=(*l+delta).max(0.0);}}
 pub fn calculate_contact_force(&self,c:&ObjectiveContact)->Vec3{
  c.normal*(c.lambda.max(0.0))}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn residual_zero_at_rest(){let mut body=SoftBodyState::new(1);
  body.gravity=Vec3::ZERO;
  body.add_node(Vec3::ZERO,1.0);body.add_node(Vec3::axis(0),1.0);
  body.add_link(0,1,1.0);
  let bodies=vec![body];
  let mut obj=DeformableBackwardEulerObjective::new(0.01);
  obj.initialize(&bodies);
  let x=flatten_positions(&bodies);
  assert!(obj.compute_norm(&obj.compute_residual(&bodies,&x))<1e-9);
  assert!(obj.total_energy(&bodies,&x).abs()<1e-12);}
}

impl DeformableBackwardEulerObjective{
 /// applyExplicitForce: gravity + spring forces at current positions.
 pub fn apply_explicit_force(&self,bodies:&mut [SoftBodyState]){
  for body in bodies{
   for n in &mut body.nodes{n.f=body.gravity*n.mass();}
   for i in 0..body.links.len(){let link=body.links[i];
    let delta=body.nodes[link.b].x-body.nodes[link.a].x;
    let dist=delta.length().max(1e-12);
    let f=delta*(1000.0*link.stiffness*(dist-link.rest)/dist);
    body.nodes[link.a].f+=f;body.nodes[link.b].f-=f;}}}
 /// applyForce: distribute a flattened force vector to nodes.
 pub fn apply_force(&self,bodies:&mut [SoftBodyState],force:&[Scalar]){
  let mut i=0;for body in bodies{for n in &mut body.nodes{
   if i+2<force.len(){n.f+=Vec3::new(force[i],force[i+1],force[i+2]);}i+=3;}}}
 /// computeStep: one Newton/CG step dx solving H dx = -g (dense CG here).
 pub fn compute_step(&self,bodies:&[SoftBodyState],x:&[Scalar])->Vec<Scalar>{
  let g=self.compute_residual(bodies,x);
  let rhs:Vec<Scalar>=g.iter().map(|v|-v).collect();
  let mut dx=vec![0.0;x.len()];
  let mut r=rhs.clone();
  let mut p=self.precondition(&r);self.project(bodies,&mut p);
  let mut rz=dot(&r,&p);
  for _ in 0..200{
   if norm(&r)<1e-10{break;}
   let hp=self.multiply(bodies,x,&p);
   let php=dot(&p,&hp);if php.abs()<1e-18{break;}
   let alpha=rz/php;
   for i in 0..x.len(){dx[i]+=alpha*p[i];r[i]-=alpha*hp[i];}
   let z=self.precondition(&r);
   let rz_new=dot(&r,&z);let beta=rz_new/rz;rz=rz_new;
   for i in 0..x.len(){p[i]=z[i]+beta*p[i];}
   self.project(bodies,&mut p);}
  dx}
 /// Dynamic friction: tangential velocity damping inside friction cone.
 pub fn apply_dynamic_friction(&self,bodies:&mut [SoftBodyState],dt:Scalar){
  for c in &self.contacts{
   let mut offset=0usize;
   for body in bodies.iter_mut(){
    if c.node>=offset&&c.node<offset+body.nodes.len(){
     let node=&mut body.nodes[c.node-offset];
     let vn=c.normal*node.v.dot(c.normal);
     let vt=node.v-vn;
     let max_dv=c.friction*c.lambda.max(0.0)*node.inv_mass*dt;
     let dv=if vt.length()>max_dv&&vt.length()>1e-12{
       vt.normalized()*max_dv}else{vt};
     node.v-=dv;}
    offset+=body.nodes.len();}}}
 /// updateVelocity from position change over dt.
 pub fn update_velocity(&self,bodies:&mut [SoftBodyState],
   x_old:&[Scalar],x_new:&[Scalar]){
  let mut i=0;for body in bodies{for n in &mut body.nodes{
   if n.pinned{n.v=Vec3::ZERO;}
   else if i+2<x_new.len()&&i+2<x_old.len(){
    n.v=Vec3::new(x_new[i]-x_old[i],x_new[i+1]-x_old[i+1],
      x_new[i+2]-x_old[i+2])*(1.0/self.dt);}
   i+=3;}}}
 /// addLagrangeMultiplierRHS: contact multiplier contribution to rhs.
 pub fn add_lagrange_multiplier_rhs(&self,rhs:&mut [Scalar]){
  for (i,c) in self.contacts.iter().enumerate(){
   let lambda=self.lagrange_multipliers.get(i).copied().unwrap_or(c.lambda);
   let f=c.normal*lambda;
   if c.node*3+2<rhs.len(){
    rhs[c.node*3]+=f.x;rhs[c.node*3+1]+=f.y;rhs[c.node*3+2]+=f.z;}}}
}
#[cfg(test)]
mod tests_cpp{use super::*;
 #[test]fn step_reduces_energy(){let mut body=SoftBodyState::new(1);
  body.add_node(Vec3::ZERO,0.0);body.add_node(Vec3::new(2.0,0.0,0.0),1.0);
  body.links.push(SoftLink{a:0,b:1,rest:1.0,stiffness:1.0});
  let bodies=vec![body];
  let mut obj=DeformableBackwardEulerObjective::new(0.01);
  obj.initialize(&bodies);
  let x=flatten_positions(&bodies);
  let dx=obj.compute_step(&bodies,&x);
  let x_new:Vec<Scalar>=x.iter().zip(&dx).map(|(a,b)|a+b).collect();
  assert!(obj.total_energy(&bodies,&x_new)<=obj.total_energy(&bodies,&x)+1e-9);}
}
