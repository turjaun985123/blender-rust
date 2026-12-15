//! Rust port of `extern/audaspace/include/respec/Mixer.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/Mixer.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleFormat{Invalid,U8,S16,S24,S32,Float32,Float64}
impl SampleFormat{pub fn code(self)->u32{match self{Self::Invalid=>0x00,Self::U8=>0x01,Self::S16=>0x12,Self::S24=>0x13,Self::S32=>0x14,Self::Float32=>0x24,Self::Float64=>0x28}}
 pub fn bytes(self)->usize{match self{Self::Invalid=>0,Self::U8=>1,Self::S16=>2,Self::S24=>3,Self::S32|Self::Float32=>4,Self::Float64=>8}}
 pub fn is_float(self)->bool{matches!(self,Self::Float32|Self::Float64)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs{pub rate:f64,pub channels:usize}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DeviceSpecs{pub format:SampleFormat,pub rate:f64,pub channels:usize}
impl DeviceSpecs{pub fn specs(&self)->Specs{Specs{rate:self.rate,channels:self.channels}}
 pub fn frame_bytes(&self)->usize{self.format.bytes()*self.channels}
 pub fn with_defaults(mut self)->Self{if self.channels==0{self.channels=2;}if self.format==SampleFormat::Invalid{self.format=SampleFormat::Float32;}if self.rate==0.0{self.rate=48000.0;}self}}

/// Accumulates float samples, then converts to the device format on read.
#[derive(Clone,Debug)] pub struct Mixer{specs:DeviceSpecs,length:usize,buffer:Vec<f32>}
impl Mixer{pub fn new(specs:DeviceSpecs)->Self{Self{specs:specs.with_defaults(),length:0,buffer:Vec::new()}}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn set_specs(&mut self,specs:Specs){self.specs.rate=specs.rate;self.specs.channels=specs.channels;}
 pub fn set_device_specs(&mut self,specs:DeviceSpecs){self.specs=specs.with_defaults();}
 fn assure(&mut self,end:usize){if self.buffer.len()<end{self.buffer.resize(end,0.0);}self.length=self.length.max(end);}
 /// Mix `input` (interleaved) starting at frame `start` with constant volume.
 pub fn mix(&mut self,input:&[f32],start:usize,volume:f32){let ch=self.specs.channels.max(1);
  self.assure(start*ch+input.len());for(i,&s)in input.iter().enumerate(){self.buffer[start*ch+i]+=s*volume;}}
 /// Mix with a volume ramp from `volume_from` to `volume_to` across frames.
 pub fn mix_ramp(&mut self,input:&[f32],start:usize,volume_to:f32,volume_from:f32){let ch=self.specs.channels.max(1);
  let frames=input.len()/ch;self.assure(start*ch+input.len());
  for f in 0..frames{let t=if frames>1{f as f32/(frames-1)as f32}else{1.0};let v=volume_from+(volume_to-volume_from)*t;
   for c in 0..ch{self.buffer[(start+f)*ch+c]+=input[f*ch+c]*v;}}}
 pub fn clear(&mut self,length:usize){let n=length*self.specs.channels.max(1);self.buffer.clear();self.buffer.resize(n,0.0);self.length=n;}
 pub fn peak(&self)->f32{self.buffer.iter().fold(0.0f32,|a,&s|a.max(s.abs()))}
 /// Convert the accumulated buffer to interleaved bytes in the device format.
 pub fn read(&self,volume:f32)->Vec<u8>{let mut out=Vec::with_capacity(self.length*self.specs.format.bytes());
  for &s in &self.buffer[..self.length.min(self.buffer.len())]{let v=(s*volume).clamp(-1.0,1.0);
   match self.specs.format{SampleFormat::U8=>out.push(((v*0.5+0.5)*255.0).round()as u8),
    SampleFormat::S16=>out.extend_from_slice(&((v*32767.0).round()as i16).to_le_bytes()),
    SampleFormat::S24=>{let x=(v*8388607.0).round()as i32;out.extend_from_slice(&x.to_le_bytes()[..3]);}
    SampleFormat::S32=>out.extend_from_slice(&((v*2147483647.0).round()as i32).to_le_bytes()),
    SampleFormat::Float64=>out.extend_from_slice(&(v as f64).to_le_bytes()),
    _=>out.extend_from_slice(&v.to_le_bytes())}}out}}
#[cfg(test)] mod tests{use super::*;#[test] fn mix_and_read(){let mut m=Mixer::new(DeviceSpecs{format:SampleFormat::S16,rate:48000.0,channels:1});
 m.mix(&[0.5,0.5],0,1.0);m.mix(&[0.5],0,1.0);assert_eq!(m.peak(),1.0);assert_eq!(m.read(1.0).len(),4);
 m.clear(2);assert_eq!(m.peak(),0.0);m.mix_ramp(&[1.0,1.0],0,1.0,0.0);assert!(m.buffer[1]>m.buffer[0]);}}
