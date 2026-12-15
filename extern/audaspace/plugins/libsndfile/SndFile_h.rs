//! Rust port of `extern/audaspace/plugins/libsndfile/SndFile.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/libsndfile/SndFile.h";
pub const ORIGINAL_LINES: u32 = 62;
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

/// libsndfile file plugin: creates readers/writers, queries streams.
#[derive(Clone,Debug,Default)] pub struct SndFile{pub initialized:bool}
#[derive(Clone,Debug,PartialEq)] pub struct StreamInfo{pub specs:DeviceSpecs,pub frames:i64}
impl SndFile{pub fn new()->Self{Self{initialized:true}}
 pub fn register_plugin()->&'static str{"SndFile"}
 pub fn create_reader(&self,filename:&str,stream:usize)->(String,usize){(filename.to_string(),stream)}
 pub fn create_writer(&self,filename:&str,specs:DeviceSpecs,format:i32,codec:i32,bitrate:u32)
  ->WriterRequest{WriterRequest{filename:filename.to_string(),specs,format,codec,bitrate}}
 pub fn query_streams(&self,info:&StreamInfo)->Vec<StreamInfo>{vec![info.clone()]}}
#[derive(Clone,Debug,PartialEq)] pub struct WriterRequest{pub filename:String,pub specs:DeviceSpecs,
 pub format:i32,pub codec:i32,pub bitrate:u32}
pub fn get_name()->&'static str{"SndFile"}
#[cfg(test)] mod tests{use super::*;#[test] fn plugin(){assert_eq!(SndFile::new().create_reader("a.wav",0).1,0);}}
