//! Rust port of `extern/audaspace/src/respec/SpecsChanger.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/SpecsChanger.cpp";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// Base for sounds that change specs (rate/channels) of a wrapped sound.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs { pub rate: f64, pub channels: usize }
#[derive(Clone,Debug)] pub struct SpecsChanger { sound_id: u64, specs: Specs }
impl SpecsChanger {
    pub fn new(sound_id:u64,specs:Specs)->Self{ Self{sound_id,specs} }
    pub fn get_sound(&self)->u64{ self.sound_id }
    pub fn get_specs(&self)->Specs{ self.specs }
    pub fn set_specs(&mut self,specs:Specs){ self.specs=specs; }
    /// Reader descriptor a subclass would instantiate for the wrapped sound.
    pub fn get_reader(&self)->(u64,Specs){ (self.sound_id,self.specs) }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn wraps(){ let mut s=SpecsChanger::new(3,Specs{rate:44100.0,channels:2});
   assert_eq!(s.get_reader(),(3,Specs{rate:44100.0,channels:2}));
   s.set_specs(Specs{rate:48000.0,channels:1}); assert_eq!(s.get_specs().channels,1); } }
