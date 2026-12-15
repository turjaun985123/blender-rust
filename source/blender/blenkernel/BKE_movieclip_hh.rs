//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_movieclip.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: image buffer/proxy/GPU texture loading; clip timing, frame mapping and cache state modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_movieclip.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MovieClipCacheFlag(pub u32);
impl MovieClipCacheFlag { pub const NONE:Self=Self(0); pub const SKIP_CACHE:Self=Self(1<<0); }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MovieClipPostprocFlag(pub u32);
impl MovieClipPostprocFlag { pub const NONE:Self=Self(0);
    pub const DISABLE_RED:Self=Self(1<<0); pub const DISABLE_GREEN:Self=Self(1<<1);
    pub const DISABLE_BLUE:Self=Self(1<<2); pub const PREVIEW_GRAY:Self=Self(1<<3); }
#[derive(Clone,Debug,PartialEq)]
pub struct MovieClip { pub name:String, pub filepath:String, pub frame_start:i32,
    pub frame_duration:i32, pub fps:f32, pub size:[i32;2], pub aspx:f32, pub aspy:f32,
    pub proxy_enabled:bool, pub cached_frames:std::collections::HashSet<i32> }
impl Default for MovieClip { fn default()->Self{ Self{ name:String::new(),
    filepath:String::new(), frame_start:1, frame_duration:0, fps:24.0,
    size:[0,0], aspx:1.0, aspy:1.0, proxy_enabled:false,
    cached_frames:Default::default() } } }
impl MovieClip {
    pub fn file_add(filepath:&str)->Self{ Self{ filepath:filepath.to_string(), ..Default::default() } }
    pub fn get_duration(&self)->i32{ self.frame_duration }
    pub fn get_fps(&self)->f32{ self.fps }
    pub fn get_aspect(&self)->(f32,f32){ (self.aspx,self.aspy) }
    pub fn get_size_fl(&self)->[f32;2]{ [self.size[0] as f32,self.size[1] as f32] }
    pub fn has_frame(&self,frame:i32)->bool{
        frame>=self.frame_start && frame<self.frame_start+self.frame_duration }
    /// Scene frame -> clip frame (`BKE_movieclip_remap_scene_to_clip_frame`).
    pub fn remap_scene_to_clip_frame(&self,scene_frame:i32,offset:i32)->i32{
        scene_frame-offset }
    pub fn remap_clip_to_scene_frame(&self,clip_frame:i32,offset:i32)->i32{
        clip_frame+offset }
    pub fn filepath_for_frame(&self,frame:i32)->String{
        // Replace a trailing frame-number run, else insert before extension.
        let (stem,ext)=match self.filepath.rsplit_once('.'){
            Some((s,e))=>(s.to_string(),format!(".{e}")), None=>(self.filepath.clone(),String::new()) };
        let digits=stem.chars().rev().take_while(|c|c.is_ascii_digit()).count();
        if digits>0{ format!("{}{:0width$}{}",&stem[..stem.len()-digits],frame,width=digits,ext) }
        else { format!("{stem}{frame:04}{ext}") } }
    pub fn clear_cache(&mut self){ self.cached_frames.clear(); }
    pub fn has_cached_frame(&self,frame:i32)->bool{ self.cached_frames.contains(&frame) }
    pub fn put_frame_if_possible(&mut self,frame:i32)->bool{
        if self.has_frame(frame){ self.cached_frames.insert(frame); true } else { false } }
    pub fn reload(&mut self){ self.clear_cache(); }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn clip_timing(){ let mut c=MovieClip::file_add("/tmp/shot_0001.png");
        c.frame_duration=10;
        assert!(c.has_frame(10)); assert!(!c.has_frame(11));
        assert_eq!(c.filepath_for_frame(42),"/tmp/shot_0042.png");
        assert!(c.put_frame_if_possible(5)); assert!(c.has_cached_frame(5));
        assert_eq!(c.remap_clip_to_scene_frame(c.remap_scene_to_clip_frame(100,10),10),100); } }
