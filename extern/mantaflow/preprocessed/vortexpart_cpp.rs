//! Rust port of `extern/mantaflow/preprocessed/vortexpart.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/vortexpart.cpp";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: TBB kernel launch and Mesh node channel access unported (node slices stand in)";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm2(self)->f32{self.dot(self)}
 pub fn norm(self)->f32{self.norm2().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n>0.0{self*(1.0/n)}else{Self::ZERO}}
 pub fn is_finite(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}

#[derive(Clone,Copy,Debug,Default)]
pub struct VortexParticleData{pub pos:Vec3,pub vorticity:Vec3,pub sigma:f32,pub flag:i32}
/// Regularised vortex kernel: filament-segment style falloff with core sigma.
pub fn vortex_kernel(p:Vec3,vp:&[VortexParticleData],scale:f32)->Vec3{
 let mut u=Vec3::ZERO;
 for v in vp{
  let r=p-v.pos;let rlen2=r.norm2();let sigma2=v.sigma*v.sigma;
  let vort_norm=v.vorticity.normalized();
  let strength=v.vorticity.norm()*scale;
  if strength==0.0||rlen2<1e-12{continue;}
  let rlen=rlen2.sqrt();
  let z=r.dot(vort_norm);
  let e_phi=r.cross(vort_norm)/rlen;
  let rho2=(rlen2-z*z).max(0.0);
  // smooth core: rises ~rho inside sigma, decays ~1/rho outside
  let vortex=strength*rho2.sqrt()/(rho2+sigma2).max(1e-12);
  u=u+e_phi*(-vortex);}
 u}
pub struct KnVpAdvectMesh{pub scale:f32}
impl KnVpAdvectMesh{
 pub fn op(&self,node:&mut Vec3,vp:&[VortexParticleData],dt:f32){
  *node=*node+vortex_kernel(*node,vp,self.scale)*dt;}
 pub fn run(&self,nodes:&mut [Vec3],vp:&[VortexParticleData],dt:f32)->Vec<Vec3>{
  let mut u=Vec::with_capacity(nodes.len());
  for n in nodes.iter_mut(){let v=vortex_kernel(*n,vp,self.scale);u.push(v);*n=*n+v*dt;}
  u}
}
pub struct KnVpAdvectSelf{pub scale:f32}
impl KnVpAdvectSelf{
 pub fn op(&self,idx:usize,vp:&[VortexParticleData],u:&mut [Vec3]){
  u[idx]=vortex_kernel(vp[idx].pos,vp,self.scale);}
 pub fn run(&self,vp:&mut [VortexParticleData],dt:f32)->Vec<Vec3>{
  let snapshot:Vec<_>=vp.to_vec();
  let mut u=vec![Vec3::ZERO;vp.len()];
  for i in 0..vp.len(){self.op(i,&snapshot,&mut u);}
  for (p,v) in vp.iter_mut().zip(&u){p.pos=p.pos+*v*dt;}
  u}
}
#[derive(Clone,Debug,Default)]
pub struct VortexParticleSystem{pub name:String,pub particles:Vec<VortexParticleData>}
impl VortexParticleSystem{
 pub fn new()->Self{Self::default()}
 pub fn clone_system(&self)->Self{self.clone()}
 pub fn advect_self(&mut self,scale:f32,dt:f32){
  KnVpAdvectSelf{scale}.run(&mut self.particles,dt);}
 pub fn apply_to_mesh(&self,nodes:&mut [Vec3],scale:f32,dt:f32){
  KnVpAdvectMesh{scale}.run(nodes,&self.particles,dt);}
}
#[cfg(test)] mod tests{use super::*;
 fn sys()->VortexParticleSystem{let mut s=VortexParticleSystem::new();
  s.particles.push(VortexParticleData{pos:Vec3::ZERO,vorticity:Vec3::new(0.0,0.0,2.0),sigma:0.2,flag:0});s}
 #[test] fn mesh_advects_tangentially(){let s=sys();let mut nodes=[Vec3::new(1.0,0.0,0.0)];
  s.apply_to_mesh(&mut nodes,1.0,0.1);assert!(nodes[0].y.abs()>0.0);assert!((nodes[0].x-1.0).abs()<1e-5);}
 #[test] fn self_single_stationary(){let mut s=sys();s.advect_self(1.0,1.0);
  assert_eq!(s.particles[0].pos,Vec3::ZERO);}
 #[test] fn far_field_decays(){let s=sys();
  let near=vortex_kernel(Vec3::new(0.5,0.0,0.0),&s.particles,1.0).norm();
  let far=vortex_kernel(Vec3::new(5.0,0.0,0.0),&s.particles,1.0).norm();
  assert!(far<near);}
}
