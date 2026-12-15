//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_ui_common.hh` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_ui_common.hh";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

//! Panel-registration declarations shared by modifier UI code.
#[derive(Clone,Debug,Default)] pub struct PanelType{pub idname:String,pub label:String,pub parent:Option<String>,pub modifier_type:i32}
#[derive(Clone,Debug,Default)] pub struct Panel{pub panel_type:PanelType,pub layout:Layout,pub modifier_name:String,pub object_name:String,pub error:Option<String>}
#[derive(Clone,Debug,Default)] pub struct Layout{pub items:Vec<LayoutItem>,pub use_property_split:bool}
#[derive(Clone,Debug,PartialEq)] pub enum LayoutItem{Label(String),Prop(String),Row(Vec<LayoutItem>),Operator(String,String)}
impl Layout{pub fn label(&mut self,t:&str){self.items.push(LayoutItem::Label(t.to_string()));}
 pub fn prop(&mut self,name:&str){self.items.push(LayoutItem::Prop(name.to_string()));}}
#[derive(Clone,Debug,Default)] pub struct PointerRna{pub owner:String,pub modifier_name:String}
#[derive(Clone,Debug,Default)] pub struct RegionType{pub panels:Vec<PanelType>}
pub type PanelDrawFn=fn(&mut Panel);
pub fn modifier_panel_register(region:&mut RegionType,modifier_type:i32,idname:&str,label:&str,_draw:PanelDrawFn)->PanelType{
 let pt=PanelType{idname:idname.to_string(),label:label.to_string(),parent:None,modifier_type};
 region.panels.push(pt.clone());pt}
pub fn modifier_subpanel_register(region:&mut RegionType,name:&str,label:&str,parent:&PanelType,_header:PanelDrawFn,_draw:PanelDrawFn)->PanelType{
 let pt=PanelType{idname:format!("{}{}",parent.idname,name),label:label.to_string(),parent:Some(parent.idname.clone()),modifier_type:parent.modifier_type};
 region.panels.push(pt.clone());pt}
pub fn modifier_vgroup_ui(layout:&mut Layout,vgroup_prop:&str,invert_prop:Option<&str>){
 layout.prop(vgroup_prop);if let Some(inv)=invert_prop{layout.prop(inv);}}
pub fn modifier_error_message_draw(layout:&mut Layout,error:Option<&str>){
 if let Some(e)=error{if !e.is_empty(){layout.label(e);}}}
pub fn modifier_panel_get_property_pointers(panel:&Panel)->(PointerRna,PointerRna){
 (PointerRna{owner:panel.object_name.clone(),modifier_name:panel.modifier_name.clone()},
  PointerRna{owner:panel.object_name.clone(),modifier_name:String::new()})}
#[cfg(test)] mod tests{use super::*;fn draw(_p:&mut Panel){}
#[test] fn register_subpanel(){let mut r=RegionType::default();
 let p=modifier_panel_register(&mut r,1,"DATA_PT_mod","Mod",draw);
 let s=modifier_subpanel_register(&mut r,"_sub","Sub",&p,draw,draw);
 assert_eq!(s.idname,"DATA_PT_mod_sub");assert_eq!(r.panels.len(),2);}}

