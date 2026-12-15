//! Rust port of `extern/audaspace/src/sequence/SuperposeReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SuperposeReader.cpp";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";

/// Overlays (sums) two readers sample-by-sample; length = longer input,
/// shorter input contributes silence after its end.
pub struct SuperposeReader { pub a: Vec<f32>, pub b: Vec<f32>, pub channels: usize, pub rate: f64, position: i32 }
impl SuperposeReader {
    pub fn new(a:Vec<f32>,b:Vec<f32>,channels:usize,rate:f64)->Self{ Self{a,b,channels:channels.max(1),rate,position:0} }
    pub fn is_seekable(&self)->bool{ true }
    pub fn get_length(&self)->i32{ (self.a.len().max(self.b.len())/self.channels) as i32 }
    pub fn get_position(&self)->i32{ self.position }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,p:i32){ self.position=p.clamp(0,self.get_length()); }
    fn at(v:&[f32],idx:usize)->f32{ v.get(idx).copied().unwrap_or(0.0) }
    pub fn read(&mut self,out:&mut [f32])->(usize,bool){
        let want=out.len()/self.channels; let mut n=0;
        while n<want && self.position<self.get_length() {
            for c in 0..self.channels { let i=self.position as usize*self.channels+c;
                out[n*self.channels+c]=Self::at(&self.a,i)+Self::at(&self.b,i); }
            self.position+=1; n+=1;
        } (n,self.position>=self.get_length())
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn overlay(){ let mut r=SuperposeReader::new(vec![1.0,1.0],vec![0.5],1,48000.0);
   let mut b=[0f32;2]; assert_eq!(r.read(&mut b),(2,true)); assert_eq!(b,[1.5,1.0]); } }
