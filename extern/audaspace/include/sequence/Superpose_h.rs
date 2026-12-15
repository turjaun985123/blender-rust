//! Rust port of `extern/audaspace/include/sequence/Superpose.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/sequence/Superpose.h";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

/// Sound superposing (mixing) two sounds; creates SuperposeReader.
#[derive(Clone,Debug,PartialEq)] pub struct Superpose{pub sound1:u64,pub sound2:u64}
#[derive(Clone,Debug,PartialEq)] pub struct ReaderPlan{pub sound1:u64,pub sound2:u64,pub kind:&'static str}
impl Superpose{pub fn new(sound1:u64,sound2:u64)->Self{Self{sound1,sound2}}
 pub fn create_reader(&self)->ReaderPlan{ReaderPlan{sound1:self.sound1,sound2:self.sound2,kind:"SuperposeReader"}}
 pub fn total_length(&self,l1:i64,l2:i64)->i64{l1.max(l2).max(0)}}
#[cfg(test)] mod tests{use super::*;#[test] fn plan(){let s=Superpose::new(1,2);
 assert_eq!(s.create_reader().kind,"SuperposeReader");assert_eq!(s.total_length(3,9),9);}}
