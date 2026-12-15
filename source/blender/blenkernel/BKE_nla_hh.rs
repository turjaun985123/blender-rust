//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_nla.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA NLA strip/track storage, F-curve validation and blend IO; strip timing, track operations and time conversion modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_nla.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 644;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
pub const NLASTRIP_MIN_LEN_THRESH: f32=0.1;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum NlaTimeConvertMode { Eval=0, Unmap=1, Map=2 }
#[derive(Clone,Debug,PartialEq)]
pub struct NlaStrip { pub name:String, pub start:f32, pub end:f32,
    pub action_start:f32, pub action_end:f32, pub repeat:f32, pub scale:f32,
    pub blend_in:f32, pub blend_out:f32, pub influence:f32, pub active:bool,
    pub is_meta:bool, pub strips:Vec<NlaStrip> }
impl Default for NlaStrip { fn default()->Self{ Self{ name:String::new(), start:0.0,
    end:0.0, action_start:0.0, action_end:0.0, repeat:1.0, scale:1.0,
    blend_in:0.0, blend_out:0.0, influence:1.0, active:false, is_meta:false,
    strips:Vec::new() } } }
impl NlaStrip {
    pub fn new(name:&str,start:f32,end:f32)->Self{ Self{ name:name.to_string(), start,
        end:end.max(start+NLASTRIP_MIN_LEN_THRESH), action_start:start, action_end:end,
        ..Default::default() } }
    pub fn within_bounds(&self,frame:f32)->bool{ frame>=self.start&&frame<=self.end }
    pub fn distance_to_frame(&self,frame:f32)->f32{
        if frame<self.start{ self.start-frame }
        else if frame>self.end{ frame-self.end } else { 0.0 } }
    /// `BKE_nlastrip_recalculate_bounds`: end from action length/scale/repeat.
    pub fn recalculate_bounds(&mut self){
        let action_len=(self.action_end-self.action_start).max(NLASTRIP_MIN_LEN_THRESH);
        self.end=self.start+action_len*self.scale.max(f32::EPSILON)*self.repeat.max(f32::EPSILON); }
    /// Blend factor at a frame from blend in/out (`..._recalculate_blend`).
    pub fn blend_factor(&self,frame:f32)->f32{ if !self.within_bounds(frame){ return 0.0; }
        let mut f=self.influence;
        if self.blend_in>0.0&&frame<self.start+self.blend_in{
            f*=(frame-self.start)/self.blend_in; }
        if self.blend_out>0.0&&frame>self.end-self.blend_out{
            f*=(self.end-frame)/self.blend_out; }
        f.clamp(0.0,1.0) }
    /// Strip time <-> global time (`NLATIME_CONVERT_*`).
    pub fn convert_time(&self,frame:f32,mode:NlaTimeConvertMode)->f32{ match mode{
        NlaTimeConvertMode::Map=>self.start+(frame-self.action_start)*self.scale,
        NlaTimeConvertMode::Eval|NlaTimeConvertMode::Unmap=>
            self.action_start+(frame-self.start)/self.scale.max(f32::EPSILON) } }
}
pub fn clip_length_get_nonzero(start:f32,end:f32)->f32{
    (end-start).abs().max(NLASTRIP_MIN_LEN_THRESH) }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NlaTrack { pub name:String, pub strips:Vec<NlaStrip>,
    pub active:bool, pub solo:bool, pub mute:bool, pub locked:bool }
impl NlaTrack {
    pub fn new(name:&str)->Self{ Self{ name:name.to_string(), ..Default::default() } }
    pub fn is_enabled(&self)->bool{ !self.mute }
    pub fn has_strips(&self)->bool{ !self.strips.is_empty() }
    pub fn sort_strips(&mut self){
        self.strips.sort_by(|a,b|a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal)); }
    /// Space for a strip in [start,end] without overlap.
    pub fn has_space(&self,start:f32,end:f32)->bool{
        self.strips.iter().all(|s|end<=s.start||start>=s.end) }
    pub fn add_strip(&mut self,strip:NlaStrip)->bool{
        if !self.has_space(strip.start,strip.end){ return false; }
        self.strips.push(strip); self.sort_strips(); true }
    pub fn remove_strip(&mut self,name:&str)->bool{ let n=self.strips.len();
        self.strips.retain(|s|s.name!=name); self.strips.len()!=n }
    pub fn find_active(&self)->Option<&NlaStrip>{ self.strips.iter().find(|s|s.active) }
    pub fn set_active(&mut self,name:&str){ for s in &mut self.strips{ s.active=s.name==name; } }
    pub fn find_by_name(&self,name:&str)->Option<&NlaStrip>{
        self.strips.iter().find(|s|s.name==name) }
    pub fn get_bounds(&self)->Option<(f32,f32)>{ if self.strips.is_empty(){ return None; }
        Some((self.strips.iter().map(|s|s.start).fold(f32::INFINITY,f32::min),
              self.strips.iter().map(|s|s.end).fold(f32::NEG_INFINITY,f32::max))) }
    pub fn next_in_track(&self,name:&str)->Option<&NlaStrip>{
        let i=self.strips.iter().position(|s|s.name==name)?; self.strips.get(i+1) }
    pub fn prev_in_track(&self,name:&str)->Option<&NlaStrip>{
        let i=self.strips.iter().position(|s|s.name==name)?;
        if i==0{ None } else { Some(&self.strips[i-1]) } }
    /// Wrap selected strips into a meta strip (`BKE_nlastrips_make_metas`).
    pub fn make_meta(&mut self,names:&[&str],meta_name:&str)->bool{
        let mut taken=Vec::new(); let mut kept=Vec::new();
        for s in self.strips.drain(..){ if names.contains(&s.name.as_str()){ taken.push(s); }
            else { kept.push(s); } }
        if taken.is_empty(){ self.strips=kept; return false; }
        let start=taken.iter().map(|s|s.start).fold(f32::INFINITY,f32::min);
        let end=taken.iter().map(|s|s.end).fold(f32::NEG_INFINITY,f32::max);
        let mut meta=NlaStrip::new(meta_name,start,end);
        meta.is_meta=true; meta.strips=taken; kept.push(meta);
        self.strips=kept; self.sort_strips(); true }
    pub fn clear_metas(&mut self){ let mut out=Vec::new();
        for s in self.strips.drain(..){ if s.is_meta{ out.extend(s.strips); }
            else { out.push(s); } }
        self.strips=out; self.sort_strips(); }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NlaTracks { pub tracks:Vec<NlaTrack> }
impl NlaTracks {
    pub fn find_active(&self)->Option<&NlaTrack>{ self.tracks.iter().find(|t|t.active) }
    pub fn set_active(&mut self,name:&str){ for t in &mut self.tracks{ t.active=t.name==name; } }
    pub fn solo_toggle(&mut self,name:&str){
        let turning_on=self.tracks.iter().find(|t|t.name==name).is_some_and(|t|!t.solo);
        for t in &mut self.tracks{ t.solo=turning_on&&t.name==name; } }
    pub fn validate_state(&self)->bool{ self.tracks.iter().all(|t|
        t.strips.windows(2).all(|w|w[0].end<=w[1].start||w[0].start<=w[1].start)) }
    pub fn foreach_strip(&self,mut f:impl FnMut(&NlaTrack,&NlaStrip)){
        for t in &self.tracks{ for s in &t.strips{ f(t,s); } } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn nla_track(){ let mut t=NlaTrack::new("Track");
        assert!(t.add_strip(NlaStrip::new("A",1.0,10.0)));
        assert!(!t.add_strip(NlaStrip::new("B",5.0,15.0)));
        assert!(t.add_strip(NlaStrip::new("B",10.0,20.0)));
        assert_eq!(t.get_bounds(),Some((1.0,20.0)));
        let s=&t.strips[0]; assert!(s.within_bounds(5.0));
        assert_eq!(s.distance_to_frame(12.0),2.0);
        assert!(t.make_meta(&["A","B"],"Meta")); assert_eq!(t.strips.len(),1);
        t.clear_metas(); assert_eq!(t.strips.len(),2); } }
