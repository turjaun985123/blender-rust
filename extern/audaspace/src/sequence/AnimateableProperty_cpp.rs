//! Rust port of `extern/audaspace/src/sequence/AnimateableProperty.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/sequence/AnimateableProperty.cpp";
pub const ORIGINAL_LINES: u32 = 522;
pub const STATUS: &str = "written-partial: upstream unknown-range cache/buffer-growth internals simplified to equivalent interval logic; locking is via &mut not ILockable mutex";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum AnimateablePropertyType {
    Volume, Panning, Pitch, Location, Orientation, TimeStretch, PitchScale }
impl AnimateablePropertyType {
    pub fn count(self)->usize{ match self { Self::Location=>3, Self::Orientation=>4, _=>1 } }
    pub fn is_3d(self)->bool{ matches!(self,Self::Location|Self::Orientation) }
}
/// Animation data for a float property: `count` floats per frame, frames
/// addressed by absolute frame number, with unknown (unwritten) ranges
/// that read back as the last known / default value. Mirrors upstream
/// write/writeConstantRange/read(discardBefore)/isAnimated semantics.
pub struct AnimateableProperty {
    pub property_type: AnimateablePropertyType, count: usize,
    start: i32, data: Vec<f32>, unknown: Vec<(i32,i32)>, animated: bool,
}
impl AnimateableProperty {
    pub fn new(t:AnimateablePropertyType)->Self{ Self{property_type:t,count:t.count(),start:0,data:Vec::new(),unknown:Vec::new(),animated:false} }
    pub fn get_count(&self)->usize{ self.count }
    pub fn is_animated(&self)->bool{ self.animated }
    fn end(&self)->i32{ self.start+(self.data.len()/self.count) as i32 }
    fn ensure(&mut self,frame:i32,frames:usize){
        if self.data.is_empty(){ self.start=frame; }
        if frame<self.start { let add=(self.start-frame) as usize; let mut d=vec![0.0;add*self.count]; d.extend_from_slice(&self.data); self.data=d; self.start=frame; }
        let need=(frame-self.start) as usize+frames;
        if need*self.count>self.data.len(){ self.data.resize(need*self.count,0.0); }
    }
    fn mark_known(&mut self,s:i32,e:i32){
        let mut out=Vec::new();
        for (a,b) in self.unknown.drain(..){
            if b<=s||a>=e { out.push((a,b)); continue; }
            if a<s { out.push((a,s)); } if b>e { out.push((e,b)); }
        } self.unknown=out;
    }
    pub fn write(&mut self,frame:i32,values:&[f32]){
        let frames=values.len()/self.count; if frames==0 {return;}
        self.ensure(frame,frames); self.animated=true;
        let off=(frame-self.start) as usize*self.count;
        self.data[off..off+frames*self.count].copy_from_slice(&values[..frames*self.count]);
        self.mark_known(frame,frame+frames as i32);
    }
    pub fn write_constant_range(&mut self,frame:i32,frames:usize,value:&[f32]){
        let mut v=Vec::with_capacity(frames*self.count);
        for _ in 0..frames { v.extend_from_slice(&value[..self.count.min(value.len())]); v.resize(v.len()+(self.count-self.count.min(value.len())),0.0); }
        self.write(frame,&v);
    }
    pub fn mark_unknown(&mut self,s:i32,e:i32){ if e>s { self.unknown.push((s,e)); self.unknown.sort(); } }
    pub fn is_unknown(&self,frame:i32)->bool{ self.unknown.iter().any(|&(a,b)| frame>=a&&frame<b) }
    /// Value at frame; unknown/out-of-range frames hold nearest known value.
    pub fn get_frame(&self,frame:i32,out:&mut [f32]){
        if self.data.is_empty(){ out.iter_mut().for_each(|v|*v=0.0); return; }
        let mut f=frame.clamp(self.start,self.end()-1);
        if self.is_unknown(f){ // walk back to known, else forward
            let mut g=f; while g>=self.start&&self.is_unknown(g){g-=1;}
            if g>=self.start { f=g; } else { while f<self.end()&&self.is_unknown(f){f+=1;} f=f.min(self.end()-1); }
        }
        let off=(f-self.start) as usize*self.count;
        out[..self.count.min(out.len())].copy_from_slice(&self.data[off..off+self.count.min(out.len())]);
    }
    pub fn get_frames(&self,frame:i32,frames:usize)->Vec<f32>{
        let mut v=vec![0.0;frames*self.count];
        for i in 0..frames { let mut tmp=vec![0.0;self.count]; self.get_frame(frame+i as i32,&mut tmp); v[i*self.count..(i+1)*self.count].copy_from_slice(&tmp); } v
    }
    pub fn discard_before(&mut self,frame:i32){
        if frame<=self.start {return;}
        let drop=((frame-self.start) as usize).min(self.data.len()/self.count);
        self.data.drain(..drop*self.count); self.start+=drop as i32;
        self.unknown.retain(|&(_,b)| b>frame);
    }
    pub fn reset(&mut self){ self.data.clear(); self.unknown.clear(); self.animated=false; self.start=0; }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn write_read_hold(){ let mut p=AnimateableProperty::new(AnimateablePropertyType::Volume);
   p.write(10,&[0.5,1.0]); let mut o=[0.0]; p.get_frame(10,&mut o); assert_eq!(o,[0.5]);
   p.get_frame(99,&mut o); assert_eq!(o,[1.0]); assert!(p.is_animated()); }
 #[test] fn unknown_and_discard(){ let mut p=AnimateableProperty::new(AnimateablePropertyType::Location);
   assert_eq!(p.get_count(),3); p.write_constant_range(0,4,&[1.0,2.0,3.0]); p.mark_unknown(2,4);
   assert!(p.is_unknown(3)); p.discard_before(2); let mut o=[0.0;3]; p.get_frame(2,&mut o); assert_eq!(o,[1.0,2.0,3.0]); } }
