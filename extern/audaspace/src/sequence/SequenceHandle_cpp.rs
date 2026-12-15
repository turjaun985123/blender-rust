//! Rust port of `extern/audaspace/src/sequence/SequenceHandle.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SequenceHandle.cpp";
pub const ORIGINAL_LINES: u32 = 278;
pub const STATUS: &str = "written-partial: ReadDevice/I3DHandle device forwarding represented as state; no live device";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum HandleStatus { Playing, Paused, Stopped }
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vector3 { pub x:f64, pub y:f64, pub z:f64 }
/// Playback handle for a sequence entry: start/stop/update/seek plus
/// IHandle/I3DHandle control state. `compare` orders handles by entry id
/// (upstream orders by entry pointer for the reader's handle set).
pub struct SequenceHandle {
    pub entry_id: u64, status: HandleStatus, position: f64, // seconds in entry
    volume: f64, pitch: f64, panning: f64, loop_count: i32,
    location: Vector3, velocity: Vector3, relative: bool,
    volume_max: f64, volume_min: f64, distance_max: f64, distance_ref: f64,
    attenuation: f64, cone_outer: f64, cone_inner: f64, cone_volume_outer: f64,
    begin: f64, end: f64,
}
impl SequenceHandle {
    pub fn new(entry_id:u64,begin:f64,end:f64)->Self{ Self{entry_id,status:HandleStatus::Stopped,position:begin,
        volume:1.0,pitch:1.0,panning:0.0,loop_count:0,location:Vector3::default(),velocity:Vector3::default(),
        relative:false,volume_max:1.0,volume_min:0.0,distance_max:100.0,distance_ref:1.0,attenuation:1.0,
        cone_outer:360.0,cone_inner:360.0,cone_volume_outer:0.0,begin,end} }
    pub fn compare(&self,other:&Self)->std::cmp::Ordering{ self.entry_id.cmp(&other.entry_id) }
    pub fn start(&mut self,position:f64){ self.position=position; self.status=HandleStatus::Playing; }
    pub fn stop(&mut self){ self.status=HandleStatus::Stopped; }
    pub fn pause(&mut self){ if self.status==HandleStatus::Playing {self.status=HandleStatus::Paused;} }
    pub fn resume(&mut self){ if self.status==HandleStatus::Paused {self.status=HandleStatus::Playing;} }
    pub fn get_status(&self)->HandleStatus{ self.status }
    pub fn seek(&mut self,position:f64){ self.position=position.clamp(self.begin,self.end); }
    pub fn get_position(&self)->f64{ self.position }
    /// Advance by dt seconds (scaled by pitch); stops at entry end unless looping.
    pub fn update(&mut self,dt:f64){
        if self.status!=HandleStatus::Playing {return;}
        self.position+=dt*self.pitch;
        if self.position>=self.end {
            if self.loop_count!=0 { if self.loop_count>0 {self.loop_count-=1;} self.position=self.begin+(self.position-self.end); }
            else { self.position=self.end; self.status=HandleStatus::Stopped; }
        }
    }
    pub fn update_position(&mut self,position:f64){ self.seek(position); }
    pub fn set_volume(&mut self,v:f64){ self.volume=v.clamp(self.volume_min,self.volume_max); }
    pub fn get_volume(&self)->f64{ self.volume }
    pub fn set_pitch(&mut self,p:f64){ self.pitch=p; } pub fn get_pitch(&self)->f64{ self.pitch }
    pub fn set_panning(&mut self,p:f64){ self.panning=p.clamp(-1.0,1.0); } pub fn get_panning(&self)->f64{ self.panning }
    pub fn set_loop_count(&mut self,n:i32){ self.loop_count=n; } pub fn get_loop_count(&self)->i32{ self.loop_count }
    pub fn set_location(&mut self,v:Vector3){ self.location=v; } pub fn get_location(&self)->Vector3{ self.location }
    pub fn set_velocity(&mut self,v:Vector3){ self.velocity=v; } pub fn get_velocity(&self)->Vector3{ self.velocity }
    pub fn set_relative(&mut self,r:bool){ self.relative=r; } pub fn is_relative(&self)->bool{ self.relative }
    pub fn set_volume_maximum(&mut self,v:f64){ self.volume_max=v; }
    pub fn set_volume_minimum(&mut self,v:f64){ self.volume_min=v; }
    pub fn set_distance_maximum(&mut self,v:f64){ self.distance_max=v; }
    pub fn set_distance_reference(&mut self,v:f64){ self.distance_ref=v; }
    pub fn set_attenuation(&mut self,v:f64){ self.attenuation=v; }
    pub fn set_cone_angle_outer(&mut self,v:f64){ self.cone_outer=v; }
    pub fn set_cone_angle_inner(&mut self,v:f64){ self.cone_inner=v; }
    pub fn set_cone_volume_outer(&mut self,v:f64){ self.cone_volume_outer=v; }
    pub fn cone(&self)->(f64,f64,f64){ (self.cone_inner,self.cone_outer,self.cone_volume_outer) }
    pub fn distance_params(&self)->(f64,f64,f64){ (self.distance_ref,self.distance_max,self.attenuation) }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn playback(){ let mut h=SequenceHandle::new(1,0.0,2.0); h.start(0.0);
   h.update(1.0); assert_eq!(h.get_position(),1.0); h.update(2.0);
   assert_eq!(h.get_status(),HandleStatus::Stopped);
   h.set_loop_count(1); h.start(1.5); h.update(1.0); assert_eq!(h.get_status(),HandleStatus::Playing); } }
