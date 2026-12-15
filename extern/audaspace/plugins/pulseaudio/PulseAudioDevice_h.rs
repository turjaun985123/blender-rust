//! Rust port of `extern/audaspace/plugins/pulseaudio/PulseAudioDevice.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pulseaudio/PulseAudioDevice.h";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";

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

/// PulseAudioDevice playback device declaration. PulseAudio threaded-mainloop stream; write callback requests mixer data.
#[derive(Clone,Debug)] pub struct PulseAudioDevice{specs:DeviceSpecs,buffersize:usize,playing:bool,
 synchronizer_position:f64,volume:f32,context_ready:bool,stream_corked:bool,latency_us:u64}
impl PulseAudioDevice{pub fn new(specs:DeviceSpecs,buffersize:usize)->Self{Self{specs:specs.with_defaults(),
   buffersize:if buffersize==0{AUD_DEFAULT_BUFFER_SIZE}else{buffersize},playing:false,
   synchronizer_position:0.0,volume:1.0,context_ready:false,stream_corked:true,latency_us:0}}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn get_buffer_size(&self)->usize{self.buffersize}
 pub fn is_playing(&self)->bool{self.playing}
 pub fn play(&mut self){self.playing=true;} pub fn stop_all(&mut self){self.playing=false;}
 pub fn set_volume(&mut self,v:f32){self.volume=v.clamp(0.0,1.0);} pub fn get_volume(&self)->f32{self.volume}
 pub fn seek_synchronizer(&mut self,time:f64){self.synchronizer_position=time.max(0.0);}
 pub fn get_synchronizer_position(&self)->f64{self.synchronizer_position}
 pub fn play_synchronizer(&mut self){self.playing=true;}
 pub fn stop_synchronizer(&mut self){self.playing=false;}
 pub fn is_synchronizer_playing(&self)->bool{self.playing}
 pub fn advance_synchronizer(&mut self,frames:usize){if self.playing&&self.specs.rate>0.0{
   self.synchronizer_position+=frames as f64/self.specs.rate;}}
 pub fn register_plugin()->(&'static str,i32){("PulseAudio",Self::PRIORITY)}
 pub const PRIORITY:i32=1<<15;
 pub fn set_context_ready(&mut self,r:bool){self.context_ready=r;}
 pub fn context_ready(&self)->bool{self.context_ready}
 pub fn cork(&mut self,c:bool){self.stream_corked=c;}
 pub fn is_corked(&self)->bool{self.stream_corked}
 pub fn set_latency_us(&mut self,us:u64){self.latency_us=us;}
 pub fn latency_seconds(&self)->f64{self.latency_us as f64/1e6}}
#[cfg(test)] mod tests{use super::*;#[test] fn device(){let mut d=PulseAudioDevice::new(
 DeviceSpecs{format:SampleFormat::Invalid,rate:0.0,channels:0},0);
 assert_eq!(d.get_specs().channels,2);assert_eq!(d.get_buffer_size(),AUD_DEFAULT_BUFFER_SIZE);
 d.play_synchronizer();d.advance_synchronizer(48000);assert_eq!(d.get_synchronizer_position(),1.0);
 d.seek_synchronizer(2.5);assert_eq!(d.get_synchronizer_position(),2.5);}}
