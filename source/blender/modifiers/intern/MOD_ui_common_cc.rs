//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_ui_common.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_ui_common.cc";
pub const ORIGINAL_LINES: u32 = 529;
pub const STATUS: &str = "written-partial: RNA/UI widget drawing represented as layout descriptors; operator invocation omitted";

#[derive(Clone,Debug,Default)] pub struct Layout{pub items:Vec<String>,pub use_property_split:bool}
impl Layout{pub fn label(&mut self,t:&str){self.items.push(format!("label:{t}"));}
 pub fn prop(&mut self,n:&str){self.items.push(format!("prop:{n}"));}}
#[derive(Clone,Debug)] pub struct ModifierEntry{pub name:String,pub type_id:i32,pub mode:u32,pub ui_expand_flag:u16,
 pub layout_panel_open_flag:u16,pub error:Option<String>,pub show_viewport:bool,pub show_render:bool,pub show_editmode:bool,pub show_on_cage:bool}
impl Default for ModifierEntry{fn default()->Self{Self{name:String::new(),type_id:0,mode:MODE_REALTIME|MODE_RENDER,ui_expand_flag:0,
 layout_panel_open_flag:0,error:None,show_viewport:true,show_render:true,show_editmode:false,show_on_cage:false}}}
pub const MODE_REALTIME:u32=1<<0;pub const MODE_RENDER:u32=1<<1;pub const MODE_EDITMODE:u32=1<<2;pub const MODE_ON_CAGE:u32=1<<3;
pub const MODE_VIRTUAL:u32=1<<5;pub const MODE_APPLY_ON_SPLINE:u32=1<<6;pub const MODE_DISABLE_TEMPORARY:u32=1<<31;
/// Simulation modifiers cannot be freely reordered/deleted in the UI.
pub fn modifier_is_simulation(type_id:i32)->bool{
 // Cloth 22, Collision 23, Fluid 56, Softbody 10, DynamicPaint 40, Ocean 39.
 matches!(type_id,10|22|23|39|40|56)}
pub fn modifier_can_delete(entry:&ModifierEntry)->bool{entry.mode&MODE_VIRTUAL==0}
pub fn modifier_ui_poll(has_object:bool,has_modifier:bool)->bool{has_object&&has_modifier}
/// Move a modifier within the stack; returns false at the ends or when a
/// simulation modifier would cross another simulation modifier.
pub fn modifier_reorder(stack:&mut Vec<ModifierEntry>,index:usize,direction:i32)->bool{
 let target=index as i32+direction;
 if target<0||target as usize>=stack.len(){return false;}
 let target=target as usize;
 if modifier_is_simulation(stack[index].type_id)&&modifier_is_simulation(stack[target].type_id){return false;}
 stack.swap(index,target);true}
pub fn get_modifier_expand_flag(entry:&ModifierEntry,panel_index:u16)->bool{
 entry.layout_panel_open_flag&(1u16<<panel_index.min(15))!=0}
pub fn set_modifier_expand_flag(entry:&mut ModifierEntry,panel_index:u16,open:bool){
 let bit=1u16<<panel_index.min(15);
 if open{entry.layout_panel_open_flag|=bit;}else{entry.layout_panel_open_flag&=!bit;}}
pub fn modifier_error_message_draw(layout:&mut Layout,entry:&ModifierEntry){
 if let Some(e)=&entry.error{if !e.is_empty(){layout.label(e);}}}
pub fn modifier_vgroup_ui(layout:&mut Layout,vgroup_prop:&str,invert_prop:Option<&str>,text:Option<&str>){
 if let Some(t)=text{layout.label(t);}layout.prop(vgroup_prop);
 if let Some(inv)=invert_prop{layout.prop(inv);}}
#[derive(Clone,Debug,Default)] pub struct PanelType{pub idname:String,pub label:String,pub parent:Option<String>,pub modifier_type:i32}
#[derive(Clone,Debug,Default)] pub struct RegionType{pub panels:Vec<PanelType>}
pub fn modifier_panel_register(region:&mut RegionType,modifier_type:i32,idname:&str,label:&str)->PanelType{
 let pt=PanelType{idname:idname.to_string(),label:label.to_string(),parent:None,modifier_type};
 region.panels.push(pt.clone());pt}
pub fn modifier_subpanel_register(region:&mut RegionType,name:&str,label:&str,parent:&PanelType)->PanelType{
 let pt=PanelType{idname:format!("{}{}",parent.idname,name),label:label.to_string(),parent:Some(parent.idname.clone()),modifier_type:parent.modifier_type};
 region.panels.push(pt.clone());pt}
/// Header descriptor: icon, name, visibility toggles valid for the type.
pub fn modifier_panel_header(entry:&ModifierEntry,supports_editmode:bool,supports_on_cage:bool)->Layout{
 let mut l=Layout::default();
 l.items.push(format!("icon:{}",entry.type_id));
 l.items.push(format!("name:{}",entry.name));
 l.prop("show_render");l.prop("show_viewport");
 if supports_editmode{l.prop("show_in_editmode");}
 if supports_on_cage{l.prop("show_on_cage");}
 l.items.push("operator:OBJECT_OT_modifier_remove".to_string());
 modifier_error_message_draw(&mut l,entry);l}
pub fn modifier_ops_extra_draw(layout:&mut Layout,entry:&ModifierEntry){
 layout.items.push("operator:OBJECT_OT_modifier_copy".to_string());
 if modifier_can_delete(entry){layout.items.push("operator:OBJECT_OT_modifier_remove".to_string());}
 layout.items.push("operator:OBJECT_OT_modifier_move_up".to_string());
 layout.items.push("operator:OBJECT_OT_modifier_move_down".to_string());}
pub fn modifier_grease_pencil_curve_panel_draw(layout:&mut Layout,use_custom_curve:bool){
 layout.prop("use_custom_curve");if use_custom_curve{layout.items.push("curve_mapping".to_string());}}
#[cfg(test)] mod tests{use super::*;
#[test] fn reorder_bounds(){let mut s=vec![ModifierEntry{name:"a".into(),..Default::default()},ModifierEntry{name:"b".into(),..Default::default()}];
 assert!(!modifier_reorder(&mut s,0,-1));assert!(modifier_reorder(&mut s,0,1));assert_eq!(s[0].name,"b");}
#[test] fn expand_flags(){let mut e=ModifierEntry::default();set_modifier_expand_flag(&mut e,3,true);
 assert!(get_modifier_expand_flag(&e,3));set_modifier_expand_flag(&mut e,3,false);assert!(!get_modifier_expand_flag(&e,3));}}

