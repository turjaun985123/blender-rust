//! Rust port of `extern/mantaflow/preprocessed/turbulencepart.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/turbulencepart.cpp";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial: WaveletNoiseField sampling, FlagGrid/kGrid interpolation and TBB kernel launch unported (callbacks stand in)";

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
pub struct TurbulenceParticleData{pub pos:Vec3,pub color:Vec3,pub tex0:Vec3,pub tex1:Vec3,pub flag:i32}
pub fn hsv2rgb(h:f32,s:f32,v:f32)->Vec3{
 let i=(h*6.0).floor() as i32;let f=h*6.0-i as f32;
 let p=v*(1.0-s);let q=v*(1.0-f*s);let t=v*(1.0-(1.0-f)*s);
 match i.rem_euclid(6){0=>Vec3::new(v,t,p),1=>Vec3::new(q,v,p),2=>Vec3::new(p,v,t),
  3=>Vec3::new(p,q,v),4=>Vec3::new(t,p,v),_=>Vec3::new(v,p,q)}}
/// Deterministic RandomStream stand-in (seed 34894231 upstream in seed()).
pub struct RandomStream{state:u64}
impl RandomStream{
 pub fn new(seed:u64)->Self{Self{state:seed|1}}
 pub fn next_f32(&mut self)->f32{self.state^=self.state<<13;self.state^=self.state>>7;self.state^=self.state<<17;
  (self.state>>40) as f32/(1u64<<24) as f32}
 pub fn range(&mut self,lo:f32,hi:f32)->f32{lo+self.next_f32()*(hi-lo)}
}
#[derive(Clone,Debug,Default)]
pub struct TurbulenceParticleSystem{pub name:String,pub particles:Vec<TurbulenceParticleData>,pub noise_seed:u64}
impl TurbulenceParticleSystem{
 pub fn new(noise_seed:u64)->Self{Self{noise_seed,..Default::default()}}
 pub fn clone_system(&self)->Self{let mut c=self.clone();c.compress();c}
 pub fn compress(&mut self){self.particles.retain(|p|p.flag>=0);}
 pub fn seed(&mut self,center:Vec3,extent:Vec3,is_inside:&dyn Fn(Vec3)->bool,num:usize){
  let mut rand=RandomStream::new(34_894_231);
  let p0=center-extent*0.5;
  for _ in 0..num{
   // rejection-sample inside the shape, bounded attempts per particle
   for _ in 0..64{
    let p=Vec3::new(rand.range(p0.x,p0.x+extent.x),rand.range(p0.y,p0.y+extent.y),rand.range(p0.z,p0.z+extent.z));
    if is_inside(p){let z=if extent.z>0.0{(p.z-p0.z)/extent.z}else{0.0};
     self.particles.push(TurbulenceParticleData{pos:p,color:hsv2rgb(z,0.85,1.0),tex0:p,tex1:p,flag:0});break;}}}}
 pub fn reset_tex_coords(&mut self,num:usize,inflow:Vec3){
  if num==0{return;}
  let n=self.particles.len();
  for (i,p) in self.particles.iter_mut().enumerate(){
   p.tex0=p.pos;p.tex1=p.pos+inflow*(i as f32/n.max(1) as f32);}}
 pub fn delete_in_obstacle(&mut self,flag_at:&dyn Fn(Vec3)->bool){
  self.particles.retain(|p|!flag_at(p.pos));}
 pub fn synthesize(&mut self,alpha:f32,dt:f32,scale:f32,inv_l0:f32,kmin:f32,
                   k_at:&dyn Fn(Vec3)->f32,noise_at:&dyn Fn(Vec3)->Vec3){
  let mut kernel=KnSynthesizeTurbulence{alpha,dt,scale,inv_l0,kmin};
  kernel.run(&mut self.particles,k_at,noise_at);}
}
pub struct KnSynthesizeTurbulence{pub alpha:f32,pub dt:f32,pub scale:f32,pub inv_l0:f32,pub kmin:f32}
impl KnSynthesizeTurbulence{
 pub const PERSISTENCE:f32=0.56123;
 pub fn op(&self,p:&mut TurbulenceParticleData,k_at:&dyn Fn(Vec3)->f32,noise_at:&dyn Fn(Vec3)->Vec3){
  let pos=p.pos;
  let k2=k_at(pos)-self.kmin;
  let ks=if k2<0.0{0.0}else{k2.sqrt()};
  let amplitude=self.scale*ks;
  let n=noise_at(pos*self.inv_l0);
  // blend texture coords toward advected position with persistence
  let target=pos+n*amplitude*self.dt;
  p.tex1=p.tex1*Self::PERSISTENCE+target*(1.0-Self::PERSISTENCE);
  p.pos=pos+(target-pos)*self.alpha.clamp(0.0,1.0);
  p.tex0=p.pos;}
 pub fn run(&mut self,particles:&mut [TurbulenceParticleData],k_at:&dyn Fn(Vec3)->f32,noise_at:&dyn Fn(Vec3)->Vec3){
  for p in particles{self.op(p,k_at,noise_at);}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn seed_and_synthesize(){let mut s=TurbulenceParticleSystem::new(7);
  s.seed(Vec3::splat(5.0),Vec3::splat(10.0),&|_|true,20);assert_eq!(s.particles.len(),20);
  let before=s.particles[0].pos;
  s.synthesize(1.0,0.1,1.0,10.0,0.0,&|_|1.0,&|_|Vec3::new(1.0,0.0,0.0));
  assert!(s.particles[0].pos.x>before.x);}
 #[test] fn zero_k_no_motion(){let mut s=TurbulenceParticleSystem::new(0);
  s.particles.push(TurbulenceParticleData{pos:Vec3::ZERO,..Default::default()});
  s.synthesize(1.0,1.0,1.0,1.0,5.0,&|_|0.0,&|_|Vec3::splat(9.0));
  assert_eq!(s.particles[0].pos,Vec3::ZERO);}
}
