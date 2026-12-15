//! Rust port of `extern/audaspace/plugins/sdl/SDLDevice.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/sdl/SDLDevice.cpp";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: SDL3 audio C API body (SDL_InitSubSystem, SDL_OpenAudioDeviceStream) unported";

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

/// SDL audio format ids (SDL_AUDIO_*).
pub fn sdl_format(format:SampleFormat)->u16{match format{
 SampleFormat::U8=>0x0008,SampleFormat::S16=>0x8010,SampleFormat::S32=>0x8020,
 SampleFormat::Float32=>0x8120,_=>0x8120}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct SdlAudioSpec{pub format:u16,pub channels:i32,pub freq:i32}
pub fn sdl_audiospec_from_device_specs(specs:DeviceSpecs)->SdlAudioSpec{SdlAudioSpec{
 format:sdl_format(specs.format),channels:specs.channels as i32,freq:specs.rate as i32}}
/// SDL device: stream callback pulls from the software mixer.
#[derive(Clone,Debug)] pub struct SdlDevice{specs:DeviceSpecs,buffersize:usize,playing:bool,
 synchronizer_position:f64,stream_open:bool}
impl SdlDevice{pub fn open(mut specs:DeviceSpecs,buffersize:usize)->Result<Self,String>{
  if specs.channels==0{specs.channels=2;}
  if specs.format==SampleFormat::Invalid{specs.format=SampleFormat::Float32;}
  if specs.rate==0.0{specs.rate=48000.0;}
  Ok(Self{specs,buffersize:if buffersize==0{AUD_DEFAULT_BUFFER_SIZE}else{buffersize},
   playing:false,synchronizer_position:0.0,stream_open:true})}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn seek_synchronizer(&mut self,t:f64){self.synchronizer_position=t.max(0.0);}
 pub fn get_synchronizer_position(&self)->f64{self.synchronizer_position}
 pub fn play_synchronizer(&mut self){self.playing=true;}
 pub fn stop_synchronizer(&mut self){self.playing=false;}
 pub fn is_synchronizer_playing(&self)->bool{self.playing}
 /// SDL_mix callback model: fill `out` bytes from mixed floats.
 pub fn mix_callback(&mut self,mixed:&[f32],out:&mut [u8])->usize{
  let frame=self.specs.frame_bytes().max(1);let frames=out.len()/frame;
  let mut bytes=Vec::with_capacity(frames*frame);
  for i in 0..frames*self.specs.channels{
   convert_sample(mixed.get(i).copied().unwrap_or(0.0),self.specs.format,&mut bytes);}
  out[..bytes.len()].copy_from_slice(&bytes);
  if self.playing&&self.specs.rate>0.0{
   self.synchronizer_position+=frames as f64/self.specs.rate;}
  frames}
 pub fn close(&mut self){self.stream_open=false;self.playing=false;}}
#[derive(Clone,Debug)] pub struct SdlDeviceFactory{specs:DeviceSpecs,buffersize:usize}
impl Default for SdlDeviceFactory{fn default()->Self{Self{
 specs:DeviceSpecs{format:SampleFormat::S16,rate:48000.0,channels:2},
 buffersize:AUD_DEFAULT_BUFFER_SIZE}}}
impl SdlDeviceFactory{pub fn open_device(&self)->Result<SdlDevice,String>{
  SdlDevice::open(self.specs,self.buffersize)}
 pub fn get_priority(&self)->i32{1<<5}
 pub fn set_specs(&mut self,s:DeviceSpecs){self.specs=s;}
 pub fn set_buffer_size(&mut self,n:usize){self.buffersize=n;}
 pub fn set_name(&mut self,_name:&str){}}
pub fn register_plugin()->(&'static str,i32){("SDL",1<<5)}
pub fn get_name()->&'static str{"SDL"}
#[cfg(test)] mod tests{use super::*;#[test] fn sdl(){let f=SdlDeviceFactory::default();
 assert_eq!(f.get_priority(),32);let mut d=f.open_device().unwrap();
 assert_eq!(sdl_audiospec_from_device_specs(d.get_specs()).freq,48000);
 d.play_synchronizer();let mut out=[0u8;16];
 assert_eq!(d.mix_callback(&[0.0;4],&mut out),4);assert_eq!(get_name(),"SDL");}}
