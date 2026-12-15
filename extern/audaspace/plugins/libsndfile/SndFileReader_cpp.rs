//! Rust port of `extern/audaspace/plugins/libsndfile/SndFileReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/libsndfile/SndFileReader.cpp";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial: libsndfile sf_open/sf_readf body unported";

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

/// libsndfile major format ids (SF_FORMAT_* high bits).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SfFormat{Wav,Aiff,Flac,Ogg,Au,Raw,Voc,Ircam,W64,Rf64,Caf,Unknown}
impl SfFormat{pub fn code(self)->i32{match self{Self::Wav=>0x010000,Self::Aiff=>0x020000,
  Self::Au=>0x030000,Self::Raw=>0x040000,Self::Voc=>0x080000,Self::Ircam=>0x0A0000,
  Self::W64=>0x0B0000,Self::Flac=>0x170000,Self::Caf=>0x180000,Self::Ogg=>0x200000,
  Self::Rf64=>0x220000,Self::Unknown=>0}}
 pub fn from_code(code:i32)->Self{match code&0x0FFF0000{0x010000=>Self::Wav,0x020000=>Self::Aiff,
  0x030000=>Self::Au,0x040000=>Self::Raw,0x080000=>Self::Voc,0x0A0000=>Self::Ircam,
  0x0B0000=>Self::W64,0x170000=>Self::Flac,0x180000=>Self::Caf,0x200000=>Self::Ogg,
  0x220000=>Self::Rf64,_=>Self::Unknown}}
 pub fn from_extension(ext:&str)->Self{match ext.to_ascii_lowercase().as_str(){
  "wav"=>Self::Wav,"aiff"|"aif"=>Self::Aiff,"flac"=>Self::Flac,"ogg"|"oga"=>Self::Ogg,
  "au"|"snd"=>Self::Au,"raw"=>Self::Raw,"voc"=>Self::Voc,"w64"=>Self::W64,
  "rf64"=>Self::Rf64,"caf"=>Self::Caf,_=>Self::Unknown}}}
/// libsndfile subtype ids (SF_FORMAT_* low bits) mapped to sample format.
pub fn subtype_format(code:i32)->SampleFormat{match code&0x0000FFFF{
 0x0001=>SampleFormat::S16,0x0002=>SampleFormat::S24,0x0003=>SampleFormat::S32,
 0x0004=>SampleFormat::U8,0x0006=>SampleFormat::Float32,0x0007=>SampleFormat::Float64,
 _=>SampleFormat::Invalid}}
pub fn format_subtype(f:SampleFormat)->i32{match f{SampleFormat::S16=>0x0001,
 SampleFormat::S24=>0x0002,SampleFormat::S32=>0x0003,SampleFormat::U8=>0x0004,
 SampleFormat::Float32=>0x0006,SampleFormat::Float64=>0x0007,SampleFormat::Invalid=>0}}

/// Buffered reader model over decoded interleaved samples.
#[derive(Clone,Debug)] pub struct SndFileReader{filename:String,specs:DeviceSpecs,
 samples:Vec<f32>,position:i64}
impl SndFileReader{pub fn open(filename:&str,specs:DeviceSpecs,samples:Vec<f32>)->Result<Self,String>{
  if filename.is_empty(){return Err("SndFileReader: empty filename".into());}
  if specs.channels==0||specs.rate<=0.0{return Err("SndFileReader: invalid specs".into());}
  Ok(Self{filename:filename.to_string(),specs,samples,position:0})}
 pub fn is_seekable(&self)->bool{true}
 pub fn get_length(&self)->i64{(self.samples.len()/self.specs.channels.max(1))as i64}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{Specs{rate:self.specs.rate,channels:self.specs.channels}}
 pub fn seek(&mut self,p:i64){self.position=p.clamp(0,self.get_length());}
 pub fn read(&mut self,out:&mut [f32])->usize{let ch=self.specs.channels.max(1);
  let frames=(out.len()/ch).min((self.get_length()-self.position).max(0)as usize);
  let start=self.position as usize*ch;
  out[..frames*ch].copy_from_slice(&self.samples[start..start+frames*ch]);
  self.position+=frames as i64;frames}
 pub fn query_streams(specs:DeviceSpecs,frames:i64)->Vec<(DeviceSpecs,i64)>{vec![(specs,frames)]}}
#[cfg(test)] mod tests{use super::*;#[test] fn read(){let mut r=SndFileReader::open("a.wav",
 DeviceSpecs{format:SampleFormat::S16,rate:48000.0,channels:2},vec![1.0,2.0,3.0,4.0]).unwrap();
 let mut out=[0.0;2];assert_eq!(r.read(&mut out),1);assert_eq!(out,[1.0,2.0]);
 r.seek(0);assert_eq!(r.get_position(),0);}}
