//! Rust equivalent of `source/blender/editors/space_nla/nla_select.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_select.cc";

pub const ORIGINAL_LINES: u32 = 742;

pub const STATUS: &str = "written-partial: mouse/region hit-testing against real AnimData omitted; operator table and selection logic modelled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
pub idname: &'static str, pub name: &'static str, pub description: &'static str, pub flag: u32, pub poll: &'static str, pub properties: &'static [&'static str]
}

pub const OPTYPE_REGISTER: u32 = 1 << 0;

pub const OPTYPE_UNDO: u32 = 1 << 1;

pub const REG_UNDO: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

pub fn find_operator<'a>(ops: &'a [OperatorDef], idname: &str) -> Option<&'a OperatorDef> {
ops.iter().find(|o| o.idname == idname)
}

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

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
idname: "NLA_OT_select_all", name: "(De)select All", description: "Select or deselect all NLA-Strips", flag: OPTYPE_REGISTER, poll: "nlaop_poll_tweakmode_off", properties: &["action"]
}
,
    OperatorDef {
idname: "NLA_OT_select_box", name: "Box Select", description: "Use box selection to grab NLA-Strips", flag: OPTYPE_UNDO, poll: "nlaop_poll_tweakmode_off_with_main_region", properties: &["xmin", "xmax", "ymin", "ymax", "mode", "axis_range", "tweak"]
}
,
    OperatorDef {
idname: "NLA_OT_select_leftright", name: "Select Left/Right", description: "Select strips to the left or the right of the current frame", flag: REG_UNDO, poll: "ED_operator_region_nla_active", properties: &["mode", "extend"]
}
,
    OperatorDef {
idname: "NLA_OT_click_select", name: "Select", description: "Handle clicks to select NLA Strips", flag: OPTYPE_UNDO, poll: "ED_operator_region_nla_active", properties: &["extend", "deselect_all"]
}
,
];

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum LeftRightMode{
Test=-1,None=0,Left=1,Right=2
}

pub const LEFTRIGHT_MODES:&[(LeftRightMode,&str,&str)]=&[(LeftRightMode::Test,"CHECK","Based on Mouse Position"),(LeftRightMode::Left,"LEFT","Before Current Frame"),(LeftRightMode::Right,"RIGHT","After Current Frame")];

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SelectAction{
Select,Deselect,Toggle,Invert
}

pub fn deselect_nla_strips(tracks:&mut [NlaTrack]){
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
s.set_selected(false);

}

}

}

pub fn select_all(tracks:&mut [NlaTrack],action:SelectAction)->usize{
let any_unselected=tracks.iter().any(|t|t.strips.iter().any(|s|!s.selected()));
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
s.set_selected(match action{
SelectAction::Select=>true,SelectAction::Deselect=>false,SelectAction::Toggle=>any_unselected,SelectAction::Invert=>!s.selected()
}
);
n+=1;

}

}
n
}

pub fn box_select(tracks:&mut [NlaTrack],frame_min:f32,frame_max:f32,track_min:usize,track_max:usize,subtract:bool,axis_range:bool)->usize{
let mut n=0;
for (ti,t) in tracks.iter_mut().enumerate(){
if !axis_range&&(ti<track_min||ti>track_max){
continue;

}
for s in t.strips.iter_mut(){
if s.end>=frame_min&&s.start<=frame_max{
s.set_selected(!subtract);
n+=1;

}

}

}
n
}

pub fn strip_at_position<'a>(tracks:&'a [NlaTrack],frame:f32,track_index:usize)->Option<&'a NlaStrip>{
tracks.get(track_index)?.strips.iter().find(|s|frame>=s.start&&frame<=s.end)
}

pub fn mouse_is_over_strip(tracks:&[NlaTrack],frame:f32,track_index:usize)->bool{
strip_at_position(tracks,frame,track_index).is_some()
}

pub fn select_leftright(tracks:&mut [NlaTrack],mode:LeftRightMode,current_frame:f32,mouse_frame:f32,extend:bool)->usize{

    let resolved=match mode{
LeftRightMode::Test=>if mouse_frame<current_frame{
LeftRightMode::Left
}
else{
LeftRightMode::Right
}
,m=>m
}
;

    if !extend{
deselect_nla_strips(tracks);

}
let mut n=0;

    for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
let hit=match resolved{
LeftRightMode::Left=>s.end<=current_frame,LeftRightMode::Right=>s.start>=current_frame,_=>false
}
;
if hit{
s.set_selected(true);
n+=1;

}

}

}
n
}

pub fn click_select(tracks:&mut [NlaTrack],frame:f32,track_index:usize,extend:bool,deselect_all:bool)->bool{

    if deselect_all{
deselect_nla_strips(tracks);
return true;

}

    let hit=strip_at_position(tracks,frame,track_index).map(|s|s.name.clone());

    match hit{
None=>{
if !extend{
deselect_nla_strips(tracks);

}
false
}

    Some(name)=>{
if !extend{
deselect_nla_strips(tracks);

}
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.name==name&&frame>=s.start&&frame<=s.end{
s.set_selected(true);
s.flag|=NLASTRIP_FLAG_ACTIVE;

}

}

}
true
}

}

}

#[cfg(test)] mod tests{
use super::*;
#[test]fn select(){
assert_eq!(OPERATORS.len(),4);
let mut t=NlaTrack::new("T");
t.strips.push(NlaStrip::new("A",0.0,10.0));
t.strips.push(NlaStrip::new("B",20.0,30.0));
let mut tracks=vec![t];
assert_eq!(select_leftright(&mut tracks,LeftRightMode::Left,15.0,0.0,false),1);
assert!(tracks[0].strips[0].selected());
assert!(click_select(&mut tracks,25.0,0,false,false));
assert!(tracks[0].strips[1].active());

}

}
