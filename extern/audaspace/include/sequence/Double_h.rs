//! Rust port of `extern/audaspace/include/sequence/Double.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/Double.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

/// Sound that plays another sound twice; creates a DoubleReader.
#[derive(Clone,Debug,PartialEq)] pub struct Double{pub sound_id:u64}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub sound_id:u64,pub kind:&'static str,pub passes:usize}
impl Double{pub fn new(sound_id:u64)->Self{Self{sound_id}}
 pub fn get_sound(&self)->u64{self.sound_id}
 pub fn create_reader(&self)->ReaderPlan{ReaderPlan{sound_id:self.sound_id,kind:"DoubleReader",passes:2}}
 pub fn total_length(&self,source_length:i64)->i64{source_length.max(0)*2}
 pub fn total_seconds(&self,source_seconds:f64)->f64{source_seconds.max(0.0)*2.0}}
#[cfg(test)] mod tests{use super::*;#[test] fn plan(){let d=Double::new(5);
 assert_eq!(d.create_reader().passes,2);assert_eq!(d.total_length(44100),88200);}}
