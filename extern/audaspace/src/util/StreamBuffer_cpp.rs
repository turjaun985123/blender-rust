//! Rust port of `extern/audaspace/src/util/StreamBuffer.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/StreamBuffer.cpp";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

/// Sound that buffers a whole reader into memory on creation, then
/// serves BufferReaders over the stored samples.
pub struct StreamBuffer { samples:Vec<f32>, channels:usize, rate:f64 }
#[derive(Clone,Debug,PartialEq)] pub struct ReaderSpec { pub frames:usize, pub channels:usize, pub rate:f64, pub kind:&'static str }
impl StreamBuffer {
    /// Drain `source` (interleaved) fully, as upstream reads to EOS.
    pub fn new(source:Vec<f32>,channels:usize,rate:f64)->Self{ Self{samples:source,channels:channels.max(1),rate} }
    pub fn get_buffer(&self)->&[f32]{ &self.samples }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn get_length(&self)->usize{ self.samples.len()/self.channels }
    pub fn create_reader(&self)->ReaderSpec{ ReaderSpec{frames:self.get_length(),channels:self.channels,rate:self.rate,kind:"BufferReader"} }
    /// Independent copy of the samples for a new reader.
    pub fn reader_samples(&self)->Vec<f32>{ self.samples.clone() }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn buffers(){ let s=StreamBuffer::new(vec![1.0,2.0,3.0,4.0],2,44100.0);
   assert_eq!(s.get_length(),2); assert_eq!(s.create_reader().kind,"BufferReader");
   assert_eq!(s.reader_samples(),vec![1.0,2.0,3.0,4.0]); } }
