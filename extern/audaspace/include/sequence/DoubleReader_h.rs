//! Rust port of `extern/audaspace/include/sequence/DoubleReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/DoubleReader.h";
pub const ORIGINAL_LINES: u32 = 77;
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

/// Reader playing its source twice back-to-back (see Double sound).
#[derive(Clone,Debug)] pub struct DoubleReader{pub reader_id:u64,specs:Specs,source_length:i64,position:i64}
impl DoubleReader{pub fn new(reader_id:u64,specs:Specs,source_length:i64)->Self{Self{reader_id,specs,source_length:source_length.max(0),position:0}}
 pub fn is_seekable(&self)->bool{true}
 pub fn get_length(&self)->i64{self.source_length*2}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{self.specs}
 pub fn seek(&mut self,position:i64){self.position=position.clamp(0,self.get_length());}
 /// Which pass (0/1) and source offset the current position maps to.
 pub fn source_offset(&self)->(usize,i64){if self.source_length==0{(0,0)}
  else if self.position<self.source_length{(0,self.position)}else{(1,self.position-self.source_length)}}
 /// Frames readable without crossing the pass boundary / end.
 pub fn readable(&self,requested:usize)->usize{let remain=(self.get_length()-self.position).max(0)as usize;
  let (_,off)=self.source_offset();let to_boundary=(self.source_length-off).max(0)as usize;
  requested.min(remain).min(to_boundary.max(remain.min(requested)))}
 pub fn advance(&mut self,frames:usize)->usize{let n=self.readable(frames);self.position+=n as i64;n}
 pub fn is_eof(&self)->bool{self.position>=self.get_length()}}
#[cfg(test)] mod tests{use super::*;#[test] fn twice(){let mut r=DoubleReader::new(1,Specs{rate:48000.0,channels:2},100);
 assert_eq!(r.get_length(),200);r.seek(150);assert_eq!(r.source_offset(),(1,50));
 assert_eq!(r.advance(100),50);assert!(r.is_eof());}}
