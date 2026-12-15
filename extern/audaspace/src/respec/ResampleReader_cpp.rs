//! Rust port of `extern/audaspace/src/respec/ResampleReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/ResampleReader.cpp";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

/// Base state shared by resampling readers: target sample rate.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ResampleReader { rate: f64, source_rate: f64 }
impl ResampleReader {
    pub fn new(source_rate:f64,rate:f64)->Self{ Self{rate,source_rate} }
    pub fn set_rate(&mut self,rate:f64){ self.rate=rate; }
    pub fn get_rate(&self)->f64{ self.rate }
    pub fn source_rate(&self)->f64{ self.source_rate }
    /// Output frames produced per input frame.
    pub fn factor(&self)->f64{ if self.source_rate>0.0 {self.rate/self.source_rate} else {0.0} }
    pub fn output_length(&self,input_frames:i32)->i32{ (input_frames as f64*self.factor()) as i32 }
    pub fn input_position(&self,output_frame:f64)->f64{ if self.factor()>0.0 {output_frame/self.factor()} else {0.0} }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn rate_math(){ let mut r=ResampleReader::new(48000.0,24000.0);
   assert_eq!(r.factor(),0.5); assert_eq!(r.output_length(100),50);
   r.set_rate(96000.0); assert_eq!(r.get_rate(),96000.0); assert_eq!(r.input_position(10.0),5.0); } }
