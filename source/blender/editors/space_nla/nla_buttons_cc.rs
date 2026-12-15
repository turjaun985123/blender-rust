//! Rust equivalent of `source/blender/editors/space_nla/nla_buttons.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_buttons.cc";

pub const ORIGINAL_LINES: u32 = 715;

pub const STATUS: &str = "written-partial: RNA UI layout drawing omitted; panel table, polls and context logic modelled";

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

pub const NLA_FMODIFIER_PANEL_PREFIX: &str = "NLA";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PanelDef{
pub idname:&'static str,pub label:&'static str,pub category:&'static str,pub poll:&'static str,pub draw:&'static str
}

pub const PANELS:&[PanelDef]=&[
 PanelDef{
idname:"NLA_PT_animdata",label:"Animation Data",category:"Edited Action",poll:"nla_animdata_panel_poll",draw:"nla_panel_animdata"
}
,
 PanelDef{
idname:"NLA_PT_stripname",label:"Active Strip Name",category:"Strip",poll:"nla_strip_panel_poll",draw:"nla_panel_stripname"
}
,
 PanelDef{
idname:"NLA_PT_properties",label:"Active Strip",category:"Strip",poll:"nla_strip_panel_poll",draw:"nla_panel_properties"
}
,
 PanelDef{
idname:"NLA_PT_actionclip",label:"Action Clip",category:"Strip",poll:"nla_strip_actclip_panel_poll",draw:"nla_panel_actclip"
}
,
 PanelDef{
idname:"NLA_PT_evaluation",label:"Animated Influence",category:"Strip",poll:"nla_strip_eval_panel_poll",draw:"nla_panel_evaluation"
}
,
 PanelDef{
idname:"NLA_PT_animated_strip_time",label:"Animated Strip Time",category:"Strip",poll:"nla_strip_eval_panel_poll",draw:"nla_panel_animated_strip_time"
}
,
 PanelDef{
idname:"NLA_PT_modifiers",label:"Modifiers",category:"Modifiers",poll:"nla_strip_panel_poll",draw:"nla_panel_modifiers"
}
,
];

#[derive(Clone,Debug,Default,PartialEq)] pub struct PanelContext{
pub has_animdata:bool,pub active_strip:Option<NlaStrip>,pub tweak_mode:bool
}

impl PanelContext{
pub fn poll(&self,panel:&PanelDef)->bool{
match panel.poll{
"nla_animdata_panel_poll"=>self.has_animdata,"nla_strip_actclip_panel_poll"=>self.active_strip.as_ref().map(|s|s.strip_type=="CLIP").unwrap_or(false),"nla_strip_eval_panel_poll"=>self.active_strip.is_some(),_=>self.active_strip.is_some()
}

}

pub fn visible_panels(&self)->Vec<&'static PanelDef>{
PANELS.iter().filter(|p|self.poll(p)).collect()
}

}

pub fn fmodifier_panel_id(strip_name:&str)->String{
format!("{}_{}",NLA_FMODIFIER_PANEL_PREFIX,strip_name)
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn panels(){
assert_eq!(PANELS.len(),7);
let c=PanelContext{
has_animdata:true,active_strip:Some(NlaStrip::new("A",0.0,10.0)),tweak_mode:false
}
;
assert_eq!(c.visible_panels().len(),7);

}

}
