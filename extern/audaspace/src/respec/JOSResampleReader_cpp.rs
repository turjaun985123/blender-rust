//! Rust port of `extern/audaspace/src/respec/JOSResampleReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/JOSResampleReader.cpp";
pub const ORIGINAL_LINES: u32 = 446;
pub const STATUS: &str = "written-partial: SIMD/OpMono/OpStereo specialisations and exact upstream buffer bookkeeping not ported; generic polyphase sinc resampling implemented";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResampleQuality { Low, Medium, High }
impl ResampleQuality {
    pub fn params(self) -> (usize, usize, f64, f64) { // (L, Nz, freq, Kaiser B)
        match self { Self::Low => (128,16,0.834068,10.0), Self::Medium => (500,42,0.916636,12.0), Self::High => (2304,136,0.964,16.0) }
    }
    pub fn len(self) -> usize { let (l,nz,_,_) = self.params(); l*nz }
}
fn bessel_i0(x:f64)->f64{ let mut s=1.0; let mut t=1.0; let y=x*x/4.0; for k in 1..60 { t*=y/((k*k) as f64); s+=t; if t<1e-18*s {break;} } s }
fn coeff(q:ResampleQuality, pos:f64)->f64{
    let (l,nz,freq,b)=q.params(); let max=(l*nz) as f64;
    if pos<0.0||pos>max { return 0.0; }
    let t=pos/l as f64; let x=t/nz as f64;
    let sinc=if (freq*t).abs()<1e-12 {1.0} else {(std::f64::consts::PI*freq*t).sin()/(std::f64::consts::PI*freq*t)};
    freq*sinc*bessel_i0(b*(1.0-x*x).max(0.0).sqrt())/bessel_i0(b)
}
/// Polyphase sinc resampler over interleaved f32 samples held in memory.
/// Mirrors seek/getLength/getPosition/getSpecs/read of the upstream reader.
pub struct JosResampleReader {
    pub samples: Vec<f32>, pub channels: usize, pub source_rate: f64,
    pub rate: f64, pub quality: ResampleQuality, position: f64, // output frames
}
impl JosResampleReader {
    pub fn new(samples:Vec<f32>,channels:usize,source_rate:f64,rate:f64,quality:ResampleQuality)->Self{
        Self{samples,channels:channels.max(1),source_rate,rate,quality,position:0.0} }
    pub fn set_rate(&mut self,rate:f64){ self.rate=rate; }
    pub fn get_rate(&self)->f64{ self.rate }
    fn in_frames(&self)->usize{ self.samples.len()/self.channels }
    pub fn get_length(&self)->i32{ if self.rate<=0.0 {0} else {(self.in_frames() as f64*self.rate/self.source_rate) as i32} }
    pub fn get_position(&self)->i32{ self.position as i32 }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,position:i32){ self.position=position.max(0) as f64; }
    pub fn reset(&mut self){ self.position=0.0; }
    /// One output frame: sum over the filter span. Cutoff scales down when
    /// downsampling (target_factor < 1) to avoid aliasing, as upstream.
    fn frame_at(&self,out_frame:f64,chan:usize)->f32{
        let ratio=self.source_rate/self.rate; // input frames per output frame
        let center=out_frame*ratio; let (_,nz,_,_)=self.quality.params();
        let scale=ratio.max(1.0); let span=(nz as f64)*scale;
        let start=(center-span).ceil() as i64; let end=(center+span).floor() as i64;
        let (l,_,_,_)=self.quality.params(); let mut acc=0.0f64;
        for i in start..=end {
            if i<0||i as usize>=self.in_frames() { continue; }
            let d=(center-i as f64)/scale;
            acc+=self.samples[i as usize*self.channels+chan] as f64*coeff(self.quality,d.abs()*l as f64)/scale;
        } acc as f32
    }
    /// Fills `buffer` (interleaved); returns (frames_written, eos).
    pub fn read(&mut self,buffer:&mut [f32])->(usize,bool){
        let want=buffer.len()/self.channels; let total=self.get_length() as f64;
        let mut n=0;
        while n<want && self.position<total {
            for c in 0..self.channels { buffer[n*self.channels+c]=self.frame_at(self.position,c); }
            self.position+=1.0; n+=1;
        } (n,self.position>=total)
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn identity_rate_preserves_dc(){ let mut r=JosResampleReader::new(vec![0.5;2000],1,48000.0,48000.0,ResampleQuality::Low);
   r.seek(500); let mut b=[0f32;16]; let (n,eos)=r.read(&mut b); assert_eq!(n,16); assert!(!eos);
   assert!(b.iter().all(|v|(v-0.5).abs()<0.02),"{b:?}"); }
 #[test] fn length_scales(){ let r=JosResampleReader::new(vec![0.0;960],2,48000.0,24000.0,ResampleQuality::Medium); assert_eq!(r.get_length(),240); } }
