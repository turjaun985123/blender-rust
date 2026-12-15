//! Rust port of `extern/audaspace/src/sequence/Sequence.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/Sequence.cpp";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel { None, Inverse, InverseClamped, Linear, LinearClamped, Exponent, ExponentClamped }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType { Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale }

use std::collections::HashMap;
/// Public sequencer sound; forwards settings to its SequenceData and
/// creates SequenceReaders. Entries/properties referenced by id/value.
pub struct Sequence {
    pub rate: f64, pub channels: usize, fps: f64, muted: bool,
    speed_of_sound: f64, doppler_factor: f64, distance_model: DistanceModel,
    entries: Vec<u64>, next_id: u64,
    reference: HashMap<(i32,AnimateablePropertyType),Vec<f32>>,
}
impl Sequence {
    pub fn new(rate:f64,channels:usize)->Self{ Self{rate,channels,fps:25.0,muted:false,speed_of_sound:343.3,
        doppler_factor:1.0,distance_model:DistanceModel::InverseClamped,entries:Vec::new(),next_id:1,reference:HashMap::new()} }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn set_specs(&mut self,r:f64,c:usize){ self.rate=r; self.channels=c; }
    pub fn get_fps(&self)->f64{ self.fps } pub fn set_fps(&mut self,f:f64){ if f>0.0 {self.fps=f;} }
    pub fn mute(&mut self,m:bool){ self.muted=m; } pub fn is_muted(&self)->bool{ self.muted }
    pub fn get_speed_of_sound(&self)->f64{ self.speed_of_sound } pub fn set_speed_of_sound(&mut self,v:f64){ self.speed_of_sound=v; }
    pub fn get_doppler_factor(&self)->f64{ self.doppler_factor } pub fn set_doppler_factor(&mut self,v:f64){ self.doppler_factor=v; }
    pub fn get_distance_model(&self)->DistanceModel{ self.distance_model } pub fn set_distance_model(&mut self,m:DistanceModel){ self.distance_model=m; }
    pub fn add(&mut self)->u64{ let id=self.next_id; self.next_id+=1; self.entries.push(id); id }
    pub fn remove(&mut self,id:u64)->bool{ let n=self.entries.len(); self.entries.retain(|&e|e!=id); self.entries.len()!=n }
    pub fn entries(&self)->&[u64]{ &self.entries }
    pub fn add_reference_anim_property(&mut self,id:i32,t:AnimateablePropertyType,v:Vec<f32>){ self.reference.insert((id,t),v); }
    pub fn set_reference_anim_property(&mut self,id:i32,t:AnimateablePropertyType,v:Vec<f32>){ self.add_reference_anim_property(id,t,v); }
    pub fn get_reference_anim_property(&self,id:i32,t:AnimateablePropertyType)->Option<&[f32]>{ self.reference.get(&(id,t)).map(|v|v.as_slice()) }
    pub fn clear_reference_anim_properties(&mut self){ self.reference.clear(); }
    pub fn create_reader(&self)->(&'static str,f64,usize){ ("SequenceReader",self.rate,self.channels) }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn seq(){ let mut s=Sequence::new(48000.0,2); let a=s.add(); assert!(s.remove(a));
   assert_eq!(s.create_reader().0,"SequenceReader"); s.set_fps(30.0); assert_eq!(s.get_fps(),30.0); } }
