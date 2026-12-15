//! Rust port of `extern/audaspace/plugins/pulseaudio/PulseAudioDevice.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pulseaudio/PulseAudioDevice.cpp";
pub const ORIGINAL_LINES: u32 = 363;
pub const STATUS: &str = "written-partial: libpulse C API body (mainloop, context/stream connect, cork/flush) unported";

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

/// PulseAudio device: threaded mainloop, context/stream state callbacks, synchronizer.
#[derive(Clone,Debug)] pub struct PulseAudioDevice{specs:DeviceSpecs,buffersize:usize,playing:bool,
 synchronizer_position:f64,mix_buffer:Vec<f32>}
impl PulseAudioDevice{pub fn new(specs:DeviceSpecs,buffersize:usize)->Result<Self,String>{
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
 /// Write-callback model: server requests `requested_bytes`; convert to
 /// frames and fill from mixer samples, zero-padding underruns.
 pub fn write_callback(&mut self,mixed:&[f32],requested_bytes:usize,out:&mut Vec<u8>)->usize{
  let frame=self.specs.frame_bytes().max(1);let frames=requested_bytes/frame;
  out.clear();out.resize(frames*frame,0);
  for i in 0..frames*self.specs.channels{let v=mixed.get(i).copied().unwrap_or(0.0).clamp(-1.0,1.0);
   match self.specs.format{SampleFormat::S16=>{let b=((v*32767.0)as i16).to_le_bytes();
     out[i*2..i*2+2].copy_from_slice(&b);}
    _=>{let b=v.to_le_bytes();out[i*4..i*4+4].copy_from_slice(&b);}}}
  if self.playing&&self.specs.rate>0.0{self.synchronizer_position+=frames as f64/self.specs.rate;}
  frames}
 pub fn buffer_attr(&self)->(u32,u32){let frame=self.specs.frame_bytes()as u32;
  (self.buffersize as u32*frame*4,self.buffersize as u32*frame)}}
#[derive(Clone,Debug)] pub struct PulseAudioDeviceFactory{specs:DeviceSpecs,buffersize:usize,name:String}
impl Default for PulseAudioDeviceFactory{fn default()->Self{Self{specs:DeviceSpecs{
 format:SampleFormat::Float32,rate:48000.0,channels:2},
 buffersize:AUD_DEFAULT_BUFFER_SIZE,name:String::new()}}}
impl PulseAudioDeviceFactory{pub fn open_device(&self)->Result<PulseAudioDevice,String>{PulseAudioDevice::new(self.specs,self.buffersize)}
 pub fn get_priority(&self)->i32{1<<15}
 pub fn set_specs(&mut self,s:DeviceSpecs){self.specs=s;}
 pub fn set_buffer_size(&mut self,n:usize){self.buffersize=n;}
 pub fn set_name(&mut self,n:&str){self.name=n.to_string();}}
pub fn register_plugin()->(&'static str,i32){("PulseAudio",PulseAudioDeviceFactory::default().get_priority())}
pub fn get_name()->&'static str{"PulseAudio"}
#[cfg(test)] mod tests{use super::*;#[test] fn factory(){let f=PulseAudioDeviceFactory::default();
 assert_eq!(f.get_priority(),1<<15);let d=f.open_device().unwrap();
 assert_eq!(d.get_specs().rate,48000.0);assert_eq!(get_name(),"PulseAudio");}}
