//! Rust port of `extern/audaspace/src/respec/LinearResampleReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/LinearResampleReader.cpp";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";

/// Linear-interpolation resampling reader (interleaved f32 in memory).
pub struct LinearResampleReader {
    pub samples: Vec<f32>, pub channels: usize, pub source_rate: f64,
    pub rate: f64, position: f64, // fractional output-frame position
}
impl LinearResampleReader {
    pub fn new(samples:Vec<f32>,channels:usize,source_rate:f64,rate:f64)->Self{
        Self{samples,channels:channels.max(1),source_rate,rate,position:0.0} }
    pub fn set_rate(&mut self,rate:f64){ self.rate=rate; }
    pub fn get_rate(&self)->f64{ self.rate }
    fn in_frames(&self)->usize{ self.samples.len()/self.channels }
    pub fn get_length(&self)->i32{ if self.rate<=0.0 {0} else {(self.in_frames() as f64*self.rate/self.source_rate) as i32} }
    pub fn get_position(&self)->i32{ self.position as i32 }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,position:i32){ self.position=position.max(0) as f64; }
    fn sample_at(&self,in_pos:f64,chan:usize)->f32{
        if self.in_frames()==0 { return 0.0; }
        let i=in_pos.floor(); let f=(in_pos-i) as f32; let i=i as i64;
        let get=|idx:i64| if idx<0||idx as usize>=self.in_frames() {0.0} else {self.samples[idx as usize*self.channels+chan]};
        get(i)*(1.0-f)+get(i+1)*f
    }
    pub fn read(&mut self,buffer:&mut [f32])->(usize,bool){
        let want=buffer.len()/self.channels; let total=self.get_length() as f64;
        let step=self.source_rate/self.rate; let mut n=0;
        while n<want && self.position<total {
            for c in 0..self.channels { buffer[n*self.channels+c]=self.sample_at(self.position*step,c); }
            self.position+=1.0; n+=1;
        } (n,self.position>=total)
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn upsample_midpoint(){ let mut r=LinearResampleReader::new(vec![0.0,1.0],1,1.0,2.0);
   let mut b=[0f32;4]; let (n,_)=r.read(&mut b); assert_eq!(n,4); assert_eq!(b,[0.0,0.5,1.0,0.5]); }
 #[test] fn seek_and_length(){ let mut r=LinearResampleReader::new(vec![0.0;100],1,48000.0,24000.0);
   assert_eq!(r.get_length(),50); r.seek(10); assert_eq!(r.get_position(),10); } }
