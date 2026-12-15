//! Rust port of `extern/audaspace/src/respec/Mixer.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/Mixer.cpp";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

/// Sums interleaved readers of identical specs into one stream.
/// Upstream Mixer::mix adds a reader's samples (optionally scaled);
/// read() drains the accumulated buffer and clears it.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs { pub rate: f64, pub channels: usize }
pub struct Mixer { specs: Specs, buffer: Vec<f32>, position: i32 }
impl Mixer {
    pub fn new(specs:Specs)->Self{ Self{specs,buffer:Vec::new(),position:0} }
    pub fn get_specs(&self)->Specs{ self.specs }
    pub fn set_specs(&mut self,specs:Specs){ self.specs=specs; self.clear(); }
    pub fn clear(&mut self){ self.buffer.clear(); }
    pub fn buffered_frames(&self)->usize{ self.buffer.len()/self.specs.channels.max(1) }
    /// Add `samples` (interleaved, same channel count) scaled by `volume`,
    /// growing the mix buffer with silence as needed.
    pub fn mix(&mut self,samples:&[f32],volume:f32){
        if samples.len()>self.buffer.len() { self.buffer.resize(samples.len(),0.0); }
        for (dst,src) in self.buffer.iter_mut().zip(samples) { *dst+=src*volume; }
    }
    /// Drain up to buffer.len() samples; remainder stays for next read.
    pub fn read(&mut self,out:&mut [f32])->(usize,bool){
        let n=out.len().min(self.buffer.len());
        out[..n].copy_from_slice(&self.buffer[..n]);
        self.buffer.drain(..n);
        self.position+=(n/self.specs.channels.max(1)) as i32;
        (n/self.specs.channels.max(1),self.buffer.is_empty())
    }
    pub fn get_position(&self)->i32{ self.position }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn sums_and_drains(){ let mut m=Mixer::new(Specs{rate:48000.0,channels:2});
   m.mix(&[1.0,0.5,0.0,0.0],1.0); m.mix(&[0.5,0.5],0.5);
   let mut out=[0f32;4]; let (frames,eos)=m.read(&mut out);
   assert_eq!((frames,eos),(2,true)); assert_eq!(out,[1.25,0.75,0.0,0.0]); }
 #[test] fn clear(){ let mut m=Mixer::new(Specs{rate:44100.0,channels:1}); m.mix(&[1.0],1.0); m.clear(); assert_eq!(m.buffered_frames(),0); } }
