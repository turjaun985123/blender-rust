//! Rust equivalent of `source/blender/editors/space_nla/nla_edit.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_edit.cc";

pub const ORIGINAL_LINES: u32 = 2838;

pub const STATUS: &str = "written-partial: AnimData/action/keyframe mutation and depsgraph refresh omitted; operator table and strip edit logic modelled";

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
idname: "NLA_OT_tweakmode_enter", name: "Enter Tweak Mode", description: "Enter tweaking mode for the action referenced by the active strip to edit its keyframes", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["isolate_action", "use_upper_stack_evaluation"]
}
,
    OperatorDef {
idname: "NLA_OT_tweakmode_exit", name: "Exit Tweak Mode", description: "Exit tweaking mode for the action referenced by the active strip", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_on", properties: &["isolate_action"]
}
,
    OperatorDef {
idname: "NLA_OT_previewrange_set", name: "Set Preview Range to Selected", description: "Set Preview Range based on extents of selected strips", flag: REG_UNDO, poll: "ED_operator_nla_active", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_view_all", name: "Frame All", description: "Reset viewable area to show full strips range", flag: 0, poll: "ED_operator_region_nla_active", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_view_selected", name: "Frame Selected", description: "Reset viewable area to show selected strips range", flag: 0, poll: "ED_operator_region_nla_active", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_view_frame", name: "Go to Current Frame", description: "Move the view to the current frame", flag: 0, poll: "ED_operator_region_nla_active", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_actionclip_add", name: "Add Action Strip", description: "Add an Action-Clip strip to the active track", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["action"]
}
,
    OperatorDef {
idname: "NLA_OT_transition_add", name: "Add Transition", description: "Add a transition strip between two adjacent selected strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_soundclip_add", name: "Add Sound Clip", description: "Add a strip for controlling when speaker plays its sound clip", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_meta_add", name: "Add Meta-Strips", description: "Add new meta-strips incorporating the selected strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_meta_remove", name: "Remove Meta-Strips", description: "Separate out the strips held by the selected meta-strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_duplicate", name: "Duplicate Strips", description: "Duplicate selected NLA-Strips, adding the new strips to new track(s)", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["linked"]
}
,
    OperatorDef {
idname: "NLA_OT_delete", name: "Delete Strips", description: "Delete selected strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_split", name: "Split Strips", description: "Split selected strips at their midpoints", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_mute_toggle", name: "Toggle Muting", description: "Mute or un-mute selected strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_swap", name: "Swap Strips", description: "Swap order of selected strips within tracks", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_move_up", name: "Move Strips Up", description: "Move selected strips up a track if there is room", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_move_down", name: "Move Strips Down", description: "Move selected strips down a track if there is room", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_action_sync_length", name: "Sync Action Length", description: "Synchronize the length of the referenced Action with the length used in the strip", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["active"]
}
,
    OperatorDef {
idname: "NLA_OT_make_single_user", name: "Make Single User", description: "Make linked action local to each strip", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["confirm"]
}
,
    OperatorDef {
idname: "NLA_OT_apply_scale", name: "Apply Scale", description: "Apply scaling of selected strips to their referenced Actions", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_clear_scale", name: "Clear Scale", description: "Reset scaling of selected strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_snap", name: "Snap Strips", description: "Move start of strips to specified time", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["type"]
}
,
    OperatorDef {
idname: "NLA_OT_fmodifier_add", name: "Add F-Modifier", description: "Add F-Modifier to the active/selected NLA-Strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["type", "only_active", "all"]
}
,
    OperatorDef {
idname: "NLA_OT_fmodifier_copy", name: "Copy F-Modifiers", description: "Copy the F-Modifier(s) of the active NLA-Strip", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &[]
}
,
    OperatorDef {
idname: "NLA_OT_fmodifier_paste", name: "Paste F-Modifiers", description: "Add copied F-Modifiers to the selected NLA-Strips", flag: REG_UNDO, poll: "nlaop_poll_tweakmode_off", properties: &["only_active", "replace"]
}
,
];

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum SnapMode{
CurrentFrame=1,NearestFrame=2,NearestSecond=3,NearestMarker=4
}

pub const SNAP_TYPES:&[(SnapMode,&str,&str)]=&[(SnapMode::CurrentFrame,"CFRA","Selection to Current Frame"),(SnapMode::NearestFrame,"NEAREST_FRAME","Selection to Nearest Frame"),(SnapMode::NearestSecond,"NEAREST_SECOND","Selection to Nearest Second"),(SnapMode::NearestMarker,"NEAREST_MARKER","Selection to Nearest Marker")];

pub fn postop_refresh(tracks:&mut [NlaTrack]){
for t in tracks.iter_mut(){
t.strips.sort_by(|a,b|a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));

}

}

pub fn enable_tweakmode(tracks:&mut [NlaTrack])->bool{
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.active(){
s.flag|=NLASTRIP_FLAG_TWEAKUSER;
return true;

}

}

}
false
}

pub fn disable_tweakmode(tracks:&mut [NlaTrack])->bool{
let mut any=false;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.flag&NLASTRIP_FLAG_TWEAKUSER!=0{
s.flag&=!NLASTRIP_FLAG_TWEAKUSER;
any=true;

}

}

}
any
}

pub fn preview_range(tracks:&[NlaTrack])->Option<(f32,f32)>{
selected_extents(tracks)
}

pub fn add_actionclip(track:&mut NlaTrack,action:&str,frame:f32,length:f32)->bool{
if track.protected(){
return false;

}
let mut s=NlaStrip::new(action,frame,frame+length.max(1.0));
s.set_selected(true);
track.strips.push(s);
true
}

pub fn add_transition(track:&mut NlaTrack)->bool{
let sel:Vec<usize>=track.strips.iter().enumerate().filter(|(_,s)|s.selected()).map(|(i,_)|i).collect();
if sel.len()!=2{
return false;

}
let a=track.strips[sel[0]].clone();
let b=track.strips[sel[1]].clone();
let (start,end)=(a.end.min(b.end),a.start.max(b.start));
if end<=start{
return false;

}
let mut s=NlaStrip::new("Transition",start,end);
s.strip_type="TRANSITION".into();
s.action_name=None;
track.strips.push(s);
true
}

pub fn add_meta(track:&mut NlaTrack)->bool{
let children:Vec<NlaStrip>=track.strips.iter().filter(|s|s.selected()).cloned().collect();
if children.is_empty(){
return false;

}
let start=children.iter().map(|s|s.start).fold(f32::INFINITY,f32::min);
let end=children.iter().map(|s|s.end).fold(f32::NEG_INFINITY,f32::max);
track.strips.retain(|s|!s.selected());
let mut m=NlaStrip::new("Meta",start,end);
m.strip_type="META".into();
m.action_name=None;
m.meta_children=children;
m.set_selected(true);
track.strips.push(m);
true
}

pub fn remove_meta(track:&mut NlaTrack)->usize{
let mut out=Vec::new();
let mut n=0;
for s in track.strips.drain(..){
if s.selected()&&s.strip_type=="META"{
n+=s.meta_children.len();
out.extend(s.meta_children);

}
else{
out.push(s);

}

}
track.strips=out;
n
}

pub fn duplicate_selected(tracks:&mut Vec<NlaTrack>,linked:bool)->usize{
let mut new_tracks=Vec::new();
let mut n=0;
for t in tracks.iter(){
let sel:Vec<NlaStrip>=t.strips.iter().filter(|s|s.selected()).cloned().collect();
if !sel.is_empty(){
n+=sel.len();
let mut nt=NlaTrack::new(&format!("{} copy",t.name));
nt.strips=sel.into_iter().map(|mut s|{
if !linked{
s.action_name=s.action_name.map(|a|format!("{a}.001"));

}
s
}
).collect();
new_tracks.push(nt);

}

}
tracks.extend(new_tracks);
n
}

pub fn delete_selected(tracks:&mut [NlaTrack])->usize{
let mut n=0;
for t in tracks.iter_mut(){
let before=t.strips.len();
t.strips.retain(|s|!s.selected());
n+=before-t.strips.len();

}
n
}

pub fn split_selected(track:&mut NlaTrack)->usize{
let mut out=Vec::new();
let mut n=0;
for s in track.strips.drain(..){
if s.selected()&&s.length()>1.0{
let mid=(s.start+s.end)/2.0;
let mut a=s.clone();
a.end=mid;
let mut b=s;
b.start=mid;
out.push(a);
out.push(b);
n+=1;

}
else{
out.push(s);

}

}
track.strips=out;
n
}

pub fn toggle_mute(tracks:&mut [NlaTrack])->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected(){
s.flag^=NLASTRIP_FLAG_MUTED;
n+=1;

}

}

}
n
}

pub fn swap_selected(track:&mut NlaTrack)->bool{
let sel:Vec<usize>=track.strips.iter().enumerate().filter(|(_,s)|s.selected()).map(|(i,_)|i).collect();
if sel.len()!=2{
return false;

}
let (a,b)=(sel[0],sel[1]);
let (sa,sb)=(track.strips[a].start,track.strips[b].start);
let (la,lb)=(track.strips[a].length(),track.strips[b].length());
track.strips[a].start=sb;
track.strips[a].end=sb+la;
track.strips[b].start=sa;
track.strips[b].end=sa+lb;
true
}

pub fn move_selected(tracks:&mut Vec<NlaTrack>,up:bool)->usize{
let plan:Vec<Vec<NlaStrip>>=tracks.iter().map(|t|t.strips.iter().filter(|s|s.selected()).cloned().collect()).collect();
let mut moved=0;
for (i,moving) in plan.into_iter().enumerate(){
if moving.is_empty(){
continue;

}
let target=if up{
if i==0{
continue;

}
i-1
}
else{
i+1
}
;
if target>=tracks.len(){
continue;

}
tracks[i].strips.retain(|s|!s.selected());
moved+=moving.len();
tracks[target].strips.extend(moving);

}
moved
}

pub fn sync_action_length(tracks:&mut [NlaTrack],only_active:bool)->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected()&&(!only_active||s.active()){
s.end=s.start+(s.action_end-s.action_start).abs().max(1.0);
n+=1;

}

}

}
n
}

pub fn make_single_user(tracks:&mut [NlaTrack])->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected(){
if let Some(a)=&s.action_name{
s.action_name=Some(format!("{a}.001"));
n+=1;

}

}

}

}
n
}

pub fn apply_scale(tracks:&mut [NlaTrack])->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected(){
let len=s.length();
s.action_end=s.action_start+len;
s.scale=1.0;
n+=1;

}

}

}
n
}

pub fn clear_scale(tracks:&mut [NlaTrack])->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected(){
s.scale=1.0;
s.end=s.start+(s.action_end-s.action_start).abs().max(1.0);
n+=1;

}

}

}
n
}

pub fn snap_selected(tracks:&mut [NlaTrack],mode:SnapMode,current_frame:f32,fps:f32,markers:&[f32])->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if !s.selected(){
continue;

}
let len=s.length();
let target=match mode{
SnapMode::CurrentFrame=>current_frame,SnapMode::NearestFrame=>s.start.round(),SnapMode::NearestSecond=>if fps>0.0{
(s.start/fps).round()*fps
}
else{
s.start
}
,SnapMode::NearestMarker=>markers.iter().copied().min_by(|a,b|(a-s.start).abs().partial_cmp(&(b-s.start).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(s.start)
}
;
s.start=target;
s.end=target+len;
n+=1;

}

}
n
}

pub fn fmodifier_add(tracks:&mut [NlaTrack],kind:&str,only_active:bool)->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected()&&(!only_active||s.active()){
s.fmodifiers.push(kind.into());
n+=1;

}

}

}
n
}

pub fn fmodifier_copy(tracks:&[NlaTrack])->Vec<String>{
tracks.iter().flat_map(|t|t.strips.iter()).find(|s|s.active()).map(|s|s.fmodifiers.clone()).unwrap_or_default()
}

pub fn fmodifier_paste(tracks:&mut [NlaTrack],mods:&[String],replace:bool)->usize{
let mut n=0;
for t in tracks.iter_mut(){
for s in t.strips.iter_mut(){
if s.selected(){
if replace{
s.fmodifiers.clear();

}
s.fmodifiers.extend(mods.iter().cloned());
n+=1;

}

}

}
n
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn edits(){
assert_eq!(OPERATORS.len(),26);
let mut t=NlaTrack::new("T");
add_actionclip(&mut t,"Walk",0.0,20.0);
assert_eq!(split_selected(&mut t),1);
assert_eq!(t.strips.len(),2);
let mut tracks2=vec![t.clone()];
assert_eq!(toggle_mute(&mut tracks2),2);

}

}
