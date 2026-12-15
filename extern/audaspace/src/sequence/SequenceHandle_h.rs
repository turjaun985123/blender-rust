//! Rust port of `extern/audaspace/src/sequence/SequenceHandle.h`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SequenceHandle.h";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";

/// Declaration surface of SequenceHandle: playback handle for one entry
/// on a ReadDevice, implementing IHandle/I3DHandle-style controls.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum HandleStatus { Playing, Paused, Stopped }
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vector3 { pub x:f64, pub y:f64, pub z:f64 }
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quaternion { pub w:f64, pub x:f64, pub y:f64, pub z:f64 }
impl Default for Quaternion { fn default()->Self{ Self{w:1.0,x:0.0,y:0.0,z:0.0} } }
pub trait IHandle {
    fn pause(&mut self); fn resume(&mut self); fn stop(&mut self);
    fn get_status(&self)->HandleStatus; fn get_position(&self)->f64;
    fn set_volume(&mut self,v:f64); fn get_volume(&self)->f64;
    fn set_pitch(&mut self,p:f64); fn get_pitch(&self)->f64;
    fn set_loop_count(&mut self,n:i32); fn get_loop_count(&self)->i32;
}
pub trait I3DHandle: IHandle {
    fn set_location(&mut self,v:Vector3); fn get_location(&self)->Vector3;
    fn set_velocity(&mut self,v:Vector3); fn get_velocity(&self)->Vector3;
    fn set_orientation(&mut self,q:Quaternion); fn get_orientation(&self)->Quaternion;
    fn set_relative(&mut self,r:bool); fn is_relative(&self)->bool;
    fn set_volume_maximum(&mut self,v:f64); fn set_volume_minimum(&mut self,v:f64);
    fn set_distance_maximum(&mut self,v:f64); fn set_distance_reference(&mut self,v:f64);
    fn set_attenuation(&mut self,v:f64);
    fn set_cone_angle_outer(&mut self,v:f64); fn set_cone_angle_inner(&mut self,v:f64);
    fn set_cone_volume_outer(&mut self,v:f64);
}
/// Identity of the entry/device a handle is bound to.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct SequenceHandleRef { pub entry_id: u64, pub device_id: u64 }
#[cfg(test)] mod tests { use super::*;
 #[test] fn types(){ assert_eq!(Quaternion::default().w,1.0);
   assert_eq!(SequenceHandleRef{entry_id:1,device_id:2}.entry_id,1); } }
