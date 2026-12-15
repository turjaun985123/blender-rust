//! Rust port of `extern/audaspace/src/sequence/SequenceEntry.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SequenceEntry.cpp";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: sound/property objects by id/value; 3D attenuation maths included, device handle creation not";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel { None, Inverse, InverseClamped, Linear, LinearClamped, Exponent, ExponentClamped }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType { Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale }

use std::collections::HashMap;
/// One sequenced entry: sound placed at [begin,end) seconds, with volume
/// limits, distance attenuation parameters and animated properties.
pub struct SequenceEntry {
    id: u64, sound_id: u64, begin: f64, end: f64, skip: f64, muted: bool,
    relative: bool, volume_max: f64, volume_min: f64,
    distance_max: f64, distance_ref: f64, attenuation: f64,
    cone_angle_outer: f64, cone_angle_inner: f64, cone_volume_outer: f64,
    properties: HashMap<AnimateablePropertyType,Vec<f32>>,
}
impl SequenceEntry {
    pub fn new(id:u64,sound_id:u64,begin:f64,end:f64,skip:f64)->Self{ Self{id,sound_id,begin,end,skip,
        muted:false,relative:false,volume_max:1.0,volume_min:0.0,distance_max:100.0,distance_ref:1.0,
        attenuation:1.0,cone_angle_outer:360.0,cone_angle_inner:360.0,cone_volume_outer:0.0,properties:HashMap::new()} }
    pub fn get_id(&self)->u64{ self.id }
    pub fn get_sound(&self)->u64{ self.sound_id } pub fn set_sound(&mut self,s:u64){ self.sound_id=s; }
    pub fn move_to(&mut self,begin:f64,end:f64,skip:f64){ self.begin=begin; self.end=end; self.skip=skip; }
    /// (begin,end,skip) in seconds.
    pub fn get_sound_position(&self)->(f64,f64,f64){ (self.begin,self.end,self.skip) }
    pub fn get_sound_range(&self)->(f64,f64){ (self.begin,self.end) }
    pub fn duration(&self)->f64{ (self.end-self.begin).max(0.0) }
    pub fn is_active_at(&self,t:f64)->bool{ !self.muted&&t>=self.begin&&t<self.end }
    /// Offset into the sound at sequence time t.
    pub fn sound_offset(&self,t:f64)->f64{ self.skip+(t-self.begin) }
    pub fn mute(&mut self,m:bool){ self.muted=m; } pub fn is_muted(&self)->bool{ self.muted }
    pub fn is_relative(&self)->bool{ self.relative } pub fn set_relative(&mut self,r:bool){ self.relative=r; }
    pub fn get_volume_maximum(&self)->f64{ self.volume_max } pub fn set_volume_maximum(&mut self,v:f64){ self.volume_max=v; }
    pub fn get_volume_minimum(&self)->f64{ self.volume_min } pub fn set_volume_minimum(&mut self,v:f64){ self.volume_min=v; }
    pub fn get_distance_maximum(&self)->f64{ self.distance_max } pub fn set_distance_maximum(&mut self,v:f64){ self.distance_max=v; }
    pub fn get_distance_reference(&self)->f64{ self.distance_ref } pub fn set_distance_reference(&mut self,v:f64){ self.distance_ref=v; }
    pub fn get_attenuation(&self)->f64{ self.attenuation } pub fn set_attenuation(&mut self,v:f64){ self.attenuation=v; }
    pub fn set_cone(&mut self,inner:f64,outer:f64,outer_volume:f64){ self.cone_angle_inner=inner; self.cone_angle_outer=outer; self.cone_volume_outer=outer_volume; }
    pub fn get_cone(&self)->(f64,f64,f64){ (self.cone_angle_inner,self.cone_angle_outer,self.cone_volume_outer) }
    pub fn set_anim_property(&mut self,t:AnimateablePropertyType,v:Vec<f32>){ self.properties.insert(t,v); }
    pub fn get_anim_property(&self,t:AnimateablePropertyType)->Option<&[f32]>{ self.properties.get(&t).map(|v|v.as_slice()) }
    /// Distance gain for the entry's model parameters (inverse clamped).
    pub fn distance_gain(&self,distance:f64)->f64{
        let d=distance.clamp(self.distance_ref,self.distance_max.max(self.distance_ref));
        (self.distance_ref/(self.distance_ref+self.attenuation*(d-self.distance_ref))).clamp(self.volume_min,self.volume_max)
    }
    pub fn cone_gain(&self,angle_deg:f64)->f64{
        if angle_deg<=self.cone_angle_inner/2.0 {1.0}
        else if angle_deg>=self.cone_angle_outer/2.0 {self.cone_volume_outer}
        else { let f=(angle_deg-self.cone_angle_inner/2.0)/((self.cone_angle_outer-self.cone_angle_inner)/2.0).max(1e-9);
               1.0+(self.cone_volume_outer-1.0)*f }
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn entry(){ let mut e=SequenceEntry::new(1,5,2.0,5.0,0.5);
   assert!(e.is_active_at(3.0)); assert_eq!(e.sound_offset(3.0),1.5); assert_eq!(e.duration(),3.0);
   assert!((e.distance_gain(1.0)-1.0).abs()<1e-9); assert!(e.distance_gain(50.0)<0.1);
   e.set_cone(60.0,120.0,0.0); assert_eq!(e.cone_gain(10.0),1.0); assert_eq!(e.cone_gain(90.0),0.0); } }
