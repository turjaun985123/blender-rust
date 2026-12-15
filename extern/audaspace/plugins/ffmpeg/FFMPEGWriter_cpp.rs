//! Rust port of `extern/audaspace/plugins/ffmpeg/FFMPEGWriter.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/ffmpeg/FFMPEGWriter.cpp";
pub const ORIGINAL_LINES: u32 = 655;
pub const STATUS: &str = "written-partial: libavformat/libavcodec encode/mux body (avcodec_send_frame, av_interleaved_write_frame, trailer) unported";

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

/// Encoder buffering model: accumulates input until a full codec frame,
/// converts format, and emits packets (byte blocks) in order.
#[derive(Clone,Debug)] pub struct FfmpegWriter{filename:String,specs:DeviceSpecs,format:String,
 codec:String,bitrate:u32,position:i64,pending:Vec<f32>,packets:Vec<Vec<u8>>,pts:i64,flushed:bool}
impl FfmpegWriter{pub fn open(filename:&str,mut specs:DeviceSpecs,format:&str,codec:&str,
   bitrate:u32,supported_rates:&[i32],supported_formats:&[SampleFormat])->Result<Self,String>{
  if filename.is_empty(){return Err("FFMPEGWriter: empty filename".into());}
  specs.rate=choose_sample_rate(specs.rate,supported_rates);
  specs.format=choose_sample_format(specs.format,supported_formats);
  if specs.channels==0{specs.channels=2;}
  Ok(Self{filename:filename.to_string(),specs,format:format.to_string(),
   codec:if codec.is_empty(){ContainerFormat::from_name(format).default_codec().to_string()}
         else{codec.to_string()},bitrate,position:0,pending:Vec::new(),
   packets:Vec::new(),pts:0,flushed:false})}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 pub fn device_specs(&self)->DeviceSpecs{self.specs}
 pub fn frame_size(&self)->usize{ContainerFormat::from_name(&self.format)
  .fixed_frame_size().unwrap_or(AUD_DEFAULT_BUFFER_SIZE)}
 fn encode_frame(&mut self,frame:&[f32]){let mut bytes=Vec::with_capacity(frame.len()*self.specs.format.bytes());
  for &s in frame{convert_sample(s,self.specs.format,&mut bytes);}
  self.packets.push(bytes);self.pts+=self.frame_size()as i64;}
 /// Write interleaved float frames; full codec frames are encoded eagerly.
 pub fn write(&mut self,samples:&[f32])->usize{let ch=self.specs.channels.max(1);
  let frames=samples.len()/ch;self.pending.extend_from_slice(&samples[..frames*ch]);
  let fs=self.frame_size();
  while self.pending.len()>=fs*ch{let frame:Vec<f32>=self.pending.drain(..fs*ch).collect();
   self.encode_frame(&frame);}
  self.position+=frames as i64;frames}
 /// Flush: pad the final partial frame with silence and encode it.
 pub fn flush(&mut self){if self.flushed{return;}self.flushed=true;
  if !self.pending.is_empty(){let ch=self.specs.channels.max(1);let fs=self.frame_size();
   self.pending.resize(fs*ch,0.0);let frame=std::mem::take(&mut self.pending);
   self.encode_frame(&frame);}}
 pub fn packets(&self)->&[Vec<u8>]{&self.packets}
 pub fn next_pts(&self)->i64{self.pts}
 pub fn estimated_bytes(&self)->usize{self.packets.iter().map(|p|p.len()).sum()}}
#[cfg(test)] mod tests{use super::*;#[test] fn encode_buffering(){
 let mut w=FfmpegWriter::open("a.mp3",DeviceSpecs{format:SampleFormat::Float32,rate:44000.0,channels:1},
  "mp3","",128000,&[44100],&[SampleFormat::S16]).unwrap();
 assert_eq!(w.device_specs().rate,44100.0);assert_eq!(w.device_specs().format,SampleFormat::S16);
 w.write(&vec![0.0;1152]);assert_eq!(w.packets().len(),1);
 w.write(&vec![0.0;100]);assert_eq!(w.packets().len(),1);w.flush();
 assert_eq!(w.packets().len(),2);assert_eq!(w.get_position(),1252);}}
