//! Rust port of `extern/audaspace/plugins/libsndfile/SndFile.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/libsndfile/SndFile.cpp";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: libsndfile plugin registration body unported";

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

/// Plugin entry points registering SndFile reader/writer factories.
#[derive(Clone,Debug,Default)] pub struct SndFile{pub initialized:bool}
impl SndFile{pub fn new()->Self{Self{initialized:true}}
 pub fn register_plugin()->Vec<(&'static str,&'static str)>{vec![("SndFile","reader"),("SndFile","writer")]}
 pub fn create_reader(&self,filename:&str)->String{filename.to_string()}
 pub fn create_writer(&self,filename:&str,specs:DeviceSpecs)->(String,DeviceSpecs){(filename.to_string(),specs)}}
pub fn register_plugin()->&'static str{"SndFile"}
pub fn get_name()->&'static str{"SndFile"}
pub const EXTENSIONS:&[&str]=&["wav","aiff","aif","flac","ogg","oga","au","snd","raw","voc","ircam","w64","rf64","caf"];
pub fn handles_extension(ext:&str)->bool{EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())}
#[cfg(test)] mod tests{use super::*;#[test] fn reg(){assert!(handles_extension("flac"));assert!(!handles_extension("mp3"));}}
