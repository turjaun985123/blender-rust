//! Rust port of `extern/mantaflow/preprocessed/vortexpart.h` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/vortexpart.h";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written-partial: PbClass/Python wrappers and Mesh/ParticleSystem base integration unported";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IntegrationMode{IntEuler=0,IntRK2=1,IntRK4=2}
pub const INT_RK4:i32=2;
#[derive(Clone,Copy,Debug)]
pub struct VortexParticleData{pub pos:Vec3,pub vorticity:Vec3,pub sigma:f32,pub flag:i32}
impl Default for VortexParticleData{
 fn default()->Self{Self{pos:Vec3::ZERO,vorticity:Vec3::ZERO,sigma:0.0,flag:0}}}
impl VortexParticleData{
 pub fn new(pos:Vec3,vorticity:Vec3,sigma:f32)->Self{Self{pos,vorticity,sigma,flag:0}}
 pub fn system_type()->&'static str{"Vortex"}
}
#[derive(Clone,Debug,Default)]
pub struct VortexParticleSystem{pub name:String,pub particles:Vec<VortexParticleData>}
impl VortexParticleSystem{
 pub fn new()->Self{Self::default()}
 pub fn py_size(&self)->usize{self.particles.len()}
 pub fn clear(&mut self){self.particles.clear();}
 pub fn clone_system(&self)->Self{self.clone()}
 /// Velocity induced at `p` by all vortex particles (regularised Biot-Savart).
 pub fn velocity_at(&self,p:Vec3,scale:f32)->Vec3{vortex_kernel(p,&self.particles,scale)}
 pub fn advect_self(&mut self,scale:f32,mode:IntegrationMode,dt:f32){
  let snapshot=self.particles.clone();
  for part in &mut self.particles{
   part.pos=integrate(part.pos,dt,mode,&|q|vortex_kernel(q,&snapshot,scale));}}
 pub fn apply_to_mesh(&self,nodes:&mut [Vec3],scale:f32,mode:IntegrationMode,dt:f32){
  for n in nodes.iter_mut(){*n=integrate(*n,dt,mode,&|q|self.velocity_at(q,scale));}}
}
pub fn vortex_kernel(p:Vec3,vp:&[VortexParticleData],scale:f32)->Vec3{
 let mut u=Vec3::ZERO;
 for v in vp{
  let r=p-v.pos;let rlen2=r.norm2();let sigma2=v.sigma*v.sigma;
  if rlen2<1e-12{continue;}
  let denom=(rlen2+sigma2).powf(1.5);
  u=u+v.vorticity.cross(r)*(scale/denom);}
 u}
pub fn integrate(p:Vec3,dt:f32,mode:IntegrationMode,vel:&dyn Fn(Vec3)->Vec3)->Vec3{
 match mode{
  IntegrationMode::IntEuler=>p+vel(p)*dt,
  IntegrationMode::IntRK2=>{let k1=vel(p);p+vel(p+k1*(dt*0.5))*dt}
  IntegrationMode::IntRK4=>{
   let k1=vel(p);let k2=vel(p+k1*(dt*0.5));let k3=vel(p+k2*(dt*0.5));let k4=vel(p+k3*dt);
   p+(k1+k2*2.0+k3*2.0+k4)*(dt/6.0)}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn kernel_perpendicular(){let vp=[VortexParticleData::new(Vec3::ZERO,Vec3::new(0.0,0.0,1.0),0.1)];
  let u=vortex_kernel(Vec3::new(1.0,0.0,0.0),&vp,1.0);assert!(u.y>0.0);assert!(u.x.abs()<1e-6);}
 #[test] fn advect_moves(){let mut s=VortexParticleSystem::new();
  s.particles.push(VortexParticleData::new(Vec3::ZERO,Vec3::new(0.0,0.0,1.0),0.5));
  s.particles.push(VortexParticleData::new(Vec3::new(2.0,0.0,0.0),Vec3::new(0.0,0.0,1.0),0.5));
  let y=s.particles[1].pos.y;s.advect_self(1.0,IntegrationMode::IntRK4,0.1);
  assert!(s.particles[1].pos.y>y);}
}
