//! Rust port of `extern/audaspace/include/sequence/PingPong.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/PingPong.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

/// Sound playing source forwards then backwards (ping-pong loop unit).
#[derive(Clone,Debug,PartialEq)] pub struct PingPong{pub sound_id:u64}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub sound_id:u64,pub kind:&'static str}
impl PingPong{pub fn new(sound_id:u64)->Self{Self{sound_id}}
 pub fn get_sound(&self)->u64{self.sound_id}
 pub fn create_reader(&self)->ReaderPlan{ReaderPlan{sound_id:self.sound_id,kind:"PingPongReader"}}
 /// Forward+reverse length; the turning frame is not duplicated.
 pub fn total_length(&self,source_length:i64)->i64{if source_length<=1{source_length.max(0)}else{2*source_length-2}}
 /// Source frame index for output frame `pos` within one ping-pong cycle.
 pub fn map_frame(&self,pos:i64,source_length:i64)->i64{if source_length<=1{return 0;}
  let cycle=2*source_length-2;let p=pos.rem_euclid(cycle);
  if p<source_length{p}else{cycle-p}}}
#[cfg(test)] mod tests{use super::*;#[test] fn map(){let p=PingPong::new(1);
 assert_eq!(p.total_length(5),8);let seq:Vec<_>=(0..8).map(|i|p.map_frame(i,5)).collect();
 assert_eq!(seq,vec![0,1,2,3,4,3,2,1]);}}
