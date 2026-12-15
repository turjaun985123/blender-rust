//! Rust port of `extern/audaspace/include/respec/ResampleReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/ResampleReader.h";
pub const ORIGINAL_LINES: u32 = 61;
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

/// Base of resampling readers: wraps a reader and retargets its rate.
#[derive(Clone,Debug)] pub struct ResampleReader{pub reader_id:u64,pub source:Specs,rate:f64}
impl ResampleReader{pub fn new(reader_id:u64,source:Specs,rate:f64)->Self{Self{reader_id,source,rate}}
 pub fn set_rate(&mut self,rate:f64){if rate>0.0{self.rate=rate;}}
 pub fn get_rate(&self)->f64{self.rate}
 pub fn get_specs(&self)->Specs{Specs{rate:self.rate,channels:self.source.channels}}
 /// Output frames produced from `input_frames` source frames.
 pub fn output_frames(&self,input_frames:usize)->usize{if self.source.rate<=0.0{0}else{(input_frames as f64*self.rate/self.source.rate).round()as usize}}
 pub fn input_frames_for(&self,output_frames:usize)->usize{if self.rate<=0.0{0}else{(output_frames as f64*self.source.rate/self.rate).round()as usize}}
 pub fn ratio(&self)->f64{if self.source.rate>0.0{self.rate/self.source.rate}else{0.0}}
 /// Linear-interpolation resample of interleaved frames (reference path;
 /// quality readers override with polyphase filtering).
 pub fn resample_linear(&self,input:&[f32])->Vec<f32>{let ch=self.source.channels.max(1);let in_f=input.len()/ch;
  let out_f=self.output_frames(in_f);let mut out=vec![0.0;out_f*ch];if in_f==0{return out;}
  for f in 0..out_f{let pos=f as f64*self.source.rate/self.rate;let i=pos.floor()as usize;let frac=(pos-i as f64)as f32;
   let j=(i+1).min(in_f-1);for c in 0..ch{out[f*ch+c]=input[i.min(in_f-1)*ch+c]*(1.0-frac)+input[j*ch+c]*frac;}}out}}
#[cfg(test)] mod tests{use super::*;#[test] fn rate_math(){let mut r=ResampleReader::new(1,Specs{rate:44100.0,channels:2},48000.0);
 assert_eq!(r.output_frames(44100),48000);r.set_rate(22050.0);assert_eq!(r.get_rate(),22050.0);
 assert_eq!(r.resample_linear(&[0.0,0.0,1.0,1.0]).len(),2);}}
