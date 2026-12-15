//! Rust port of `extern/audaspace/plugins/openal/OpenALReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/openal/OpenALReader.cpp";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: ALC capture C API body (alcCaptureOpenDevice/Start/Samples) unported";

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

/// Capture reader model: captured frames queue until read.
#[derive(Clone,Debug)] pub struct OpenALReader{name:String,specs:DeviceSpecs,position:i64,
 started:bool,captured:std::collections::VecDeque<f32>}
impl OpenALReader{pub fn open(name:&str,mut specs:DeviceSpecs)->Result<Self,String>{
  if specs.channels==0{specs.channels=1;}
  if specs.format==SampleFormat::Invalid{specs.format=SampleFormat::S16;}
  if specs.rate==0.0{specs.rate=44100.0;}
  Ok(Self{name:name.to_string(),specs,position:0,started:false,captured:Default::default()})}
 pub fn is_seekable(&self)->bool{false}
 pub fn seek(&mut self,_position:i64){}
 pub fn get_length(&self)->i64{-1}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 pub fn start(&mut self){self.started=true;} pub fn stop(&mut self){self.started=false;}
 /// alcCaptureSamples stand-in: queue captured interleaved samples.
 pub fn push_captured(&mut self,samples:&[f32]){if self.started{
  self.captured.extend(samples.iter().copied());}}
 pub fn available_frames(&self)->usize{self.captured.len()/self.specs.channels.max(1)}
 pub fn read(&mut self,out:&mut [f32])->usize{let ch=self.specs.channels.max(1);
  let frames=(out.len()/ch).min(self.available_frames());
  for i in 0..frames*ch{out[i]=self.captured.pop_front().unwrap_or(0.0);}
  self.position+=frames as i64;frames}
 pub fn get_device_names(names:&[&str])->Vec<String>{
  names.iter().filter(|n|!n.is_empty()).map(|s|s.to_string()).collect()}}
#[cfg(test)] mod tests{use super::*;#[test] fn capture_read(){
 let mut r=OpenALReader::open("mic",DeviceSpecs{format:SampleFormat::Invalid,rate:0.0,channels:0}).unwrap();
 r.push_captured(&[9.0]);assert_eq!(r.available_frames(),0);
 r.start();r.push_captured(&[0.5,-0.5]);let mut out=[0.0;2];
 assert_eq!(r.read(&mut out),2);assert_eq!(out,[0.5,-0.5]);assert_eq!(r.get_position(),2);}}
