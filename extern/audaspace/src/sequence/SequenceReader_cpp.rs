//! Rust port of `extern/audaspace/src/sequence/SequenceReader.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/SequenceReader.cpp";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written-partial: per-entry device mixing/3D rendering simplified to sample placement with volume/panning";

/// One placed clip inside a sequence.
#[derive(Clone,Debug)] pub struct Clip { pub samples:Vec<f32>, pub begin_frame:i64, pub skip_frames:i64,
    pub volume:f32, pub panning:f32, pub muted:bool }
/// Renders sequenced clips into an interleaved stream: entries start/stop
/// at their frames, overlapping entries sum (upstream via Mixer+handles).
pub struct SequenceReader { pub clips:Vec<Clip>, pub channels:usize, pub rate:f64, pub muted:bool, position:i32 }
impl SequenceReader {
    pub fn new(channels:usize,rate:f64)->Self{ Self{clips:Vec::new(),channels:channels.max(1),rate,muted:false,position:0} }
    pub fn add(&mut self,clip:Clip){ self.clips.push(clip); }
    pub fn is_seekable(&self)->bool{ true }
    pub fn get_length(&self)->i32{ self.clips.iter().map(|c|{
        let len=(c.samples.len()/self.channels) as i64-c.skip_frames;
        (c.begin_frame+len.max(0)) as i32 }).max().unwrap_or(0) }
    pub fn get_position(&self)->i32{ self.position }
    pub fn get_specs(&self)->(f64,usize){ (self.rate,self.channels) }
    pub fn seek(&mut self,p:i32){ self.position=p.clamp(0,self.get_length()); }
    pub fn read(&mut self,out:&mut [f32])->(usize,bool){
        out.iter_mut().for_each(|v|*v=0.0);
        let want=out.len()/self.channels; let total=self.get_length();
        let n=want.min((total-self.position).max(0) as usize);
        if !self.muted {
            for clip in &self.clips { if clip.muted {continue;}
                for i in 0..n {
                    let frame=self.position as i64+i as i64;
                    let src=frame-clip.begin_frame+clip.skip_frames;
                    if src<0||src as usize>=clip.samples.len()/self.channels {continue;}
                    for c in 0..self.channels {
                        // simple equal-power-ish pan for stereo, unity otherwise
                        let pan=if self.channels==2 { if c==0 {(1.0-clip.panning).min(1.0)} else {(1.0+clip.panning).min(1.0)} } else {1.0};
                        out[i*self.channels+c]+=clip.samples[src as usize*self.channels+c]*clip.volume*pan;
                    }
                }
            }
        }
        self.position+=n as i32; (n,self.position>=total)
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn placement(){ let mut r=SequenceReader::new(1,48000.0);
   r.add(Clip{samples:vec![1.0,1.0],begin_frame:1,skip_frames:0,volume:0.5,panning:0.0,muted:false});
   r.add(Clip{samples:vec![2.0],begin_frame:0,skip_frames:0,volume:1.0,panning:0.0,muted:false});
   assert_eq!(r.get_length(),3); let mut b=[0f32;3]; assert_eq!(r.read(&mut b),(3,true)); assert_eq!(b,[2.0,0.5,0.5]); } }
