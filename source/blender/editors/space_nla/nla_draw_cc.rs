//! Rust equivalent of `source/blender/editors/space_nla/nla_draw.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_draw.cc";

pub const ORIGINAL_LINES: u32 = 1037;

pub const STATUS: &str = "written-partial: GPU drawing omitted; strip geometry, colours, markers and visibility logic modelled";

pub const NLASTRIP_FLAG_ACTIVE: u32 = 1<<0;
pub const NLASTRIP_FLAG_SELECT: u32 = 1<<1;

pub const NLASTRIP_FLAG_TWEAKUSER: u32 = 1<<4;
pub const NLASTRIP_FLAG_USR_INFLUENCE: u32 = 1<<5;

pub const NLASTRIP_FLAG_USR_TIME: u32 = 1<<6;
pub const NLASTRIP_FLAG_SYNC_LENGTH: u32 = 1<<9;

pub const NLASTRIP_FLAG_AUTO_BLENDS: u32 = 1<<10;
pub const NLASTRIP_FLAG_REVERSE: u32 = 1<<11;

pub const NLASTRIP_FLAG_MUTED: u32 = 1<<12;

pub const NLATRACK_ACTIVE: u32 = 1<<0;
pub const NLATRACK_SELECTED: u32 = 1<<1;

pub const NLATRACK_MUTED: u32 = 1<<2;
pub const NLATRACK_SOLO: u32 = 1<<3;
pub const NLATRACK_PROTECTED: u32 = 1<<4;

#[derive(Clone,Debug,PartialEq)]
pub struct NlaStrip{
pub name:String,pub start:f32,pub end:f32,pub action_start:f32,pub action_end:f32,pub flag:u32,pub influence:f32,pub blend_in:f32,pub blend_out:f32,pub repeat:f32,pub scale:f32,pub strip_type:String,pub action_name:Option<String>,pub fmodifiers:Vec<String>,pub meta_children:Vec<NlaStrip>
}

impl NlaStrip{
pub fn new(name:&str,start:f32,end:f32)->Self{
Self{
name:name.into(),start,end,action_start:start,action_end:end,flag:0,influence:1.0,blend_in:0.0,blend_out:0.0,repeat:1.0,scale:1.0,strip_type:"CLIP".into(),action_name:Some(name.into()),fmodifiers:vec![],meta_children:vec![]
}

}

pub fn selected(&self)->bool{
self.flag&NLASTRIP_FLAG_SELECT!=0
}
pub fn active(&self)->bool{
self.flag&NLASTRIP_FLAG_ACTIVE!=0
}

pub fn muted(&self)->bool{
self.flag&NLASTRIP_FLAG_MUTED!=0
}
pub fn length(&self)->f32{
(self.end-self.start).max(0.0)
}

pub fn set_selected(&mut self,on:bool){
if on{
self.flag|=NLASTRIP_FLAG_SELECT;

}
else{
self.flag&=!NLASTRIP_FLAG_SELECT;

}

}

}

#[derive(Clone,Debug,PartialEq)] pub struct NlaTrack{
pub name:String,pub flag:u32,pub strips:Vec<NlaStrip>
}

impl NlaTrack{
pub fn new(name:&str)->Self{
Self{
name:name.into(),flag:0,strips:vec![]
}

}
pub fn protected(&self)->bool{
self.flag&NLATRACK_PROTECTED!=0
}

}

pub fn selected_extents(tracks:&[NlaTrack])->Option<(f32,f32)>{
let mut r:Option<(f32,f32)>=None;
for t in tracks{
for s in &t.strips{
if s.selected(){
r=Some(match r{
None=>(s.start,s.end),Some((a,b))=>(a.min(s.start),b.max(s.end))
}
);

}

}

}
r
}

pub fn all_extents(tracks:&[NlaTrack])->Option<(f32,f32)>{
let mut r:Option<(f32,f32)>=None;
for t in tracks{
for s in &t.strips{
r=Some(match r{
None=>(s.start,s.end),Some((a,b))=>(a.min(s.start),b.max(s.end))
}
);

}

}
r
}

pub fn nla_action_get_color(action_name:&str)->[f32;
3]{
let mut h:u32=2166136261;
for b in action_name.bytes(){
h^=u32::from(b);
h=h.wrapping_mul(16777619);

}
let r=((h>>16)&0xff) as f32/255.0;
let g=((h>>8)&0xff) as f32/255.0;
let b=(h&0xff) as f32/255.0;
[0.25+0.5*r,0.25+0.5*g,0.25+0.5*b]
}

pub fn strip_inside_color(s:&NlaStrip,track_muted:bool)->[f32;
4]{
let c=nla_action_get_color(s.action_name.as_deref().unwrap_or(&s.name));
let a=if s.muted()||track_muted{
0.35
}
else{
1.0
}
;
[c[0],c[1],c[2],a]
}

pub fn is_nlastrip_enabled(s:&NlaStrip,track:&NlaTrack,any_solo:bool)->bool{
!s.muted()&&track.flag&NLATRACK_MUTED==0&&(!any_solo||track.flag&NLATRACK_SOLO!=0)
}

pub fn use_dashed_outlines(s:&NlaStrip)->bool{
s.flag&NLASTRIP_FLAG_TWEAKUSER!=0||s.strip_type=="META"
}

#[derive(Clone,Copy,Debug,PartialEq)] pub struct StripRect{
pub x_min:f32,pub x_max:f32,pub y_min:f32,pub y_max:f32
}

pub fn strip_rect(s:&NlaStrip,track_index:usize,track_height:f32,frame_to_x:fn(f32)->f32)->StripRect{
StripRect{
x_min:frame_to_x(s.start),x_max:frame_to_x(s.end),y_min:track_index as f32*track_height,y_max:(track_index+1) as f32*track_height
}

}

pub fn strip_text(s:&NlaStrip)->String{
if s.repeat>1.0{
format!("{} x{:.0}",s.name,s.repeat)
}
else{
s.name.clone()
}

}

pub fn strip_frames_text(s:&NlaStrip)->String{
format!("{:.0}-{:.0}",s.start,s.end)
}

pub fn keyframe_positions(s:&NlaStrip,keys:&[f32])->Vec<f32>{
let al=(s.action_end-s.action_start).max(1.0);
keys.iter().filter(|k|**k>=s.action_start&&**k<=s.action_end).map(|k|s.start+(*k-s.action_start)/al*s.length()).collect()
}

pub fn visible_strips<'a>(tracks:&'a [NlaTrack],view_min:f32,view_max:f32)->Vec<&'a NlaStrip>{
tracks.iter().flat_map(|t|t.strips.iter()).filter(|s|s.end>=view_min&&s.start<=view_max).collect()
}

pub fn blend_curve_value(s:&NlaStrip,frame:f32)->f32{
if frame<s.start||frame>s.end{
0.0
}
else if s.blend_in>0.0&&frame<s.start+s.blend_in{
(frame-s.start)/s.blend_in
}
else if s.blend_out>0.0&&frame>s.end-s.blend_out{
(s.end-frame)/s.blend_out
}
else{
1.0
}

}

#[cfg(test)] mod tests{
use super::*;
#[test]fn draw_logic(){
let mut t=NlaTrack::new("T");
let mut s=NlaStrip::new("A",10.0,20.0);
s.blend_in=5.0;
t.strips.push(s);
assert_eq!(visible_strips(&[t.clone()],0.0,15.0).len(),1);
assert!((blend_curve_value(&t.strips[0],12.5)-0.5).abs()<1e-6);

}

}
