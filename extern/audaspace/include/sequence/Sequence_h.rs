//! Rust port of `extern/audaspace/include/sequence/Sequence.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/Sequence.h";
pub const ORIGINAL_LINES: u32 = 213;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DistanceModel{Invalid,Inverse,InverseClamped,Linear,LinearClamped,Exponential,ExponentialClamped}
impl DistanceModel{pub fn gain(self,distance:f32,reference:f32,max:f32,attenuation:f32)->f32{
 let d=distance.max(0.0);let r=reference.max(f32::EPSILON);
 match self{Self::Invalid=>1.0,
  Self::Inverse=>r/(r+attenuation*(d-r).max(0.0)),
  Self::InverseClamped=>{let dc=d.clamp(r,max.max(r));r/(r+attenuation*(dc-r))}
  Self::Linear=>(1.0-attenuation*(d-r)/(max-r).max(f32::EPSILON)).clamp(0.0,1.0),
  Self::LinearClamped=>{let dc=d.clamp(r,max.max(r));(1.0-attenuation*(dc-r)/(max-r).max(f32::EPSILON)).clamp(0.0,1.0)}
  Self::Exponential=>(d.max(r)/r).powf(-attenuation),
  Self::ExponentialClamped=>(d.clamp(r,max.max(r))/r).powf(-attenuation)}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType{Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale}

#[derive(Clone,Debug,PartialEq)] pub struct EntryRef{pub id:i32,pub sound_id:u64,pub begin:f64,pub end:f64,pub skip:f64}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub kind:&'static str,pub specs:Specs,pub quality:u8}
/// User-facing sequence sound delegating to shared SequenceData.
#[derive(Clone,Debug)] pub struct Sequence{specs:Specs,fps:f32,muted:bool,speed_of_sound:f32,
 doppler_factor:f32,distance_model:DistanceModel,entries:Vec<EntryRef>,next_id:i32,
 reference:std::collections::HashMap<(Vec<i32>,i32,AnimateablePropertyType),f32>}
impl Sequence{pub fn new(specs:Specs,fps:f32,muted:bool)->Self{Self{specs,fps,muted,speed_of_sound:343.3,
  doppler_factor:1.0,distance_model:DistanceModel::InverseClamped,entries:Vec::new(),next_id:0,
  reference:std::collections::HashMap::new()}}
 pub fn get_specs(&self)->Specs{self.specs} pub fn set_specs(&mut self,s:Specs){self.specs=s;}
 pub fn get_fps(&self)->f32{self.fps} pub fn set_fps(&mut self,f:f32){if f>0.0{self.fps=f;}}
 pub fn mute(&mut self,m:bool){self.muted=m;} pub fn is_muted(&self)->bool{self.muted}
 pub fn get_speed_of_sound(&self)->f32{self.speed_of_sound} pub fn set_speed_of_sound(&mut self,s:f32){if s>0.0{self.speed_of_sound=s;}}
 pub fn get_doppler_factor(&self)->f32{self.doppler_factor} pub fn set_doppler_factor(&mut self,f:f32){self.doppler_factor=f.max(0.0);}
 pub fn get_distance_model(&self)->DistanceModel{self.distance_model} pub fn set_distance_model(&mut self,m:DistanceModel){self.distance_model=m;}
 pub fn add(&mut self,sound_id:u64,begin:f64,end:f64,skip:f64)->i32{self.next_id+=1;
  self.entries.push(EntryRef{id:self.next_id,sound_id,begin,end,skip});self.next_id}
 pub fn remove(&mut self,id:i32)->bool{let n=self.entries.len();self.entries.retain(|e|e.id!=id);self.entries.len()!=n}
 pub fn duration(&self)->f64{self.entries.iter().map(|e|e.end).fold(0.0,f64::max)}
 pub fn add_reference_anim_property(&mut self,reference:&[i32],entry:i32,t:AnimateablePropertyType,value:f32){
  self.reference.entry((reference.to_vec(),entry,t)).or_insert(value);}
 pub fn set_reference_anim_property(&mut self,reference:&[i32],entry:i32,t:AnimateablePropertyType,value:f32){
  self.reference.insert((reference.to_vec(),entry,t),value);}
 pub fn clear_reference_anim_properties(&mut self){self.reference.clear();}
 pub fn create_reader(&self)->ReaderPlan{ReaderPlan{kind:"SequenceReader",specs:self.specs,quality:2}}
 pub fn create_quality_reader(&self,quality:u8)->ReaderPlan{ReaderPlan{kind:"SequenceReader",specs:self.specs,quality:quality.min(3)}}
 pub fn create_reference_reader(&self,reference:&[i32])->ReaderPlan{let _=reference;
  ReaderPlan{kind:"SequenceReader(reference)",specs:self.specs,quality:2}}}
#[cfg(test)] mod tests{use super::*;#[test] fn seq(){let mut s=Sequence::new(Specs{rate:48000.0,channels:2},24.0,false);
 let id=s.add(1,0.0,4.0,0.0);s.add(2,2.0,6.0,0.0);assert_eq!(s.duration(),6.0);
 assert!(s.remove(id));assert_eq!(s.create_quality_reader(9).quality,3);}}
