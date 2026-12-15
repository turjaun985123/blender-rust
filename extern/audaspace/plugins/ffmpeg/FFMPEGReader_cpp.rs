//! Rust port of `extern/audaspace/plugins/ffmpeg/FFMPEGReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/ffmpeg/FFMPEGReader.cpp";
pub const ORIGINAL_LINES: u32 = 583;
pub const STATUS: &str = "written-partial: libavformat/libavcodec demux/decode body (avformat_open_input, avcodec_send_packet/receive_frame, swresample) unported";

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

/// Decoded packet queue model of the FFmpeg reader.
#[derive(Clone,Debug)] pub struct FfmpegReader{filename:String,stream:usize,specs:DeviceSpecs,
 length:i64,position:i64,start_time:f64,queue:std::collections::VecDeque<Vec<f32>>,queued_frames:usize,eof:bool}
impl FfmpegReader{pub fn open(filename:&str,stream:usize,specs:DeviceSpecs,length:i64)->Result<Self,String>{
  if filename.is_empty(){return Err("FFMPEGReader: empty filename".into());}
  if specs.rate<=0.0||specs.channels==0{return Err("FFMPEGReader: invalid specs".into());}
  Ok(Self{filename:filename.to_string(),stream,specs,length:length.max(0),position:0,
   start_time:0.0,queue:Default::default(),queued_frames:0,eof:false})}
 pub fn is_seekable(&self)->bool{true}
 pub fn get_length(&self)->i64{self.length} pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 /// Seek target in stream time-base units (pts), as av_seek_frame receives.
 pub fn seek_pts(&self,position:i64,time_base_num:i64,time_base_den:i64)->i64{
  if self.specs.rate<=0.0||time_base_num==0{0}
  else{((position as f64/self.specs.rate)*(time_base_den as f64/time_base_num as f64)).round()as i64}}
 pub fn seek(&mut self,position:i64){self.position=position.clamp(0,self.length);
  self.queue.clear();self.queued_frames=0;self.eof=false;}
 /// Position from a packet pts (inverse of seek_pts, minus start_time).
 pub fn position_from_pts(&self,pts:i64,time_base_num:i64,time_base_den:i64)->i64{
  if time_base_den==0{return self.position;}
  let t=pts as f64*time_base_num as f64/time_base_den as f64-self.start_time;
  (t*self.specs.rate).round().max(0.0)as i64}
 /// Feed one decoded frame (interleaved floats); planar input is
 /// deinterleaved by `deinterleave_planar` before queueing upstream.
 pub fn push_decoded(&mut self,samples:Vec<f32>){let ch=self.specs.channels.max(1);
  self.queued_frames+=samples.len()/ch;self.queue.push_back(samples);}
 pub fn deinterleave_planar(planes:&[Vec<f32>])->Vec<f32>{let frames=planes.first().map(|p|p.len()).unwrap_or(0);
  let mut out=vec![0.0;frames*planes.len()];
  for (c,plane) in planes.iter().enumerate(){for f in 0..frames.min(plane.len()){out[f*planes.len()+c]=plane[f];}}out}
 pub fn set_eof(&mut self){self.eof=true;} pub fn is_eof(&self)->bool{self.eof&&self.queued_frames==0}
 /// Read up to `frames` frames into out; returns frames read.
 pub fn read(&mut self,out:&mut [f32])->usize{let ch=self.specs.channels.max(1);
  let want=out.len()/ch;let mut done=0usize;
  while done<want{let Some(mut front)=self.queue.pop_front()else{break};
   let avail=front.len()/ch;let take=avail.min(want-done);
   out[done*ch..(done+take)*ch].copy_from_slice(&front[..take*ch]);
   done+=take;self.queued_frames-=take;
   if take<avail{front.drain(..take*ch);self.queue.push_front(front);}}
  self.position+=done as i64;done}
 pub fn query_streams(streams:&[StreamInfo])->Vec<StreamInfo>{
  streams.iter().filter(|s|s.specs.channels>0&&s.specs.rate>0.0).cloned().collect()}}
#[cfg(test)] mod tests{use super::*;#[test] fn decode_queue(){
 let mut r=FfmpegReader::open("a.flac",0,DeviceSpecs{format:SampleFormat::Float32,rate:48000.0,channels:2},96000).unwrap();
 r.push_decoded(FfmpegReader::deinterleave_planar(&[vec![1.0,0.5],vec![-1.0,-0.5]]));
 let mut out=[0.0;4];assert_eq!(r.read(&mut out),2);assert_eq!(out,[1.0,-1.0,0.5,-0.5]);
 assert_eq!(r.seek_pts(48000,1,48000),48000);assert_eq!(r.position_from_pts(48000,1,48000),48000);
 assert!(FfmpegReader::open("",0,r.specs,0).is_err());}}
