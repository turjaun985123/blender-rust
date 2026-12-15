//! Abstract view item: activation, selection, renaming, filtering.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/views/abstract_view_item.cc";
pub const ORIGINAL_LINES: u32 = 472;
pub const STATUS: &str = "written-partial: uiBut construction, drag controllers, context-menu layout";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Bounds{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum ItemEvent{Activated,Deactivated,Selected,Deselected,Renamed(String),Deleted}
#[derive(Clone,Debug)]
pub struct AbstractViewItem{pub id:String,pub label:String,pub bounds:Bounds,
 pub active:bool,pub selected:bool,pub filtered_visible:bool,pub renaming:bool,
 pub rename_buffer:String,pub supports_rename:bool,pub deleted:bool,
 pub indent_level:usize,pub events:Vec<ItemEvent>}
impl AbstractViewItem{
 pub fn new(id:&str,label:&str)->Self{Self{id:id.into(),label:label.into(),bounds:Bounds::default(),
  active:false,selected:false,filtered_visible:true,renaming:false,rename_buffer:String::new(),
  supports_rename:true,deleted:false,indent_level:0,events:Vec::new()}}
 pub fn debug_name(&self)->String{format!("{}({})",self.label,self.id)}
 pub fn update_from_old(&mut self,old:&AbstractViewItem){
  self.active=old.active;self.selected=old.selected;self.renaming=old.renaming;}
 pub fn should_be_active(&self)->bool{self.active}
 pub fn set_state_active(&mut self){self.active=true;}
 pub fn on_activate(&mut self){self.events.push(ItemEvent::Activated);}
 pub fn activate(&mut self){if !self.active{self.set_state_active();self.on_activate();}}
 pub fn activate_for_context_menu(&mut self){self.activate();self.set_selected(true);}
 pub fn deactivate(&mut self){if self.active{self.active=false;self.events.push(ItemEvent::Deactivated);}}
 pub fn should_be_selected(&self)->bool{self.selected}
 pub fn set_selected(&mut self,v:bool){
  if self.selected!=v{self.selected=v;
   self.events.push(if v{ItemEvent::Selected}else{ItemEvent::Deselected});}}
 pub fn change_state_delayed(&mut self)->ItemEvent{
  if self.active{ItemEvent::Activated}else{ItemEvent::Deactivated}}
 pub fn supports_renaming(&self)->bool{self.supports_rename}
 pub fn get_rename_string(&self)->&str{&self.label}
 pub fn is_renaming(&self)->bool{self.renaming}
 pub fn begin_renaming(&mut self)->bool{
  if !self.supports_rename{return false;}
  self.renaming=true;self.rename_buffer=self.label.clone();true}
 pub fn rename_apply(&mut self)->bool{
  let name=self.rename_buffer.trim().to_string();
  if name.is_empty(){return false;}
  self.label=name.clone();self.events.push(ItemEvent::Renamed(name));true}
 pub fn end_renaming(&mut self){self.renaming=false;}
 pub fn rename(&mut self,new_label:&str)->bool{
  if !self.begin_renaming(){return false;}
  self.rename_buffer=new_label.into();let ok=self.rename_apply();self.end_renaming();ok}
 pub fn add_rename_button(&self)->Option<Bounds>{
  if self.renaming{Some(self.bounds)}else{None}}
 pub fn get_background_color(&self,theme_active:Color,theme_selected:Color,theme_base:Color)->Color{
  if self.active{theme_active}else if self.selected{theme_selected}else{theme_base}}
 pub fn delete_item(&mut self){self.deleted=true;self.events.push(ItemEvent::Deleted);}
 pub fn on_filter(&mut self,filter:&str)->bool{
  self.filtered_visible=filter.is_empty()
   ||self.label.to_lowercase().contains(&filter.to_lowercase());
  self.filtered_visible}
 pub fn should_be_filtered_visible(&self,filter:&str)->bool{
  filter.is_empty()||self.label.to_lowercase().contains(&filter.to_lowercase())}
 pub fn is_filtered_visible(&self)->bool{self.filtered_visible}
 pub fn build_context_menu(&self)->Vec<&'static str>{
  let mut m=vec!["Activate"];
  if self.supports_rename{m.push("Rename");}
  m.push("Delete");m}
 pub fn create_drag_controller(&self)->Option<String>{
  if self.deleted{None}else{Some(self.id.clone())}}
 pub fn create_item_drop_target(&self)->Option<String>{
  if self.filtered_visible{Some(self.id.clone())}else{None}}
 pub fn on_drag_start(&mut self){self.activate();}
}
/// C-API wrapper naming used by non-C++ callers.
pub struct ViewItemApiWrapper<'a>{pub item:&'a mut AbstractViewItem}
impl<'a> ViewItemApiWrapper<'a>{
 pub fn activate(&mut self){self.item.activate();}
 pub fn is_active(&self)->bool{self.item.should_be_active()}
 pub fn label(&self)->&str{&self.item.label}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn activate_select(){let mut i=AbstractViewItem::new("a","A");
  i.activate();i.set_selected(true);assert!(i.active&&i.selected);
  assert_eq!(i.events.len(),2);}
 #[test] fn rename_rejects_empty(){let mut i=AbstractViewItem::new("a","A");
  assert!(!i.rename("  "));assert_eq!(i.label,"A");assert!(i.rename("B"));}
 #[test] fn filter(){let mut i=AbstractViewItem::new("a","Apple");
  assert!(i.on_filter("app"));assert!(!i.on_filter("zzz"));}}
