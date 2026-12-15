//! Rust port of `extern/audaspace/include/sequence/SequenceReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/SequenceReader.h";
pub const ORIGINAL_LINES: u32 = 104;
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

/// Renders a SequenceData timeline into interleaved frames.
#[derive(Clone,Debug)] pub struct SequenceReader{specs:Specs,length:i64,position:i64,
 pub entries:Vec<(i32,f64,f64,f64)>,pub muted:bool}
impl SequenceReader{pub fn new(specs:Specs,length:i64)->Self{Self{specs,length:length.max(0),position:0,entries:Vec::new(),muted:false}}
 pub fn is_seekable(&self)->bool{true}
 pub fn seek(&mut self,position:i64){self.position=position.clamp(0,self.length);}
 pub fn get_length(&self)->i64{self.length}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{self.specs}
 pub fn position_seconds(&self)->f64{if self.specs.rate>0.0{self.position as f64/self.specs.rate}else{0.0}}
 /// Entries (id,begin,end,skip) active over the next `frames` frames.
 pub fn active_entries(&self,frames:usize)->Vec<i32>{let t0=self.position_seconds();
  let t1=if self.specs.rate>0.0{(self.position+frames as i64)as f64/self.specs.rate}else{t0};
  self.entries.iter().filter(|(_,b,e,_)|*e>t0&&*b<t1).map(|(id,_,_,_)|*id).collect()}
 /// Advance and report frames actually produced (silence when muted/EOF).
 pub fn read(&mut self,frames:usize)->usize{let n=frames.min((self.length-self.position).max(0)as usize);
  self.position+=n as i64;n}
 pub fn is_eof(&self)->bool{self.position>=self.length}}
#[cfg(test)] mod tests{use super::*;#[test] fn read(){let mut r=SequenceReader::new(Specs{rate:10.0,channels:2},100);
 r.entries.push((1,0.0,5.0,0.0));r.entries.push((2,8.0,9.0,0.0));
 assert_eq!(r.active_entries(10),vec![1]);assert_eq!(r.read(30),30);r.seek(95);assert_eq!(r.read(30),5);}}
