//! Rust port of `extern/audaspace/src/util/BufferReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/BufferReader.cpp";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

/// Reader over an in-memory interleaved sample buffer.
pub struct BufferReader { pub samples:Vec<f32>, pub channels:usize, pub rate:f64, position:i32 }
impl BufferReader {
    pub fn new(samples:Vec<f32>,channels:usize,rate:f64)->Self{ Self{samples,channels:channels.max(1),rate,position:0} }
    pub fn is_seekable(&self)->bool{ true }
    pub fn get_length(&self)->i32{ (self.samples.len()/self.channels) as i32 }
    pub fn get_position(&self)->i32{ self.position }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,p:i32){ self.position=p.clamp(0,self.get_length()); }
    pub fn read(&mut self,out:&mut [f32])->(usize,bool){
        let want=out.len()/self.channels;
        let avail=(self.get_length()-self.position).max(0) as usize;
        let n=want.min(avail);
        let start=self.position as usize*self.channels;
        out[..n*self.channels].copy_from_slice(&self.samples[start..start+n*self.channels]);
        self.position+=n as i32; (n,self.position>=self.get_length())
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn reads(){ let mut r=BufferReader::new(vec![1.0,2.0,3.0,4.0],2,48000.0);
   assert_eq!(r.get_length(),2); let mut b=[0f32;2]; assert_eq!(r.read(&mut b),(1,false)); assert_eq!(b,[1.0,2.0]);
   r.seek(0); assert_eq!(r.get_position(),0); } }
