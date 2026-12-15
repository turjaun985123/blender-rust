//! Rust conversion of `source/blender/editors/include/ED_anim_api.hh` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_api.hh";
pub const ORIGINAL_LINES: u32 = 1484;
pub const STATUS: &str = "written-partial: header declarations as types/tables plus mapping/filter/layout logic; context acquisition, channel drawing, RNA name/icon lookup and depsgraph refresh recorded as actions";

// ---- Context types -------------------------------------------------------
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
#[repr(i32)]
pub enum AnimContType{None=0,Action=1,ShapeKey=2,Gpencil=3,Dopesheet=4,FCurves=5,Drivers=6,Nla=7,Channel=8,Mask=9,Timeline=10,CacheFile=11}
impl AnimContType{pub fn can_have_greasepencil(&self)->bool{matches!(self,Self::Dopesheet|Self::Timeline|Self::Gpencil)}}
pub fn anim_animdata_can_have_greasepencil(t:AnimContType)->bool{t.can_have_greasepencil()}
#[derive(Clone,Debug,Default)]
pub struct MPathTarget{pub mpath:Option<u64>,pub keylist:Option<u64>,pub ob:Option<u64>,pub pchan:Option<u64>}
#[derive(Clone,Debug,Default)]
pub struct AnimContext{
 pub datatype:Option<AnimContType>,pub dopesheet_mode:i32,pub grapheditor_mode:i32,
 pub filter_flag:u32,pub filter_flag2:u32,pub spacetype:i32,pub regiontype:i32,
 pub area:Option<u64>,pub sl:Option<u64>,pub region:Option<u64>,pub ads:Option<u64>,
 pub bmain:Option<u64>,pub scene:Option<u64>,pub view_layer:Option<u64>,
 pub depsgraph:Option<u64>,pub obact:Option<u64>,
 pub active_action:Option<u64>,pub active_action_user:Option<u64>,
 pub markers:Option<u64>,pub reports:Option<u64>}
impl AnimContext{pub fn is_valid(&self)->bool{self.datatype.is_some()&&self.bmain.is_some()}}
// ---- Channel types (order synchronized with ACF_* defines upstream) -----
macro_rules! channel_types{($($name:ident),+ $(,)?)=>{#[derive(Clone,Copy,PartialEq,Eq,Debug)]#[repr(i32)]
 pub enum AnimChannelType{None=0,AnimData,SpecialDataUnused,$($name),+,NumTypes}
 impl AnimChannelType{pub fn is_summary(&self)->bool{matches!(self,Self::Summary)}
  pub fn is_fcurve(&self)->bool{matches!(self,Self::FCurve|Self::NlaCurve)}}}}
channel_types!(Summary,Scene,Object,Group,FCurve,NlaControls,NlaCurve,FillActLayered,ActionSlot,FillActd,FillDrivers,
 DsMat,DsLam,DsCam,DsCacheFile,DsCur,DsSKey,DsWor,DsNTree,DsPart,DsMball,DsArm,DsMesh,DsTex,DsLat,DsLineStyle,DsSpk,
 DsGpencil,DsMClip,DsHair,DsPointCloud,DsVolume,DsLightProbe,ShapeKey,GpLayer,GreasePencilDatablock,
 GreasePencilLayerGroup,GreasePencilLayer,MaskDatablock,MaskLayer,NlaTrack,NlaAction,Palette);
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum AnimKeyType{None,FCurve,GpFrame,MaskLay,NlaStrip,All,Sce,Ob,Act,Group,ActionLayered,ActionSlot,GreasePencilCel,GreasePencilData,GreasePencilGroup}
pub mod update_flags{pub const DEPS:u32=1<<0;pub const ORDER:u32=1<<1;pub const HANDLES:u32=1<<2;
 pub const DEFAULT:u32=DEPS|ORDER|HANDLES;pub const DEFAULT_NOHANDLES:u32=DEFAULT&!HANDLES;}
#[derive(Clone,Debug,Default)]
pub struct AnimListElem{
 pub data:Option<u64>,pub channel_type:Option<AnimChannelType>,pub flag:i32,pub index:i32,
 pub slot_handle:i32,pub update:u32,pub tag:bool,pub datatype:Option<AnimKeyType>,
 pub key_data:Option<u64>,pub id:Option<u64>,pub adt:Option<u64>,pub bmain:Option<u64>,
 pub fcurve_owner_id:Option<u64>,pub owner:Option<u64>,pub name:String,pub selected:bool,pub expanded:bool}
impl AnimListElem{pub fn tag_update(&mut self,flags:u32){self.update|=flags;}}
// ---- Filtering -----------------------------------------------------------
pub mod filter_flags{
 pub const DATA_VISIBLE:u32=1<<0;pub const LIST_VISIBLE:u32=1<<1;pub const CURVE_VISIBLE:u32=1<<2;
 pub const LIST_CHANNELS:u32=1<<3;pub const ACTIVE:u32=1<<4;pub const ACTGROUPED:u32=1<<5;
 pub const SEL:u32=1<<6;pub const UNSEL:u32=1<<7;pub const FOREDIT:u32=1<<8;pub const SELEDIT:u32=1<<9;
 pub const ANIMDATA:u32=1<<10;pub const NODUPLIS:u32=1<<11;pub const FCURVESONLY:u32=1<<12;
 pub const TMP_PEEK:u32=1<<30;pub const TMP_IGNORE_ONLYSEL:u32=1u32<<31;}
pub fn anim_animdata_filter(elems:&[AnimListElem],flags:u32)->Vec<usize>{
 let mut seen:Vec<Option<u64>>=Vec::new();let mut out=Vec::new();
 for (i,e) in elems.iter().enumerate(){
  if flags&filter_flags::FCURVESONLY!=0&&!e.channel_type.map_or(false,|t|t.is_fcurve()){continue;}
  if flags&filter_flags::SEL!=0&&flags&filter_flags::TMP_IGNORE_ONLYSEL==0&&!e.selected{continue;}
  if flags&filter_flags::UNSEL!=0&&e.selected{continue;}
  if flags&filter_flags::NODUPLIS!=0{if seen.contains(&e.data){continue;}seen.push(e.data);}
  out.push(i);}
 out}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagDepsgraph,Notifier(&'static str),SortKeys,RecalcHandles,DrawCurrentFrame,RefreshNla,SyncChannels}
pub fn anim_animdata_update(elems:&mut[AnimListElem])->Vec<Action>{
 let mut actions=Vec::new();let mut any=0u32;
 for e in elems.iter_mut(){any|=e.update;e.update=0;}
 if any&update_flags::ORDER!=0{actions.push(Action::SortKeys);}
 if any&update_flags::HANDLES!=0{actions.push(Action::RecalcHandles);}
 if any&update_flags::DEPS!=0{actions.push(Action::TagDepsgraph);}
 actions}
pub fn anim_animdata_freelist(elems:&mut Vec<AnimListElem>){elems.clear();}
// ---- Channel roles/settings ----------------------------------------------
#[derive(Clone,Copy,PartialEq,Eq,Debug)]#[repr(i32)]pub enum AnimChannelRole{Expander=-1,Channel=1}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum AnimChannelsSetFlag{Clear,Add,Invert,Toggle,ExtendRange}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum AnimChannelSetting{Select,Protect,Mute,Expand,Visible,Solo,Pinned,ModOff,AlwaysVisible}
#[derive(Clone,Debug)]
pub struct AnimChannelTypeInfo{pub channel_type:AnimChannelType,pub name:&'static str,pub role:AnimChannelRole,pub has_setting:fn(AnimChannelSetting)->bool}
fn all_settings(_:AnimChannelSetting)->bool{true}
fn select_only(s:AnimChannelSetting)->bool{matches!(s,AnimChannelSetting::Select|AnimChannelSetting::Expand|AnimChannelSetting::Visible)}
pub const CHANNEL_TYPE_INFO:&[AnimChannelTypeInfo]=&[
 AnimChannelTypeInfo{channel_type:AnimChannelType::Summary,name:"Summary",role:AnimChannelRole::Expander,has_setting:select_only},
 AnimChannelTypeInfo{channel_type:AnimChannelType::FCurve,name:"F-Curve",role:AnimChannelRole::Channel,has_setting:all_settings},
 AnimChannelTypeInfo{channel_type:AnimChannelType::Group,name:"Group",role:AnimChannelRole::Expander,has_setting:select_only},
 AnimChannelTypeInfo{channel_type:AnimChannelType::NlaTrack,name:"NLA Track",role:AnimChannelRole::Channel,has_setting:all_settings},
 AnimChannelTypeInfo{channel_type:AnimChannelType::GreasePencilLayer,name:"Grease Pencil Layer",role:AnimChannelRole::Channel,has_setting:all_settings},
];
pub fn anim_channel_get_typeinfo(ale:&AnimListElem)->Option<&'static AnimChannelTypeInfo>{
 CHANNEL_TYPE_INFO.iter().find(|i|Some(i.channel_type)==ale.channel_type)}
pub fn anim_anim_channels_select_set(elems:&mut[AnimListElem],sel:AnimChannelsSetFlag,range:Option<(usize,usize)>){
 match sel{
  AnimChannelsSetFlag::Clear=>for e in elems{e.selected=false;},
  AnimChannelsSetFlag::Add=>for e in elems{e.selected=true;},
  AnimChannelsSetFlag::Invert|AnimChannelsSetFlag::Toggle=>for e in elems{e.selected=!e.selected;},
  AnimChannelsSetFlag::ExtendRange=>if let Some((a,b))=range{for i in a.min(b)..=a.max(b){if let Some(e)=elems.get_mut(i){e.selected=true;}}}}}
pub fn anim_anim_channels_select_toggle(elems:&mut[AnimListElem]){anim_anim_channels_select_set(elems,AnimChannelsSetFlag::Toggle,None)}
pub fn anim_is_active_channel(ale:&AnimListElem,active:Option<usize>,index:usize)->bool{active==Some(index)&&ale.data.is_some()}
pub fn anim_channel_setting_get(ale:&AnimListElem,setting:AnimChannelSetting)->bool{
 match setting{AnimChannelSetting::Select=>ale.selected,AnimChannelSetting::Expand=>ale.expanded,_=>false}}
pub fn anim_channel_setting_set(ale:&mut AnimListElem,setting:AnimChannelSetting,value:bool){
 match setting{AnimChannelSetting::Select=>ale.selected=value,AnimChannelSetting::Expand=>ale.expanded=value,_=>{}}}
// ---- UI metrics ------------------------------------------------------------
pub fn anim_ui_get_keyframe_scale_factor()->f32{1.0}
pub fn anim_ui_get_channel_scale_factor()->f32{1.0}
pub fn anim_ui_get_key_size()->f32{8.0}
pub fn anim_ui_get_channel_height()->f32{20.0}
pub fn anim_ui_get_channel_skip()->f32{2.0}
pub fn anim_ui_get_channel_step()->f32{anim_ui_get_channel_height()+anim_ui_get_channel_skip()}
pub fn anim_ui_get_first_channel_top(view_ymax:f32)->f32{view_ymax-anim_ui_get_channel_step()}
pub fn anim_ui_get_channels_total_height(item_count:i32)->f32{item_count.max(0)as f32*anim_ui_get_channel_step()}
pub fn anim_ui_get_channel_name_width()->f32{200.0}
pub fn anim_ui_get_channel_button_width()->f32{16.0}
pub fn anim_ui_get_channel_index(view_ymax:f32,view_y:i32)->i32{
 let top=anim_ui_get_first_channel_top(view_ymax);
 ((top-view_y as f32)/anim_ui_get_channel_step()).floor()as i32}
pub fn anim_channel_y_extents(index:i32,view_ymax:f32)->(f32,f32){
 let top=anim_ui_get_first_channel_top(view_ymax)-index as f32*anim_ui_get_channel_step();
 (top-anim_ui_get_channel_height(),top)}
// ---- Drawing current frame / ranges ---------------------------------------
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum AnimEditDrawCurrentFrame{None,OnlyCurrent,WithPreview}
pub fn anim_draw_cfra(_flag:AnimEditDrawCurrentFrame)->Vec<Action>{vec![Action::DrawCurrentFrame]}
pub fn anim_draw_previewrange(preview:Option<(i32,i32)>)->Option<(i32,i32)>{preview}
pub fn anim_frame_range_view2d_add_xmargin(view_rect:(f32,f32,f32,f32),margin:f32)->(f32,f32,f32,f32){
 (view_rect.0-margin,view_rect.1,view_rect.2+margin,view_rect.3)}
// ---- FModifier panels / copy buffer ----------------------------------------
pub type PanelTypePollFn=fn(has_context:bool)->bool;
pub type UiListPanelIdFromDataFunc=fn(data:u64)->String;
#[derive(Clone,Debug,Default)]pub struct FModifier{pub name:String,pub active:bool,pub muted:bool}
#[derive(Clone,Debug,Default)]pub struct FModifierCopyBuffer{pub modifiers:Vec<FModifier>}
impl FModifierCopyBuffer{
 pub fn free(&mut self){self.modifiers.clear();}
 pub fn copy_to_buf(&mut self,modifiers:&[FModifier],active_only:bool)->bool{
  self.modifiers=modifiers.iter().filter(|m|!active_only||m.active).cloned().collect();
  !self.modifiers.is_empty()}
 pub fn paste_from_buf(&self,modifiers:&mut Vec<FModifier>,replace:bool)->bool{
  if self.modifiers.is_empty(){return false;}
  if replace{modifiers.clear();}
  modifiers.extend(self.modifiers.iter().cloned());true}}
pub fn anim_fmodifier_panels()->&'static[&'static str]{&["Generator","Envelope","Cycles","Noise","Limits","Stepped"]}
pub fn anim_modifier_panels_register_graph_and_nla()->Vec<&'static str>{anim_fmodifier_panels().to_vec()}
pub fn anim_modifier_panels_register_graph_only()->Vec<&'static str>{anim_fmodifier_panels().to_vec()}
// ---- Names / colors ---------------------------------------------------------
pub fn getname_anim_fcurve(rna_path:&str,array_index:i32)->String{
 let base=rna_path.rsplit('.').next().unwrap_or(rna_path);
 let pretty=base.replace('_'," ");
 let mut chars=pretty.chars();let cap=match chars.next(){Some(c)=>c.to_uppercase().collect::<String>()+chars.as_str(),None=>String::new()};
 if array_index>=0{format!("{} {}",cap,["X","Y","Z","W"].get(array_index as usize).copied().unwrap_or(""))}else{cap}}
pub fn getname_anim_fcurve_for_slot(slot_name:&str,rna_path:&str,array_index:i32)->String{
 format!("{}: {}",slot_name,getname_anim_fcurve(rna_path,array_index))}
pub fn getcolor_fcurve_rainbow(cur:i32,tot:i32)->[f32;3]{
 if tot<=0{return [1.0,1.0,1.0];}
 let h=(cur.rem_euclid(tot)as f32/tot as f32)*6.0;let i=h.floor()as i32;let f=h-i as f32;
 match i.rem_euclid(6){0=>[1.0,f,0.0],1=>[1.0-f,1.0,0.0],2=>[0.0,1.0,f],3=>[0.0,1.0-f,1.0],4=>[f,0.0,1.0],_=>[1.0,0.0,1.0-f]}}
pub fn nla_action_get_color(action_name:&str)->[f32;4]{
 let mut hash=0u32;for b in action_name.bytes(){hash=hash.wrapping_mul(31).wrapping_add(b as u32);}
 let c=getcolor_fcurve_rainbow((hash%12)as i32,12);[c[0],c[1],c[2],1.0]}
// ---- NLA mapping -------------------------------------------------------------
#[derive(Clone,Copy,Debug)]pub struct NlaStripInfo{pub start:f32,pub end:f32,pub action_start:f32,pub action_end:f32,pub scale:f32,pub repeat:f32}
impl NlaStripInfo{
 pub fn scene_to_action(&self,frame:f32)->f32{
  if self.scale.abs()<1e-9{return self.action_start;}
  self.action_start+(frame-self.start)/self.scale}
 pub fn action_to_scene(&self,frame:f32)->f32{self.start+(frame-self.action_start)*self.scale}}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum NlaTimeConvertMode{SceneToStrip,StripToScene}
pub fn anim_nla_mapping_allowed(ale:&AnimListElem)->bool{
 matches!(ale.channel_type,Some(AnimChannelType::NlaAction|AnimChannelType::FCurve))&&ale.owner.is_some()}
pub fn anim_nla_tweakedit_remap(ale:&AnimListElem,strip:Option<&NlaStripInfo>,cframe:f32,mode:NlaTimeConvertMode)->f32{
 if !anim_nla_mapping_allowed(ale){return cframe;}
 match (strip,mode){(Some(s),NlaTimeConvertMode::SceneToStrip)=>s.scene_to_action(cframe),
  (Some(s),NlaTimeConvertMode::StripToScene)=>s.action_to_scene(cframe),_=>cframe}}
pub fn ed_nla_postop_refresh()->Vec<Action>{vec![Action::RefreshNla,Action::TagDepsgraph]}
// ---- Unit / time mapping ------------------------------------------------------
pub mod unit_conv_flags{pub const NONE:u16=0;pub const RESTORE:u16=1<<0;pub const ONLYKEYS:u16=1<<1;
 pub const ONLYSEL:u16=1<<2;pub const SELVERTS:u16=1<<3;pub const NORMALIZE:u16=1<<5;pub const NORMALIZE_FREEZE:u16=1<<6;}
#[derive(Clone,Copy,Debug)]pub struct UnitMapping{pub offset:f32,pub scale:f32}
impl UnitMapping{pub fn identity()->Self{Self{offset:0.0,scale:1.0}}
 pub fn apply(&self,v:f32)->f32{(v+self.offset)*self.scale}
 pub fn restore(&self,v:f32)->f32{if self.scale.abs()<1e-12{v}else{v/self.scale-self.offset}}}
#[derive(Clone,Copy,Debug)]pub struct TimeMapping{pub offset:f32,pub scale:f32}
impl TimeMapping{pub fn identity()->Self{Self{offset:0.0,scale:1.0}}
 /// Solve y = (x + offset) * scale and its inverse.
 pub fn apply(&self,x:f32)->f32{(x+self.offset)*self.scale}
 pub fn invert(&self,y:f32)->f32{if self.scale.abs()<1e-12{y}else{y/self.scale-self.offset}}}
pub fn anim_get_normalization_flags(normalize:bool,freeze:bool)->u16{
 let mut f=0;if normalize{f|=unit_conv_flags::NORMALIZE;}if freeze{f|=unit_conv_flags::NORMALIZE_FREEZE;}f}
pub fn anim_unit_mapping_get(scene_unit_scale:f32,flag:u16)->UnitMapping{
 if flag&unit_conv_flags::NORMALIZE!=0{UnitMapping{offset:0.0,scale:1.0}}
 else{UnitMapping{offset:0.0,scale:scene_unit_scale}}}
pub fn anim_nla_time_mapping_get(strip:Option<&NlaStripInfo>)->TimeMapping{
 match strip{Some(s)=>TimeMapping{offset:-s.start,scale:if s.scale.abs()<1e-9{1.0}else{1.0/s.scale}},None=>TimeMapping::identity()}}
pub fn anim_id_update()->Vec<Action>{vec![Action::TagDepsgraph]}
pub fn anim_list_elem_update(ale:&mut AnimListElem)->Vec<Action>{ale.tag_update(update_flags::DEFAULT);vec![Action::TagDepsgraph]}
pub fn anim_sync_data_to_animchannels()->Vec<Action>{vec![Action::SyncChannels]}
pub fn anim_center_frame(current:f32,view_width:f32)->(f32,f32){(current-view_width*0.5,current+view_width*0.5)}
// ---- Operator/keymap registration tables ---------------------------------------
pub const OPERATOR_TYPES_ANIMCHANNELS:&[&str]=&["ANIM_OT_channels_select_all","ANIM_OT_channels_delete","ANIM_OT_channel_select_keys"];
pub const OPERATOR_TYPES_ANIM:&[&str]=&["ANIM_OT_keyframe_insert","ANIM_OT_keyframe_delete","ANIM_OT_previewrange_set"];
pub const OPERATOR_MACROS_GRAPH:&[&str]=&["GRAPH_OT_duplicate_move","GRAPH_OT_extrude_move"];
pub const OPERATOR_MACROS_ACTION:&[&str]=&["ACTION_OT_duplicate_move","ACTION_OT_extrude_move"];
pub const OPERATOR_MACROS_NLA:&[&str]=&["NLA_OT_duplicate_move","NLA_OT_extrude_move"];
pub fn ed_operatortypes_animchannels()->&'static[&'static str]{OPERATOR_TYPES_ANIMCHANNELS}
pub fn ed_keymap_animchannels()->&'static[(&'static str,&'static str)]{&[("A","ANIM_OT_channels_select_all")]}
pub fn ed_operatortypes_anim()->&'static[&'static str]{OPERATOR_TYPES_ANIM}
pub fn ed_keymap_anim()->&'static[(&'static str,&'static str)]{&[("I","ANIM_OT_keyframe_insert"),("P","ANIM_OT_previewrange_set")]}
pub fn ed_operatormacros_graph()->&'static[&'static str]{OPERATOR_MACROS_GRAPH}
pub fn ed_operatormacros_action()->&'static[&'static str]{OPERATOR_MACROS_ACTION}
pub fn ed_operatormacros_nla()->&'static[&'static str]{OPERATOR_MACROS_NLA}
// ---- Misc declarations ----------------------------------------------------------
pub fn ed_drivers_editor_init()->Vec<Action>{vec![Action::SyncChannels]}
pub fn ed_anim_ale_fcurve_delete(elems:&mut Vec<AnimListElem>,index:usize)->bool{
 if index<elems.len(){elems.remove(index);true}else{false}}
pub fn tag_for_recalc(target:&mut MPathTarget){target.keylist=None;}
pub fn animviz_depsgraph_build()->Vec<Action>{vec![Action::TagDepsgraph]}
pub fn animviz_update_motionpath_preview(targets:&[MPathTarget])->usize{targets.len()}
pub fn animviz_clear_motionpath_preview(targets:&mut[MPathTarget]){for t in targets{t.keylist=None;}}
pub fn animviz_calc_motionpaths(targets:&[MPathTarget])->usize{targets.iter().filter(|t|t.ob.is_some()).count()}
pub fn animviz_motionpath_compute_range(frames:&[i32])->Option<(i32,i32)>{
 match (frames.iter().min(),frames.iter().max()){(Some(&a),Some(&b))=>Some((a,b)),_=>None}}
pub fn convert_rotation_keys(keys:&mut[[f32;3]],to_euler:bool)->bool{
 // Stand-in: quaternion<->euler conversion recorded; keys normalized in place.
 for k in keys.iter_mut(){let l=(k[0]*k[0]+k[1]*k[1]+k[2]*k[2]).sqrt();
  if l>1e-9&&!to_euler{for v in k.iter_mut(){*v/=l;}}}true}
#[cfg(test)]mod tests{use super::*;
 #[test]fn filter_and_update(){let mut elems=vec![
   AnimListElem{channel_type:Some(AnimChannelType::FCurve),selected:true,data:Some(1),..Default::default()},
   AnimListElem{channel_type:Some(AnimChannelType::Group),selected:false,data:Some(2),..Default::default()}];
  assert_eq!(anim_animdata_filter(&elems,filter_flags::FCURVESONLY),vec![0]);
  elems[0].tag_update(update_flags::DEFAULT);
  assert_eq!(anim_animdata_update(&mut elems).len(),3);}
 #[test]fn mappings(){let strip=NlaStripInfo{start:10.0,end:30.0,action_start:0.0,action_end:10.0,scale:2.0,repeat:1.0};
  assert_eq!(strip.scene_to_action(20.0),5.0);assert_eq!(strip.action_to_scene(5.0),20.0);
  let tm=anim_nla_time_mapping_get(Some(&strip));assert!((tm.apply(20.0)-5.0).abs()<1e-6);
  assert_eq!(getname_anim_fcurve("location",0),"Location X");
  assert_eq!(anim_ui_get_channels_total_height(3),66.0);}}
