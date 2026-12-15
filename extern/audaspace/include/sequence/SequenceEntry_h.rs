//! Rust port of `extern/audaspace/include/sequence/SequenceEntry.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/SequenceEntry.h";
pub const ORIGINAL_LINES: u32 = 337;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel{Invalid,Inverse,InverseClamped,Linear,LinearClamped,Exponential,ExponentialClamped}
impl DistanceModel{pub fn gain(self,distance:f32,reference:f32,max:f32,attenuation:f32)->f32{
 let d=distance.max(0.0);let r=reference.max(f32::EPSILON);
 match self{Self::Invalid=>1.0,
  Self::Inverse=>r/(r+attenuation*(d-r).max(0.0)),
  Self::InverseClamped=>{let dc=d.clamp(r,max.max(r));r/(r+attenuation*(dc-r))}
  Self::Linear=>(1.0-attenuation*(d-r)/(max-r).max(f32::EPSILON)).clamp(0.0,1.0),
  Self::LinearClamped=>{let dc=d.clamp(r,max.max(r));(1.0-attenuation*(dc-r)/(max-r).max(f32::EPSILON)).clamp(0.0,1.0)}
  Self::Exponential=>(d.max(r)/r).powf(-attenuation),
  Self::ExponentialClamped=>(d.clamp(r,max.max(r))/r).powf(-attenuation)}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType{Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale}

/// One placed sound in a sequence with spatialisation parameters.
#[derive(Clone,Debug)] pub struct SequenceEntry{status:i32,pos_status:i32,sound_status:i32,id:i32,
 sound_id:u64,begin:f64,end:f64,skip:f64,muted:bool,relative:bool,
 volume_max:f32,volume_min:f32,distance_max:f32,distance_reference:f32,attenuation:f32,
 cone_angle_outer:f32,cone_angle_inner:f32,cone_volume_outer:f32,
 pub volume:f32,pub panning:f32,pub pitch:f32,pub location:[f32;3],pub orientation:[f32;4]}
impl SequenceEntry{pub fn new(sound_id:u64,begin:f64,end:f64,skip:f64,id:i32)->Self{Self{status:0,pos_status:0,
  sound_status:0,id,sound_id,begin,end,skip,muted:false,relative:false,volume_max:1.0,volume_min:0.0,
  distance_max:3.4028235e38,distance_reference:1.0,attenuation:1.0,cone_angle_outer:360.0,
  cone_angle_inner:360.0,cone_volume_outer:0.0,volume:1.0,panning:0.0,pitch:1.0,
  location:[0.0;3],orientation:[1.0,0.0,0.0,0.0]}}
 pub fn get_sound(&self)->u64{self.sound_id}
 pub fn set_sound(&mut self,s:u64){self.sound_id=s;self.sound_status+=1;}
 pub fn move_to(&mut self,begin:f64,end:f64,skip:f64){self.begin=begin;self.end=end;self.skip=skip;self.pos_status+=1;}
 pub fn range(&self)->(f64,f64,f64){(self.begin,self.end,self.skip)}
 /// Overlap of [begin,end) with query range, mapped into sound time.
 pub fn get_sound_range(&self,begin:f64,end:f64)->Option<(f64,f64)>{let b=begin.max(self.begin);let e=end.min(self.end);
  if e<=b{None}else{Some((self.skip+(b-self.begin),self.skip+(e-self.begin)))}}
 pub fn get_sound_position(&self,position:f64)->f64{self.skip+(position-self.begin)}
 pub fn is_muted(&self)->bool{self.muted} pub fn mute(&mut self,m:bool){self.muted=m;}
 pub fn get_id(&self)->i32{self.id}
 pub fn is_relative(&self)->bool{self.relative} pub fn set_relative(&mut self,r:bool){self.relative=r;}
 pub fn get_volume_maximum(&self)->f32{self.volume_max} pub fn set_volume_maximum(&mut self,v:f32){self.volume_max=v;}
 pub fn get_volume_minimum(&self)->f32{self.volume_min} pub fn set_volume_minimum(&mut self,v:f32){self.volume_min=v;}
 pub fn get_distance_maximum(&self)->f32{self.distance_max} pub fn set_distance_maximum(&mut self,d:f32){self.distance_max=d;}
 pub fn get_distance_reference(&self)->f32{self.distance_reference} pub fn set_distance_reference(&mut self,d:f32){self.distance_reference=d.max(0.0);}
 pub fn get_attenuation(&self)->f32{self.attenuation} pub fn set_attenuation(&mut self,f:f32){self.attenuation=f.max(0.0);}
 pub fn get_cone_angle_outer(&self)->f32{self.cone_angle_outer} pub fn set_cone_angle_outer(&mut self,a:f32){self.cone_angle_outer=a.clamp(0.0,360.0);}
 pub fn get_cone_angle_inner(&self)->f32{self.cone_angle_inner} pub fn set_cone_angle_inner(&mut self,a:f32){self.cone_angle_inner=a.clamp(0.0,360.0);}
 pub fn get_cone_volume_outer(&self)->f32{self.cone_volume_outer} pub fn set_cone_volume_outer(&mut self,v:f32){self.cone_volume_outer=v.clamp(0.0,1.0);}
 pub fn clamp_volume(&self,v:f32)->f32{v.clamp(self.volume_min.min(self.volume_max),self.volume_max.max(self.volume_min))}
 /// Cone gain for angle (degrees) between source forward and listener.
 pub fn cone_gain(&self,angle:f32)->f32{if angle<=self.cone_angle_inner/2.0{1.0}
  else if angle>=self.cone_angle_outer/2.0{self.cone_volume_outer}
  else{let t=(angle-self.cone_angle_inner/2.0)/((self.cone_angle_outer-self.cone_angle_inner)/2.0).max(f32::EPSILON);
   1.0+(self.cone_volume_outer-1.0)*t}}
 pub fn status(&self)->(i32,i32,i32){(self.status,self.pos_status,self.sound_status)}}
/// Handle returned to users; forwards to the entry by id.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct SequenceHandle{pub entry_id:i32}
#[cfg(test)] mod tests{use super::*;#[test] fn entry(){let mut e=SequenceEntry::new(1,2.0,5.0,0.5,7);
 assert_eq!(e.get_sound_range(3.0,4.0),Some((1.5,2.5)));assert_eq!(e.get_sound_range(6.0,7.0),None);
 e.set_cone_angle_inner(60.0);e.set_cone_angle_outer(120.0);e.set_cone_volume_outer(0.0);
 assert_eq!(e.cone_gain(10.0),1.0);assert!((e.cone_gain(45.0)-0.5).abs()<1e-6);assert_eq!(e.cone_gain(90.0),0.0);}}
