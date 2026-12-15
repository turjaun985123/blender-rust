//! Rust port of `extern/audaspace/src/sequence/Superpose.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/Superpose.cpp";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

/// Factory sound wrapping `sound_id`; creates a SuperposeReader.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Superpose { pub sound_id: u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ReaderSpec { pub sound_id: u64, pub kind: &'static str }
impl Superpose {
    pub fn new(sound_id:u64)->Self{ Self{sound_id} }
    pub fn get_sound(&self)->u64{ self.sound_id }
    pub fn create_reader(&self)->ReaderSpec{ ReaderSpec{sound_id:self.sound_id,kind:"SuperposeReader"} }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn factory(){ assert_eq!(Superpose::new(9).create_reader().kind,"SuperposeReader"); } }
