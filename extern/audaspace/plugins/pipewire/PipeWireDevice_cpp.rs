//! Rust port of `extern/audaspace/plugins/pipewire/PipeWireDevice.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pipewire/PipeWireDevice.cpp";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: libpipewire C API body (thread loop, stream connect/queue, SPA format negotiation) unported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleFormat{Invalid,U8,S16,S24,S32,Float32,Float64}
impl SampleFormat{pub fn bytes(self)->usize{match self{Self::Invalid=>0,Self::U8=>1,Self::S16=>2,Self::S24=>3,Self::S32|Self::Float32=>4,Self::Float64=>8}}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs{pub rate:f64,pub channels:usize}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DeviceSpecs{pub format:SampleFormat,pub rate:f64,pub channels:usize}
impl DeviceSpecs{pub fn with_defaults(mut self)->Self{if self.channels==0{self.channels=2;}
 if self.format==SampleFormat::Invalid{self.format=SampleFormat::Float32;}
 if self.rate==0.0{self.rate=48000.0;}self}
 pub fn frame_bytes(&self)->usize{self.format.bytes()*self.channels}}
pub const AUD_DEFAULT_BUFFER_SIZE:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PlaybackStatus{Invalid,Playing,Paused,Stopped}

/// PipeWire device: thread loop + stream, process callback, synchronizer.
#[derive(Clone,Debug)] pub struct PipeWireDevice{specs:DeviceSpecs,buffersize:usize,playing:bool,
 synchronizer_position:f64,mix_buffer:Vec<f32>}
impl PipeWireDevice{pub fn new(specs:DeviceSpecs,buffersize:usize)->Result<Self,String>{
   let mut specs=specs;if specs.channels==0{specs.channels=2;}
   if specs.format==SampleFormat::Invalid{specs.format=SampleFormat::Float32;}
   if specs.rate==0.0{specs.rate=48000.0;}
   Ok(Self{specs,buffersize:if buffersize==0{AUD_DEFAULT_BUFFER_SIZE}else{buffersize},
    playing:false,synchronizer_position:0.0,mix_buffer:Vec::new()})}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn seek_synchronizer(&mut self,time:f64){self.synchronizer_position=time.max(0.0);}
 pub fn get_synchronizer_position(&self)->f64{self.synchronizer_position}
 pub fn play_synchronizer(&mut self){self.playing=true;}
 pub fn stop_synchronizer(&mut self){self.playing=false;}
 pub fn is_synchronizer_playing(&self)->bool{self.playing}
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StreamState{Error,Unconnected,Connecting,Paused,Streaming}
 /// Process callback model: fill a dequeued buffer chunk; reports
 /// (frames written, underrun) like the pw_stream queue path.
 pub fn process_callback(&mut self,mixed:&[f32],out:&mut [f32])->(usize,bool){
  let n=mixed.len().min(out.len());out[..n].copy_from_slice(&mixed[..n]);out[n..].fill(0.0);
  let frames=out.len()/self.specs.channels.max(1);
  if self.playing&&self.specs.rate>0.0{self.synchronizer_position+=frames as f64/self.specs.rate;}
  (frames,n<out.len())}
 pub fn stream_properties(&self)->Vec<(&'static str,String)>{vec![
  ("media.type","Audio".into()),("media.category","Playback".into()),
  ("media.role","Music".into()),("audio.rate",format!("{}",self.specs.rate as u32)),
  ("audio.channels",format!("{}",self.specs.channels))]}}
#[derive(Clone,Debug)] pub struct PipeWireDeviceFactory{specs:DeviceSpecs,buffersize:usize,name:String}
impl Default for PipeWireDeviceFactory{fn default()->Self{Self{specs:DeviceSpecs{
 format:SampleFormat::Float32,rate:48000.0,channels:2},
 buffersize:AUD_DEFAULT_BUFFER_SIZE,name:String::new()}}}
impl PipeWireDeviceFactory{pub fn open_device(&self)->Result<PipeWireDevice,String>{PipeWireDevice::new(self.specs,self.buffersize)}
 pub fn get_priority(&self)->i32{1<<16}
 pub fn set_specs(&mut self,s:DeviceSpecs){self.specs=s;}
 pub fn set_buffer_size(&mut self,n:usize){self.buffersize=n;}
 pub fn set_name(&mut self,n:&str){self.name=n.to_string();}}
pub fn register_plugin()->(&'static str,i32){("PipeWire",PipeWireDeviceFactory::default().get_priority())}
pub fn get_name()->&'static str{"PipeWire"}
#[cfg(test)] mod tests{use super::*;#[test] fn factory(){let f=PipeWireDeviceFactory::default();
 assert_eq!(f.get_priority(),1<<16);let d=f.open_device().unwrap();
 assert_eq!(d.get_specs().rate,48000.0);assert_eq!(get_name(),"PipeWire");}}
