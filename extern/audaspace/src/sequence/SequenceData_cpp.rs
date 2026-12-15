//! Rust port of `extern/audaspace/src/sequence/SequenceData.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SequenceData.cpp";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written-partial: entry/property objects represented by ids and value maps, not shared_ptr graph";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel { None, Inverse, InverseClamped, Linear, LinearClamped, Exponent, ExponentClamped }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType { Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale }

use std::collections::HashMap;
/// Shared data behind a Sequence: specs, fps, 3D settings, entries,
/// animated and reference properties.
pub struct SequenceData {
    pub rate: f64, pub channels: usize, fps: f64, muted: bool,
    speed_of_sound: f64, doppler_factor: f64, distance_model: DistanceModel,
    entries: Vec<u64>, properties: HashMap<AnimateablePropertyType,Vec<f32>>,
    reference: HashMap<(i32,AnimateablePropertyType),Vec<f32>>, next_id: u64,
}
impl Default for SequenceData { fn default()->Self{ Self::new(48000.0,2) } }
impl SequenceData {
    pub fn new(rate:f64,channels:usize)->Self{ Self{rate,channels,fps:25.0,muted:false,
        speed_of_sound:343.3,doppler_factor:1.0,distance_model:DistanceModel::InverseClamped,
        entries:Vec::new(),properties:HashMap::new(),reference:HashMap::new(),next_id:1} }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn set_specs(&mut self,rate:f64,channels:usize){ self.rate=rate; self.channels=channels; }
    pub fn get_fps(&self)->f64{ self.fps } pub fn set_fps(&mut self,f:f64){ if f>0.0 {self.fps=f;} }
    pub fn mute(&mut self,m:bool){ self.muted=m; } pub fn is_muted(&self)->bool{ self.muted }
    pub fn get_speed_of_sound(&self)->f64{ self.speed_of_sound }
    pub fn set_speed_of_sound(&mut self,v:f64){ self.speed_of_sound=v; }
    pub fn get_doppler_factor(&self)->f64{ self.doppler_factor }
    pub fn set_doppler_factor(&mut self,v:f64){ self.doppler_factor=v; }
    pub fn get_distance_model(&self)->DistanceModel{ self.distance_model }
    pub fn set_distance_model(&mut self,m:DistanceModel){ self.distance_model=m; }
    pub fn add(&mut self)->u64{ let id=self.next_id; self.next_id+=1; self.entries.push(id); id }
    pub fn remove(&mut self,id:u64)->bool{ let n=self.entries.len(); self.entries.retain(|&e|e!=id); self.entries.len()!=n }
    pub fn entries(&self)->&[u64]{ &self.entries }
    pub fn set_anim_property(&mut self,t:AnimateablePropertyType,v:Vec<f32>){ self.properties.insert(t,v); }
    pub fn get_anim_property(&self,t:AnimateablePropertyType)->Option<&[f32]>{ self.properties.get(&t).map(|v|v.as_slice()) }
    pub fn set_reference_anim_property(&mut self,id:i32,t:AnimateablePropertyType,v:Vec<f32>){ self.reference.insert((id,t),v); }
    pub fn get_reference_anim_property(&self,id:i32,t:AnimateablePropertyType)->Option<&[f32]>{ self.reference.get(&(id,t)).map(|v|v.as_slice()) }
    pub fn clear_reference_anim_properties(&mut self){ self.reference.clear(); }
    /// Frame number at time t seconds.
    pub fn frame_at(&self,t:f64)->i32{ (t*self.fps) as i32 }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn data(){ let mut d=SequenceData::default(); let a=d.add(); let b=d.add();
   assert_ne!(a,b); assert!(d.remove(a)); assert_eq!(d.entries(),&[b]);
   d.set_fps(24.0); assert_eq!(d.frame_at(2.0),48); d.mute(true); assert!(d.is_muted()); } }
