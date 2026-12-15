//! Rust port of `extern/audaspace/include/respec/Specification.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/Specification.h";
pub const ORIGINAL_LINES: u32 = 144;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Channels{Invalid,Mono,Stereo,StereoLfe,Surround4,Surround5,Surround51,Surround61,Surround71}
impl Channels{pub fn count(self)->usize{self as usize}
 pub fn from_count(n:usize)->Self{match n{1=>Self::Mono,2=>Self::Stereo,3=>Self::StereoLfe,4=>Self::Surround4,5=>Self::Surround5,6=>Self::Surround51,7=>Self::Surround61,8=>Self::Surround71,_=>Self::Invalid}}
 pub fn has_lfe(self)->bool{matches!(self,Self::StereoLfe|Self::Surround51|Self::Surround61|Self::Surround71)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Channel{FrontLeft,FrontRight,FrontCenter,Lfe,RearLeft,RearRight,RearCenter,SideLeft,SideRight,Max}
impl Channel{pub fn index(self)->usize{self as usize}
 pub fn layout(ch:Channels)->&'static [Channel]{use Channel::*;match ch{Channels::Mono=>&[FrontCenter],Channels::Stereo=>&[FrontLeft,FrontRight],
  Channels::StereoLfe=>&[FrontLeft,FrontRight,Lfe],Channels::Surround51=>&[FrontLeft,FrontRight,FrontCenter,Lfe,RearLeft,RearRight],
  Channels::Surround71=>&[FrontLeft,FrontRight,FrontCenter,Lfe,RearLeft,RearRight,SideLeft,SideRight],_=>&[]}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum ResampleQuality{Fastest,Low,Medium,High}
impl ResampleQuality{pub fn filter_taps(self)->usize{match self{Self::Fastest=>4,Self::Low=>16,Self::Medium=>64,Self::High=>256}}}
pub type SampleRate=f64;
pub const RATE_INVALID:SampleRate=0.0; pub const RATE_8000:SampleRate=8000.0; pub const RATE_16000:SampleRate=16000.0;
pub const RATE_11025:SampleRate=11025.0; pub const RATE_22050:SampleRate=22050.0; pub const RATE_32000:SampleRate=32000.0;
pub const RATE_44100:SampleRate=44100.0; pub const RATE_48000:SampleRate=48000.0; pub const RATE_88200:SampleRate=88200.0;
pub const RATE_96000:SampleRate=96000.0; pub const RATE_192000:SampleRate=192000.0;
pub fn nearest_standard_rate(rate:f64)->SampleRate{let all=[RATE_8000,RATE_11025,RATE_16000,RATE_22050,RATE_32000,RATE_44100,RATE_48000,RATE_88200,RATE_96000,RATE_192000];
 all.into_iter().min_by(|a,b|(a-rate).abs().partial_cmp(&(b-rate).abs()).unwrap()).unwrap()}
impl Specs{pub fn is_valid(&self)->bool{self.rate>0.0&&self.channels>0}
 pub fn samples_for_seconds(&self,s:f64)->usize{(self.rate*s).round().max(0.0) as usize}
 pub fn seconds_for_samples(&self,n:usize)->f64{if self.rate>0.0{n as f64/self.rate}else{0.0}}}
#[cfg(test)] mod tests{use super::*;#[test] fn formats(){assert_eq!(SampleFormat::S24.bytes(),3);assert_eq!(Channels::from_count(6),Channels::Surround51);
 assert_eq!(Channel::layout(Channels::Stereo).len(),2);assert_eq!(nearest_standard_rate(44000.0),44100.0);
 let d=DeviceSpecs{format:SampleFormat::Invalid,rate:0.0,channels:0}.with_defaults();assert_eq!(d.frame_bytes(),8);}}
