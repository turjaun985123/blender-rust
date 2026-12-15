//! Rust port of `extern/audaspace/plugins/ffmpeg/FFMPEG.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/ffmpeg/FFMPEG.cpp";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: avformat/avcodec global init and plugin registration body unported";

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

/// Plugin entry points: register reader/writer factories with the manager.
#[derive(Clone,Debug,Default)] pub struct Ffmpeg{pub initialized:bool,pub log_level:i32}
impl Ffmpeg{pub fn new()->Self{Self{initialized:true,log_level:0}}
 pub fn register_plugin()->Vec<(&'static str,&'static str)>{vec![
  ("FFMPEG","reader"),("FFMPEG","writer")]}
 pub fn create_reader(&self,filename:&str,stream:usize)->(String,usize){(filename.to_string(),stream)}
 pub fn create_writer(&self,filename:&str,specs:DeviceSpecs)->(String,DeviceSpecs){(filename.to_string(),specs)}}
pub fn register_plugin()->&'static str{"FFMPEG"}
pub fn get_name()->&'static str{"FFMPEG"}
/// Extensions routed to this plugin by the file manager.
pub const EXTENSIONS:&[&str]=&["mp3","ogg","oga","flac","wav","aiff","aac","m4a","wma","opus","mp4","mov","mkv","avi","webm"];
pub fn handles_extension(ext:&str)->bool{EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())}
#[cfg(test)] mod tests{use super::*;#[test] fn reg(){assert_eq!(register_plugin(),"FFMPEG");
 assert!(handles_extension("MP3"));assert!(!handles_extension("txt"));}}
