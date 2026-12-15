//! Rust port of `extern/audaspace/src/respec/JOSResample.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/JOSResample.cpp";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResampleQuality { Low, Medium, High }
/// SpecsChanger factory: wraps a sound and creates a JosResampleReader at `rate`.
#[derive(Clone,Debug)] pub struct JosResample { pub sound_id: u64, pub rate: f64, pub quality: ResampleQuality, }
#[derive(Clone,Debug,PartialEq)] pub struct ReaderSpec { pub sound_id: u64, pub rate: f64, pub kind: &'static str }
impl JosResample {
    pub fn new(sound_id:u64,rate:f64,quality:ResampleQuality)->Self{ Self{sound_id,rate,quality} }
    pub fn get_sound(&self)->u64{ self.sound_id }
    pub fn get_specs(&self,channels:usize)->(f64,usize){ (self.rate,channels) }
    pub fn create_reader(&self)->ReaderSpec{ ReaderSpec{sound_id:self.sound_id,rate:self.rate,kind:"JosResampleReader"} }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn factory(){ let s=JosResample::new(7,44100.0,ResampleQuality::Medium);
   assert_eq!(s.create_reader().kind,"JosResampleReader"); assert_eq!(s.get_specs(2),(44100.0,2)); } }
