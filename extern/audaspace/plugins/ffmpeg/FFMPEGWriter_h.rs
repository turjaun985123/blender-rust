//! Rust port of `extern/audaspace/plugins/ffmpeg/FFMPEGWriter.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/ffmpeg/FFMPEGWriter.h";
pub const ORIGINAL_LINES: u32 = 150;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ContainerFormat{Mp3,Ogg,Flac,Wav,Aac,Opus,Unknown}
impl ContainerFormat{pub fn from_name(name:&str)->Self{match name.to_ascii_lowercase().as_str(){
  "mp3"=>Self::Mp3,"ogg"|"oga"=>Self::Ogg,"flac"=>Self::Flac,"wav"=>Self::Wav,
  "aac"|"m4a"=>Self::Aac,"opus"=>Self::Opus,_=>Self::Unknown}}
 pub fn default_codec(self)->&'static str{match self{Self::Mp3=>"libmp3lame",Self::Ogg=>"libvorbis",
  Self::Flac=>"flac",Self::Wav=>"pcm_s16le",Self::Aac=>"aac",Self::Opus=>"libopus",Self::Unknown=>""}}
 pub fn fixed_frame_size(self)->Option<usize>{match self{Self::Mp3=>Some(1152),Self::Aac=>Some(1024),
  Self::Opus=>Some(960),_=>None}}}
/// Pick supported sample rate nearest to requested (writer negotiation).
pub fn choose_sample_rate(requested:f64,supported:&[i32])->f64{if supported.is_empty(){return requested;}
 *supported.iter().min_by(|a,b|(**a as f64-requested).abs()
  .partial_cmp(&(**b as f64-requested).abs()).unwrap()).unwrap()as f64}
/// Pick supported sample format, preferring exact then float then s16.
pub fn choose_sample_format(requested:SampleFormat,supported:&[SampleFormat])->SampleFormat{
 if supported.contains(&requested){requested}
 else if supported.contains(&SampleFormat::Float32){SampleFormat::Float32}
 else{supported.first().copied().unwrap_or(SampleFormat::S16)}}

/// FFmpeg-backed writer declaration: muxer + encoder state.
#[derive(Clone,Debug)] pub struct FfmpegWriter{filename:String,specs:DeviceSpecs,
 format:String,codec:String,bitrate:u32,position:i64,input_samples:usize}
impl FfmpegWriter{pub fn new(filename:&str,specs:DeviceSpecs,format:&str,codec:&str,bitrate:u32)->Self{
  Self{filename:filename.to_string(),specs,format:format.to_string(),
   codec:if codec.is_empty(){ContainerFormat::from_name(format).default_codec().to_string()}
         else{codec.to_string()},bitrate,position:0,input_samples:0}}
 pub fn filename(&self)->&str{&self.filename} pub fn codec(&self)->&str{&self.codec}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 pub fn device_specs(&self)->DeviceSpecs{self.specs}
 pub fn frame_size(&self)->usize{ContainerFormat::from_name(&self.format)
  .fixed_frame_size().unwrap_or(AUD_DEFAULT_BUFFER_SIZE)}}
#[cfg(test)] mod tests{use super::*;#[test] fn writer(){let w=FfmpegWriter::new("a.mp3",
 DeviceSpecs{format:SampleFormat::S16,rate:44100.0,channels:2},"mp3","",192000);
 assert_eq!(w.codec(),"libmp3lame");assert_eq!(w.frame_size(),1152);
 assert_eq!(choose_sample_rate(44000.0,&[44100,48000]),44100.0);}}
