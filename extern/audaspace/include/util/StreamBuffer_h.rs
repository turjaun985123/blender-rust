//! Rust port of `extern/audaspace/include/util/StreamBuffer.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/StreamBuffer.h";
pub const ORIGINAL_LINES: u32 = 85;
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

/// Sound backed by a fully buffered stream; creates BufferReaders.
#[derive(Clone,Debug)] pub struct StreamBuffer{buffer:Vec<f32>,specs:Specs}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub kind:&'static str,pub specs:Specs,pub frames:i64}
impl StreamBuffer{pub fn new(buffer:Vec<f32>,specs:Specs)->Self{Self{buffer,specs}}
 pub fn get_buffer(&self)->&[f32]{&self.buffer}
 pub fn get_specs(&self)->Specs{self.specs}
 pub fn length_frames(&self)->i64{(self.buffer.len()/self.specs.channels.max(1))as i64}
 pub fn duration_seconds(&self)->f64{if self.specs.rate>0.0{self.length_frames()as f64/self.specs.rate}else{0.0}}
 pub fn create_reader(&self)->ReaderPlan{ReaderPlan{kind:"BufferReader",specs:self.specs,frames:self.length_frames()}}
 pub fn peak(&self)->f32{self.buffer.iter().fold(0.0f32,|a,&s|a.max(s.abs()))}}
#[cfg(test)] mod tests{use super::*;#[test] fn stream(){let s=StreamBuffer::new(vec![0.5,-1.0,0.25,0.0],
 Specs{rate:2.0,channels:2});assert_eq!(s.length_frames(),2);assert_eq!(s.duration_seconds(),1.0);
 assert_eq!(s.peak(),1.0);assert_eq!(s.create_reader().kind,"BufferReader");}}
