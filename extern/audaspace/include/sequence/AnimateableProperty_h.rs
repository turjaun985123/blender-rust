//! Rust port of `extern/audaspace/include/sequence/AnimateableProperty.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/AnimateableProperty.h";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType{Volume,Panning,Pitch,Location,Orientation,TimeStretch,PitchScale}
impl AnimateablePropertyType{pub fn count(self)->usize{match self{Self::Location=>3,Self::Orientation=>4,_=>1}}
 pub fn default_value(self)->f32{match self{Self::Volume|Self::Pitch|Self::TimeStretch|Self::PitchScale=>1.0,_=>0.0}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Unknown{pub start:i64,pub end:i64}
/// Keyframed property sampled per frame; frames not yet written are
/// tracked as unknown ranges so readers can wait/fill correctly.
#[derive(Clone,Debug)] pub struct AnimateableProperty{count:usize,animated:bool,buffer_position:i64,
 frames:Vec<f32>,length:i64,unknown:Vec<Unknown>}
impl AnimateableProperty{pub fn new(count:usize)->Self{Self{count:count.max(1),animated:false,buffer_position:0,frames:Vec::new(),length:0,unknown:Vec::new()}}
 pub fn get_count(&self)->usize{self.count}
 pub fn is_animated(&self)->bool{self.animated}
 pub fn get_buffer_position(&self)->i64{self.buffer_position}
 pub fn get_buffer_length(&self)->i64{self.length}
 pub fn reset(&mut self){self.frames.clear();self.unknown.clear();self.length=0;self.buffer_position=0;self.animated=false;}
 fn ensure(&mut self,end_frame:i64){let need=(end_frame.max(0)as usize)*self.count;
  if self.frames.len()<need{self.frames.resize(need,0.0);}self.length=self.length.max(end_frame);}
 fn mark_known(&mut self,start:i64,end:i64){self.unknown.retain(|u|u.end<=start||u.start>=end);
  let mut next=Vec::new();for u in self.unknown.drain(..){if u.start<start{next.push(Unknown{start:u.start,end:start.min(u.end)});}
   if u.end>end{next.push(Unknown{start:end.max(u.start),end:u.end});}}self.unknown=next;}
 /// Write interleaved values starting at `position` (frame index).
 pub fn write(&mut self,position:i64,values:&[f32]){let n=values.len()/self.count;if n==0{return;}
  self.animated=true;self.ensure(position+n as i64);
  let base=(position.max(0)as usize)*self.count;self.frames[base..base+n*self.count].copy_from_slice(&values[..n*self.count]);
  self.mark_known(position,position+n as i64);}
 pub fn write_constant_range(&mut self,start:i64,end:i64,value:&[f32]){if end<=start{return;}self.animated=true;self.ensure(end);
  for f in start.max(0)..end{for c in 0..self.count{self.frames[f as usize*self.count+c]=value.get(c).copied().unwrap_or(0.0);}}
  self.mark_known(start,end);}
 pub fn mark_unknown(&mut self,start:i64,end:i64){if end>start{self.unknown.push(Unknown{start,end});self.unknown.sort_by_key(|u|u.start);}}
 pub fn discard_before(&mut self,position:i64){if position<=self.buffer_position{return;}
  let drop=((position-self.buffer_position)as usize*self.count).min(self.frames.len());
  self.frames.drain(..drop);self.buffer_position=position;
  self.unknown.retain(|u|u.end>position);}
 /// Read `frames` frames at absolute position; unknown/out-of-range = default fill.
 pub fn read(&self,position:i64,frames:usize,default:&[f32])->Vec<f32>{let mut out=vec![0.0;frames*self.count];
  for f in 0..frames{let abs=position+f as i64;let rel=abs-self.buffer_position;
   for c in 0..self.count{out[f*self.count+c]=if rel>=0&&(rel as usize)*self.count+c<self.frames.len()
     &&!self.unknown.iter().any(|u|abs>=u.start&&abs<u.end){self.frames[rel as usize*self.count+c]}
    else{default.get(c).copied().unwrap_or(0.0)};}}out}
 pub fn read_single(&self,position:i64,default:f32)->f32{self.read(position,1,&[default])[0]}
 pub fn get_unknown_frames_after(&self,position:i64)->i64{self.unknown.iter().filter(|u|u.end>position)
  .map(|u|u.start.max(position)).min().unwrap_or(i64::MAX)}
 pub fn read_frames(&self,position:i64,frames:usize)->Vec<f32>{self.read(position,frames,&vec![0.0;self.count])}}
#[cfg(test)] mod tests{use super::*;#[test] fn write_read(){let mut p=AnimateableProperty::new(1);
 p.write(0,&[0.0,0.5,1.0]);assert!(p.is_animated());assert_eq!(p.read_single(1,9.0),0.5);
 p.mark_unknown(1,2);assert_eq!(p.read_single(1,9.0),9.0);assert_eq!(p.get_unknown_frames_after(0),1);
 p.write_constant_range(3,5,&[2.0]);assert_eq!(p.read_single(4,0.0),2.0);p.discard_before(2);
 assert_eq!(p.get_buffer_position(),2);}}
