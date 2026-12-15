//! Rust port of `extern/audaspace/plugins/ffmpeg/FFMPEGReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/ffmpeg/FFMPEGReader.h";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleFormat{Invalid,U8,S16,S24,S32,Float32,Float64}
impl SampleFormat{pub fn bytes(self)->usize{match self{Self::Invalid=>0,Self::U8=>1,Self::S16=>2,Self::S24=>3,Self::S32|Self::Float32=>4,Self::Float64=>8}}
 pub fn is_planar_name(name:&str)->bool{name.ends_with('p')}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs{pub rate:f64,pub channels:usize}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DeviceSpecs{pub format:SampleFormat,pub rate:f64,pub channels:usize}
impl DeviceSpecs{pub fn frame_bytes(&self)->usize{self.format.bytes()*self.channels}}
pub const AUD_DEFAULT_BUFFER_SIZE:usize=1024;
pub fn convert_sample(v:f32,format:SampleFormat,out:&mut Vec<u8>){let v=v.clamp(-1.0,1.0);
 match format{SampleFormat::U8=>out.push(((v*0.5+0.5)*255.0).round()as u8),
  SampleFormat::S16=>out.extend_from_slice(&((v*32767.0).round()as i16).to_le_bytes()),
  SampleFormat::S24=>out.extend_from_slice(&((v*8388607.0).round()as i32).to_le_bytes()[..3]),
  SampleFormat::S32=>out.extend_from_slice(&((v*2147483647.0).round()as i32).to_le_bytes()),
  SampleFormat::Float64=>out.extend_from_slice(&(v as f64).to_le_bytes()),
  _=>out.extend_from_slice(&v.to_le_bytes())}}
pub fn decode_sample(bytes:&[u8],format:SampleFormat)->f32{match format{
 SampleFormat::U8=>bytes.first().map(|b|*b as f32/127.5-1.0).unwrap_or(0.0),
 SampleFormat::S16=>{let mut a=[0u8;2];a.copy_from_slice(&bytes[..2.min(bytes.len())]);
  i16::from_le_bytes(a)as f32/32767.0}
 SampleFormat::S32=>{let mut a=[0u8;4];a.copy_from_slice(&bytes[..4.min(bytes.len())]);
  i32::from_le_bytes(a)as f32/2147483647.0}
 SampleFormat::Float64=>{let mut a=[0u8;8];a.copy_from_slice(&bytes[..8.min(bytes.len())]);
  f64::from_le_bytes(a)as f32}
 _=>{let mut a=[0u8;4];a.copy_from_slice(&bytes[..4.min(bytes.len())]);f32::from_le_bytes(a)}}}

#[derive(Clone,Debug,PartialEq)] pub struct StreamInfo{pub index:usize,pub specs:DeviceSpecs,
 pub start_time:f64,pub duration:f64}
/// Map an FFmpeg sample-format name to Audaspace format (planar -> packed twin).
pub fn convert_sample_format(name:&str)->SampleFormat{match name{
 "u8"|"u8p"=>SampleFormat::U8,"s16"|"s16p"=>SampleFormat::S16,
 "s32"|"s32p"=>SampleFormat::S32,"flt"|"fltp"=>SampleFormat::Float32,
 "dbl"|"dblp"=>SampleFormat::Float64,_=>SampleFormat::Invalid}}
pub fn channel_layout(channels:usize)->&'static str{match channels{
 1=>"mono",2=>"stereo",3=>"2.1",4=>"4.0",5=>"5.0",6=>"5.1",7=>"6.1",8=>"7.1",_=>"unknown"}}

/// FFmpeg-backed reader declaration: demuxer + decoder state.
#[derive(Clone,Debug)] pub struct FfmpegReader{filename:String,stream:usize,specs:DeviceSpecs,
 length:i64,position:i64,seekable:bool,start_time:f64,packet_buffer:Vec<u8>,packet_pos:usize}
impl FfmpegReader{pub fn new(filename:&str,stream:usize,specs:DeviceSpecs,length:i64)->Self{
  Self{filename:filename.to_string(),stream,specs,length:length.max(0),position:0,
   seekable:true,start_time:0.0,packet_buffer:Vec::new(),packet_pos:0}}
 pub fn filename(&self)->&str{&self.filename} pub fn stream(&self)->usize{self.stream}
 pub fn is_seekable(&self)->bool{self.seekable}
 pub fn get_length(&self)->i64{self.length} pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 pub fn device_specs(&self)->DeviceSpecs{self.specs}
 pub fn seek(&mut self,position:i64){self.position=position.clamp(0,self.length);
  self.packet_buffer.clear();self.packet_pos=0;}
 pub fn duration_seconds(&self)->f64{if self.specs.rate>0.0{self.length as f64/self.specs.rate}else{0.0}}
 pub fn query_streams(streams:&[StreamInfo])->Vec<StreamInfo>{streams.to_vec()}}
#[cfg(test)] mod tests{use super::*;#[test] fn reader(){let mut r=FfmpegReader::new("a.mp3",0,
 DeviceSpecs{format:SampleFormat::S16,rate:44100.0,channels:2},44100);
 assert_eq!(r.duration_seconds(),1.0);r.seek(999999);assert_eq!(r.get_position(),44100);
 assert_eq!(convert_sample_format("fltp"),SampleFormat::Float32);assert_eq!(channel_layout(6),"5.1");}}
