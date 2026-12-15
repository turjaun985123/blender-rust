//! Rust port of `extern/mantaflow/preprocessed/turbulencepart.h` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/turbulencepart.h";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written-partial: PbClass/Python wrappers and ParticleSystem<T> base integration unported";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SystemType{Generic,Turbulence,Vortex}
#[derive(Clone,Copy,Debug)]
pub struct TurbulenceParticleData{pub pos:Vec3,pub color:Vec3,pub tex0:Vec3,pub tex1:Vec3,pub flag:i32}
impl Default for TurbulenceParticleData{
 fn default()->Self{Self{pos:Vec3::ZERO,color:Vec3::splat(1.0),tex0:Vec3::ZERO,tex1:Vec3::ZERO,flag:0}}}
impl TurbulenceParticleData{
 pub fn new(pos:Vec3,color:Vec3)->Self{Self{pos,color,..Default::default()}}
 pub fn system_type()->SystemType{SystemType::Turbulence}
}
#[derive(Clone,Debug,Default)]
pub struct TurbulenceParticleSystem{
 pub name:String,pub particles:Vec<TurbulenceParticleData>,
 pub noise_seed:u64, // stands in for WaveletNoiseField reference
}
impl TurbulenceParticleSystem{
 pub fn new(noise_seed:u64)->Self{Self{noise_seed,..Default::default()}}
 pub fn py_size(&self)->usize{self.particles.len()}
 pub fn clear(&mut self){self.particles.clear();}
 pub fn clone_system(&self)->Self{self.clone()}
 pub fn set_pos(&mut self,i:usize,p:Vec3){if let Some(x)=self.particles.get_mut(i){x.pos=p;}}
 pub fn get_pos(&self,i:usize)->Option<Vec3>{self.particles.get(i).map(|x|x.pos)}
 pub fn reset_tex_coords(&mut self,num:usize,inflow:Vec3){
  if num==0{return;}
  for (i,p) in self.particles.iter_mut().enumerate(){
   let t=i as f32/num.max(1) as f32;
   p.tex0=p.pos;p.tex1=p.pos+inflow*t;}}
 pub fn delete_in_obstacle(&mut self,is_obstacle:&dyn Fn(Vec3)->bool){
  self.particles.retain(|p|!is_obstacle(p.pos));}
 /// Seed `num` particles inside a shape given by center/extent/is_inside.
 pub fn seed(&mut self,center:Vec3,extent:Vec3,is_inside:&dyn Fn(Vec3)->bool,num:usize){
  let mut state:u64=34_894_231;
  let mut rnd=move||{state^=state<<13;state^=state>>7;state^=state<<17;(state>>40) as f32/(1u64<<24) as f32};
  let p0=center-extent*0.5;let mut placed=0;let mut guard=0;
  while placed<num&&guard<num*100+100{guard+=1;
   let p=Vec3::new(p0.x+rnd()*extent.x,p0.y+rnd()*extent.y,p0.z+rnd()*extent.z);
   if is_inside(p){let z=if extent.z>0.0{(p.z-p0.z)/extent.z}else{0.0};
    let mut d=TurbulenceParticleData::new(p,hsv2rgb(z,0.8,1.0));d.tex0=p;d.tex1=p;
    self.particles.push(d);placed+=1;}}}
 pub fn synthesize(&mut self,switch_length:f32,l0:f32,scale:f32,inflow_bias:Vec3,
                   k_at:&dyn Fn(Vec3)->f32,noise_at:&dyn Fn(Vec3)->Vec3,dt:f32){
  let alpha=if switch_length>0.0{(dt/switch_length).clamp(0.0,1.0)}else{1.0};
  let inv_l0=if l0>0.0{1.0/l0}else{0.0};
  for p in &mut self.particles{
   let ks=(k_at(p.pos)).max(0.0).sqrt();
   let amp=scale*ks;
   let n=noise_at(p.pos*inv_l0);
   p.pos=p.pos+(n*amp+inflow_bias)*dt*alpha.max(0.001);
   p.tex1=p.tex1+(n*amp)*dt;}}
}
pub fn hsv2rgb(h:f32,s:f32,v:f32)->Vec3{
 let i=(h*6.0).floor() as i32;let f=h*6.0-i as f32;
 let p=v*(1.0-s);let q=v*(1.0-f*s);let t=v*(1.0-(1.0-f)*s);
 match i.rem_euclid(6){0=>Vec3::new(v,t,p),1=>Vec3::new(q,v,p),2=>Vec3::new(p,v,t),
  3=>Vec3::new(p,q,v),4=>Vec3::new(t,p,v),_=>Vec3::new(v,p,q)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn seed_inside_box(){let mut s=TurbulenceParticleSystem::new(1);
  s.seed(Vec3::splat(5.0),Vec3::splat(10.0),&|_|true,50);assert_eq!(s.py_size(),50);}
 #[test] fn hsv_primary(){assert_eq!(hsv2rgb(0.0,1.0,1.0),Vec3::new(1.0,0.0,0.0));}
 #[test] fn delete_obstacle(){let mut s=TurbulenceParticleSystem::new(0);
  s.particles.push(TurbulenceParticleData::new(Vec3::ZERO,Vec3::ZERO));
  s.delete_in_obstacle(&|p|p.x<1.0);assert_eq!(s.py_size(),0);}
}
