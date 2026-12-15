//! Rust conversion of upstream Blender file `intern/cycles/util/profiling.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/profiling.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: background sampling worker thread; sampling is explicit";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u32)]
pub enum ProfilingEvent{ Unknown=0,
 RaySetup=1,
 IntersectClosest=2,
 IntersectSubsurface=3,
 IntersectShadow=4,
 IntersectVolumeStack=5,
 IntersectDedicatedLight=6,
 ShadeSurfaceSetup=7,
 ShadeSurfaceEval=8,
 ShadeSurfaceDirectLight=9,
 ShadeSurfaceIndirectLight=10,
 ShadeSurfaceAo=11,
 ShadeSurfacePasses=12,
 ShadeDedicatedLight=13,
 ShadeVolumeSetup=14,
 ShadeVolumeIntegrate=15,
 ShadeVolumeDirectLight=16,
 ShadeVolumeIndirectLight=17,
 ShadeShadowSetup=18,
 ShadeShadowSurface=19,
 ShadeShadowVolume=20,
 ShadeLightSetup=21,
 ShadeLightEval=22, NumEvents=23 }
pub const PROFILING_NUM_EVENTS:usize=23;
#[derive(Clone,Debug,Default)] pub struct ProfilingState{
 pub event:u32,pub shader:i32,pub object:i32,pub active:bool,
 pub shader_hits:Vec<u64>,pub object_hits:Vec<u64>}
impl ProfilingState{pub fn new()->Self{Self{shader:-1,object:-1,..Default::default()}}}
#[derive(Default)] pub struct Profiler{
 pub event_samples:Vec<u64>,pub shader_samples:Vec<u64>,pub object_samples:Vec<u64>,
 pub shader_hits:Vec<u64>,pub object_hits:Vec<u64>,pub running:bool}
impl Profiler{
 pub fn new()->Self{Self::default()}
 pub fn reset(&mut self,num_shaders:usize,num_objects:usize){
  self.event_samples=vec![0;PROFILING_NUM_EVENTS];
  self.shader_samples=vec![0;num_shaders]; self.object_samples=vec![0;num_objects];
  self.shader_hits=vec![0;num_shaders]; self.object_hits=vec![0;num_objects];}
 pub fn start(&mut self){self.running=true;}
 pub fn stop(&mut self){self.running=false;}
 pub fn active(&self)->bool{self.running}
 pub fn sample(&mut self,state:&ProfilingState){
  if !self.running||!state.active{return;}
  if (state.event as usize)<self.event_samples.len(){self.event_samples[state.event as usize]+=1;}
  if state.shader>=0&&(state.shader as usize)<self.shader_samples.len(){self.shader_samples[state.shader as usize]+=1;}
  if state.object>=0&&(state.object as usize)<self.object_samples.len(){self.object_samples[state.object as usize]+=1;}}
 pub fn get_event(&self,event:ProfilingEvent)->u64{self.event_samples.get(event as usize).copied().unwrap_or(0)}
 pub fn get_shader(&self,shader:i32)->Option<(u64,u64)>{
  if shader<0{return None;} let i=shader as usize;
  Some((*self.shader_samples.get(i)?,*self.shader_hits.get(i)?))}
 pub fn get_object(&self,object:i32)->Option<(u64,u64)>{
  if object<0{return None;} let i=object as usize;
  Some((*self.object_samples.get(i)?,*self.object_hits.get(i)?))}
}
pub struct ProfilingHelper<'a>{state:&'a mut ProfilingState,previous_event:u32}
impl<'a> ProfilingHelper<'a>{
 pub fn new(state:&'a mut ProfilingState,event:ProfilingEvent)->Self{
  let previous_event=state.event; state.event=event as u32; Self{state,previous_event}}
 pub fn set_event(&mut self,event:ProfilingEvent){self.state.event=event as u32;}
 pub fn set_shader(&mut self,object:i32,shader:i32){
  if self.state.active{self.state.shader=shader;self.state.object=object;
   if shader>=0&&(shader as usize)<self.state.shader_hits.len(){self.state.shader_hits[shader as usize]+=1;}
   if object>=0&&(object as usize)<self.state.object_hits.len(){self.state.object_hits[object as usize]+=1;}}}
}
impl Drop for ProfilingHelper<'_>{fn drop(&mut self){self.state.event=self.previous_event;self.state.shader=-1;self.state.object=-1;}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut p=Profiler::new();p.reset(2,2);p.start();
 let mut s=ProfilingState::new();s.active=true;s.shader_hits=vec![0;2];s.object_hits=vec![0;2];
 {let mut h=ProfilingHelper::new(&mut s,ProfilingEvent::RaySetup);h.set_shader(0,1);}
 assert_eq!(s.event,0);}}
