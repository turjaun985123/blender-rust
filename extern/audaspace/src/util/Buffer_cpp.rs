//! Rust port of `extern/audaspace/src/util/Buffer.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/Buffer.cpp";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

/// Byte buffer (upstream: 32-byte aligned allocation; here Vec<u8>).
/// getSize is in bytes; resize/assureSize grow capacity as upstream.
#[derive(Clone,Debug,Default)] pub struct Buffer { data: Vec<u8> }
impl Buffer {
    pub fn new(size:usize)->Self{ Self{data:vec![0;size]} }
    pub fn from_bytes(data:Vec<u8>)->Self{ Self{data} }
    pub fn get_buffer(&self)->&[u8]{ &self.data }
    pub fn get_buffer_mut(&mut self)->&mut [u8]{ &mut self.data }
    pub fn get_size(&self)->usize{ self.data.len() }
    pub fn resize(&mut self,size:usize){ self.data.resize(size,0); }
    /// Grow only if smaller than `size` (upstream assureSize).
    pub fn assure_size(&mut self,size:usize){ if self.data.len()<size { self.data.resize(size,0); } }
    /// View as f32 samples (little-endian), truncating a partial sample.
    pub fn as_samples(&self)->Vec<f32>{ self.data.chunks_exact(4).map(|c|f32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect() }
    pub fn set_samples(&mut self,samples:&[f32]){ self.data.clear(); for s in samples { self.data.extend_from_slice(&s.to_le_bytes()); } }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn buffer(){ let mut b=Buffer::new(4); assert_eq!(b.get_size(),4);
   b.assure_size(2); assert_eq!(b.get_size(),4); b.assure_size(8); assert_eq!(b.get_size(),8);
   b.set_samples(&[0.5,-1.0]); assert_eq!(b.as_samples(),vec![0.5,-1.0]); b.resize(4); assert_eq!(b.get_size(),4); } }
