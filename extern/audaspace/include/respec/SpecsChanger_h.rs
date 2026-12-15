//! Rust port of `extern/audaspace/include/respec/SpecsChanger.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/SpecsChanger.h";
pub const ORIGINAL_LINES: u32 = 74;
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

/// Sound wrapper forcing a target DeviceSpecs on readers it creates.
#[derive(Clone,Debug)] pub struct SpecsChanger{specs:DeviceSpecs,pub sound_id:u64,pub source:Specs}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub sound_id:u64,pub from:Specs,pub to:DeviceSpecs,
 pub needs_resample:bool,pub needs_channel_map:bool,pub needs_convert:bool}
impl SpecsChanger{pub fn new(sound_id:u64,source:Specs,specs:DeviceSpecs)->Self{Self{specs:specs.with_defaults(),sound_id,source}}
 pub fn get_specs(&self)->DeviceSpecs{self.specs}
 pub fn get_sound(&self)->u64{self.sound_id}
 /// Reader chain plan: resample, then channel-map, then format-convert.
 pub fn get_reader(&self,source_format:SampleFormat)->ReaderPlan{ReaderPlan{sound_id:self.sound_id,from:self.source,to:self.specs,
  needs_resample:(self.source.rate-self.specs.rate).abs()>f64::EPSILON,
  needs_channel_map:self.source.channels!=self.specs.channels,
  needs_convert:source_format!=self.specs.format}}
 pub fn is_identity(&self,source_format:SampleFormat)->bool{let p=self.get_reader(source_format);
  !p.needs_resample&&!p.needs_channel_map&&!p.needs_convert}}
#[cfg(test)] mod tests{use super::*;#[test] fn plan(){let s=SpecsChanger::new(3,Specs{rate:44100.0,channels:1},
 DeviceSpecs{format:SampleFormat::S16,rate:48000.0,channels:2});let p=s.get_reader(SampleFormat::Float32);
 assert!(p.needs_resample&&p.needs_channel_map&&p.needs_convert);assert!(!s.is_identity(SampleFormat::Float32));}}
