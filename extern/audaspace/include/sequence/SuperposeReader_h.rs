//! Rust port of `extern/audaspace/include/sequence/SuperposeReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/SuperposeReader.h";
pub const ORIGINAL_LINES: u32 = 79;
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

/// Reader summing two readers sample-wise (shorter padded with silence).
#[derive(Clone,Debug)] pub struct SuperposeReader{pub reader1:u64,pub reader2:u64,specs:Specs,
 length1:i64,length2:i64,position:i64}
impl SuperposeReader{pub fn new(reader1:u64,reader2:u64,specs:Specs,length1:i64,length2:i64)->Self{
  Self{reader1,reader2,specs,length1:length1.max(0),length2:length2.max(0),position:0}}
 pub fn is_seekable(&self)->bool{true}
 pub fn get_length(&self)->i64{self.length1.max(self.length2)}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{self.specs}
 pub fn seek(&mut self,p:i64){self.position=p.clamp(0,self.get_length());}
 pub fn mix(a:&[f32],b:&[f32])->Vec<f32>{let n=a.len().max(b.len());
  (0..n).map(|i|a.get(i).copied().unwrap_or(0.0)+b.get(i).copied().unwrap_or(0.0)).collect()}
 pub fn read(&mut self,frames:usize)->usize{let n=frames.min((self.get_length()-self.position).max(0)as usize);
  self.position+=n as i64;n}}
#[cfg(test)] mod tests{use super::*;#[test] fn sum(){assert_eq!(SuperposeReader::mix(&[1.0,2.0],&[0.5]),vec![1.5,2.0]);
 let mut r=SuperposeReader::new(1,2,Specs{rate:48000.0,channels:1},10,25);
 assert_eq!(r.get_length(),25);assert_eq!(r.read(30),25);}}
