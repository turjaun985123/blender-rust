//! Rust port of `extern/audaspace/src/sequence/DoubleReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/DoubleReader.cpp";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

/// Plays a sound twice in sequence (second pass after first ends).
pub struct DoubleReader { pub samples: Vec<f32>, pub channels: usize, pub rate: f64, position: i32 }
impl DoubleReader {
    pub fn new(samples:Vec<f32>,channels:usize,rate:f64)->Self{ Self{samples,channels:channels.max(1),rate,position:0} }
    fn frames(&self)->i32{ (self.samples.len()/self.channels) as i32 }
    pub fn is_seekable(&self)->bool{ true }
    pub fn get_length(&self)->i32{ self.frames()*2 }
    pub fn get_position(&self)->i32{ self.position }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,position:i32){ self.position=position.clamp(0,self.get_length()); }
    pub fn read(&mut self,out:&mut [f32])->(usize,bool){
        let want=out.len()/self.channels; let mut n=0;
        while n<want && self.position<self.get_length() {
            let src=(self.position%self.frames().max(1)) as usize;
            out[n*self.channels..(n+1)*self.channels].copy_from_slice(&self.samples[src*self.channels..(src+1)*self.channels]);
            self.position+=1; n+=1;
        } (n,self.position>=self.get_length())
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn twice(){ let mut r=DoubleReader::new(vec![1.0,2.0],1,48000.0);
   assert_eq!(r.get_length(),4); let mut b=[0f32;4]; assert_eq!(r.read(&mut b),(4,true)); assert_eq!(b,[1.0,2.0,1.0,2.0]); } }
