//! Rust port of `extern/audaspace/plugins/openal/OpenALDevice.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/openal/OpenALDevice.h";
pub const ORIGINAL_LINES: u32 = 317;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleFormat{Invalid,U8,S16,S24,S32,Float32,Float64}
impl SampleFormat{pub fn bytes(self)->usize{match self{Self::Invalid=>0,Self::U8=>1,Self::S16=>2,Self::S24=>3,Self::S32|Self::Float32=>4,Self::Float64=>8}}
 pub fn is_planar_name(name:&str)->bool{name.ends_with('p')}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs{pub rate:f64,pub channels:usize}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DeviceSpecs{pub format:SampleFormat,pub rate:f64,pub channels:usize}
impl DeviceSpecs{pub fn frame_bytes(&self)->usize{self.format.bytes()*self.channels}}
pub const AUD_DEFAULT_BUFFER_SIZE:usize=1024;
pub fn convert_sample(v:f32,format:SampleFormat,out:&mut Vec<u8>){let v=v.clamp(-1.0,1.0);
 match format{SampleFormat::U8=>out.push(((v*0.5+0.5)*255.0).round()as u8),
  SampleFormat::S16=>out.extend_from_slice(&((v*32767.0).round()as i16).to_le_bytes()),
  SampleFormat::S24=>out.extend_from_slice(&((v*8388607.0).round()as i32).to_le_bytes()[..3]),
  SampleFormat::S32=>out.extend_from_slice(&((v*2147483647.0).round()as i32).to_le_bytes()),
  SampleFormat::Float64=>out.extend_from_slice(&(v as f64).to_le_bytes()),
  _=>out.extend_from_slice(&v.to_le_bytes())}}
pub fn decode_sample(bytes:&[u8],format:SampleFormat)->f32{match format{
 SampleFormat::U8=>bytes.first().map(|b|*b as f32/127.5-1.0).unwrap_or(0.0),
 SampleFormat::S16=>{let mut a=[0u8;2];a.copy_from_slice(&bytes[..2.min(bytes.len())]);
  i16::from_le_bytes(a)as f32/32767.0}
 SampleFormat::S32=>{let mut a=[0u8;4];a.copy_from_slice(&bytes[..4.min(bytes.len())]);
  i32::from_le_bytes(a)as f32/2147483647.0}
 SampleFormat::Float64=>{let mut a=[0u8;8];a.copy_from_slice(&bytes[..8.min(bytes.len())]);
  f64::from_le_bytes(a)as f32}
 _=>{let mut a=[0u8;4];a.copy_from_slice(&bytes[..4.min(bytes.len())]);f32::from_le_bytes(a)}}}

#[derive(Clone,Copy,Debug,PartialEq,Default)] pub struct Vector3{pub x:f32,pub y:f32,pub z:f32}
impl Vector3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn length(&self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quaternion{pub w:f32,pub x:f32,pub y:f32,pub z:f32}
impl Default for Quaternion{fn default()->Self{Self{w:1.0,x:0.0,y:0.0,z:0.0}}}
impl Quaternion{pub fn rotate(&self,v:Vector3)->Vector3{let q=self;
 let (ux,uy,uz)=(q.x,q.y,q.z);
 let cx=uy*v.z-uz*v.y;let cy=uz*v.x-ux*v.z;let cz=ux*v.y-uy*v.x;
 let dx=uy*cz-uz*cy;let dy=uz*cx-ux*cz;let dz=ux*cy-uy*cx;
 Vector3::new(v.x+2.0*(q.w*cx+dx),v.y+2.0*(q.w*cy+dy),v.z+2.0*(q.w*cz+dz))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Status{Invalid,Playing,Paused,Stopped}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel{Invalid,Inverse,InverseClamped,Linear,LinearClamped,Exponential,ExponentialClamped}
pub const CYCLE_BUFFERS:usize=3;
/// AL format enum values for channel/format combinations.
pub fn al_format(specs:DeviceSpecs)->Option<u32>{match(specs.channels,specs.format){
 (1,SampleFormat::U8)=>Some(0x1100),(1,SampleFormat::S16)=>Some(0x1101),
 (2,SampleFormat::U8)=>Some(0x1102),(2,SampleFormat::S16)=>Some(0x1103),
 (1,SampleFormat::Float32)=>Some(0x10010),(2,SampleFormat::Float32)=>Some(0x10011),
 (4,SampleFormat::S16)=>Some(0x1206),(6,SampleFormat::S16)=>Some(0x120A),
 (7,SampleFormat::S16)=>Some(0x120E),(8,SampleFormat::S16)=>Some(0x1212),_=>None}}

/// One playing sound: AL source + CYCLE_BUFFERS streaming buffers.
#[derive(Clone,Debug)] pub struct OpenALHandle{is_buffered:bool,reader_id:u64,keep:bool,
 format:u32,source:u32,buffers:[u32;CYCLE_BUFFERS],current:usize,eos:bool,loop_count:i32,
 orientation:Quaternion,status:Status,relative:bool,volume:f32,pitch:f32,
 location:Vector3,velocity:Vector3,volume_max:f32,volume_min:f32,
 distance_max:f32,distance_reference:f32,attenuation:f32,
 cone_angle_outer:f32,cone_angle_inner:f32,cone_volume_outer:f32,position:f64}
impl OpenALHandle{pub fn new(reader_id:u64,format:u32,keep:bool)->Self{Self{is_buffered:true,
  reader_id,keep,format,source:0,buffers:[0;CYCLE_BUFFERS],current:0,eos:false,loop_count:0,
  orientation:Quaternion::default(),status:Status::Playing,relative:false,volume:1.0,pitch:1.0,
  location:Vector3::default(),velocity:Vector3::default(),volume_max:1.0,volume_min:0.0,
  distance_max:3.4028235e38,distance_reference:1.0,attenuation:1.0,cone_angle_outer:360.0,
  cone_angle_inner:360.0,cone_volume_outer:0.0,position:0.0}}
 pub fn pause(&mut self)->bool{self.status=Status::Paused;true}
 pub fn resume(&mut self)->bool{self.status=Status::Playing;true}
 pub fn stop(&mut self)->bool{self.status=Status::Stopped;true}
 pub fn get_keep(&self)->bool{self.keep} pub fn set_keep(&mut self,k:bool)->bool{self.keep=k;true}
 pub fn seek(&mut self,position:f64)->bool{self.position=position.max(0.0);self.eos=false;true}
 pub fn get_position(&self)->f64{self.position}
 pub fn get_status(&self)->Status{self.status}
 pub fn get_volume(&self)->f32{self.volume} pub fn set_volume(&mut self,v:f32)->bool{self.volume=v;true}
 pub fn get_pitch(&self)->f32{self.pitch} pub fn set_pitch(&mut self,p:f32)->bool{self.pitch=p.max(0.01);true}
 pub fn get_loop_count(&self)->i32{self.loop_count}
 pub fn set_loop_count(&mut self,c:i32)->bool{self.loop_count=c;true}
 pub fn get_location(&self)->Vector3{self.location}
 pub fn set_location(&mut self,l:Vector3)->bool{self.location=l;true}
 pub fn get_velocity(&self)->Vector3{self.velocity}
 pub fn set_velocity(&mut self,v:Vector3)->bool{self.velocity=v;true}
 pub fn get_orientation(&self)->Quaternion{self.orientation}
 pub fn set_orientation(&mut self,o:Quaternion)->bool{self.orientation=o;true}
 pub fn is_relative(&self)->bool{self.relative}
 pub fn set_relative(&mut self,r:bool)->bool{self.relative=r;true}
 pub fn get_volume_maximum(&self)->f32{self.volume_max}
 pub fn set_volume_maximum(&mut self,v:f32)->bool{self.volume_max=v;true}
 pub fn get_volume_minimum(&self)->f32{self.volume_min}
 pub fn set_volume_minimum(&mut self,v:f32)->bool{self.volume_min=v;true}
 pub fn get_distance_maximum(&self)->f32{self.distance_max}
 pub fn set_distance_maximum(&mut self,d:f32)->bool{self.distance_max=d;true}
 pub fn get_distance_reference(&self)->f32{self.distance_reference}
 pub fn set_distance_reference(&mut self,d:f32)->bool{self.distance_reference=d;true}
 pub fn get_attenuation(&self)->f32{self.attenuation}
 pub fn set_attenuation(&mut self,f:f32)->bool{self.attenuation=f;true}
 pub fn get_cone_angle_outer(&self)->f32{self.cone_angle_outer}
 pub fn set_cone_angle_outer(&mut self,a:f32)->bool{self.cone_angle_outer=a;true}
 pub fn get_cone_angle_inner(&self)->f32{self.cone_angle_inner}
 pub fn set_cone_angle_inner(&mut self,a:f32)->bool{self.cone_angle_inner=a;true}
 pub fn get_cone_volume_outer(&self)->f32{self.cone_volume_outer}
 pub fn set_cone_volume_outer(&mut self,v:f32)->bool{self.cone_volume_outer=v;true}
 /// Advance buffer cycle; returns next buffer index to refill.
 pub fn next_buffer(&mut self)->usize{self.current=(self.current+1)%CYCLE_BUFFERS;self.current}
 pub fn mark_eos(&mut self){self.eos=true;if self.loop_count==0{self.status=Status::Stopped;}}
 pub fn is_eos(&self)->bool{self.eos}}

/// OpenAL device declaration: context, listener, playing/paused handles.
#[derive(Clone,Debug)] pub struct OpenALDevice{specs:DeviceSpecs,name:String,use_mc:bool,
 check_disconnect:bool,playing_sounds:Vec<OpenALHandle>,paused_sounds:Vec<OpenALHandle>,
 playing:bool,buffersize:usize,orientation:Quaternion,volume:f32,
 listener_location:Vector3,listener_velocity:Vector3,speed_of_sound:f32,
 doppler_factor:f32,distance_model:DistanceModel,synchronizer_position:f64}
impl OpenALDevice{pub fn new(specs:DeviceSpecs,buffersize:usize,name:&str)->Self{Self{specs,
  name:name.to_string(),use_mc:specs.channels>2,check_disconnect:false,
  playing_sounds:Vec::new(),paused_sounds:Vec::new(),playing:false,buffersize,
  orientation:Quaternion::default(),volume:1.0,listener_location:Vector3::default(),
  listener_velocity:Vector3::default(),speed_of_sound:343.3,doppler_factor:1.0,
  distance_model:DistanceModel::InverseClamped,synchronizer_position:0.0}}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn play(&mut self,reader_id:u64,keep:bool)->usize{let fmt=al_format(self.specs).unwrap_or(0x1103);
  self.playing_sounds.push(OpenALHandle::new(reader_id,fmt,keep));self.playing_sounds.len()-1}
 pub fn stop_all(&mut self){for h in &mut self.playing_sounds{h.stop();}
  self.playing_sounds.clear();self.paused_sounds.clear();}
 pub fn get_volume(&self)->f32{self.volume} pub fn set_volume(&mut self,v:f32){self.volume=v;}
 pub fn seek_synchronizer(&mut self,t:f64){self.synchronizer_position=t.max(0.0);}
 pub fn get_synchronizer_position(&self)->f64{self.synchronizer_position}
 pub fn play_synchronizer(&mut self){self.playing=true;}
 pub fn stop_synchronizer(&mut self){self.playing=false;}
 pub fn is_synchronizer_playing(&self)->i32{if self.playing{1}else{0}}
 pub fn get_listener_location(&self)->Vector3{self.listener_location}
 pub fn set_listener_location(&mut self,l:Vector3){self.listener_location=l;}
 pub fn get_listener_velocity(&self)->Vector3{self.listener_velocity}
 pub fn set_listener_velocity(&mut self,v:Vector3){self.listener_velocity=v;}
 pub fn get_listener_orientation(&self)->Quaternion{self.orientation}
 pub fn set_listener_orientation(&mut self,o:Quaternion){self.orientation=o;}
 pub fn get_speed_of_sound(&self)->f32{self.speed_of_sound}
 pub fn set_speed_of_sound(&mut self,s:f32){self.speed_of_sound=s;}
 pub fn get_doppler_factor(&self)->f32{self.doppler_factor}
 pub fn set_doppler_factor(&mut self,f:f32){self.doppler_factor=f;}
 pub fn get_distance_model(&self)->DistanceModel{self.distance_model}
 pub fn set_distance_model(&mut self,m:DistanceModel){self.distance_model=m;}
 pub fn register_plugin()->(&'static str,i32){("OpenAL",1<<10)}}
#[cfg(test)] mod tests{use super::*;#[test] fn device(){let mut d=OpenALDevice::new(
 DeviceSpecs{format:SampleFormat::S16,rate:48000.0,channels:2},1024,"");
 d.play(1,false);assert_eq!(d.playing_sounds.len(),1);
 assert_eq!(al_format(d.get_specs()),Some(0x1103));d.stop_all();
 assert_eq!(d.playing_sounds.len(),0);}}
