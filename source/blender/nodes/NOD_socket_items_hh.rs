//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_items.hh`.
//!
//! Socket-items accessor defaults and item list modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_items.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 419;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: DNA item storage/RNA accessors modelled as owned data; accessor trait shape preserved";

/// Accessor capability defaults (SocketItemsAccessorDefaults).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketItemsAccessorDefaults{
 pub has_type:bool,pub has_name:bool,
 pub has_single_identifier_str:bool,pub has_name_validation:bool,
 pub has_custom_initial_name:bool,pub has_vector_dimensions:bool,
 pub can_have_empty_name:bool,pub unique_name_separator:char,
}
impl Default for SocketItemsAccessorDefaults{
 fn default()->Self{Self{has_type:false,has_name:false,
  has_single_identifier_str:true,has_name_validation:false,
  has_custom_initial_name:false,has_vector_dimensions:false,
  can_have_empty_name:false,unique_name_separator:'.'}}}
/// One socket item (e.g. a file-output or capture item).
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SocketItem{pub name:String,pub socket_type:String,
 pub identifier:i32}
impl SocketItem{
 pub fn new(name:&str,socket_type:&str,identifier:i32)->Self{Self{
  name:name.to_string(),socket_type:socket_type.to_string(),identifier}}
}
/// Reference to a node's items plus active index (SocketItemsRef).
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct SocketItemsRef{
 pub items:Vec<SocketItem>,pub active_index:i32}
impl SocketItemsRef{
 pub fn new()->Self{Self{items:Vec::new(),active_index:-1}}
 pub fn len(&self)->usize{self.items.len()}
 pub fn is_empty(&self)->bool{self.items.is_empty()}
 pub fn active_item(&self)->Option<&SocketItem>{
  if self.active_index<0{None}
  else{self.items.get(self.active_index as usize)}}
 pub fn set_active_index(&mut self,index:i32){
  self.active_index=if self.items.is_empty(){-1}
   else{index.clamp(0,self.items.len() as i32-1)};}
 /// Next free numeric identifier (max + 1, or 0 when empty).
 pub fn find_available_identifier(&self)->i32{
  self.items.iter().map(|i|i.identifier).max().map(|m|m+1).unwrap_or(0)}
 pub fn add_item(&mut self,name:&str,socket_type:&str)->usize{
  let identifier=self.find_available_identifier();
  self.items.push(SocketItem::new(name,socket_type,identifier));
  self.active_index=self.items.len() as i32-1;
  self.items.len()-1}
 pub fn remove_item(&mut self,index:usize)->Option<SocketItem>{
  if index>=self.items.len(){return None;}
  let removed=self.items.remove(index);
  if self.items.is_empty(){self.active_index=-1;}
  else if self.active_index>=self.items.len() as i32{
   self.active_index=self.items.len() as i32-1;}
  Some(removed)}
 pub fn move_item(&mut self,from:usize,to:usize)->bool{
  if from>=self.items.len()||to>=self.items.len(){return false;}
  let item=self.items.remove(from);self.items.insert(to,item);
  self.active_index=to as i32;true}
 pub fn item_by_name(&self,name:&str)->Option<&SocketItem>{
  self.items.iter().find(|i|i.name==name)}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn defaults(){
  let d=SocketItemsAccessorDefaults::default();
  assert!(d.has_single_identifier_str);
  assert_eq!(d.unique_name_separator,'.');}
 #[test]fn add_remove_move(){
  let mut items=SocketItemsRef::new();
  items.add_item("A","NodeSocketFloat");
  items.add_item("B","NodeSocketColor");
  assert_eq!(items.active_item().unwrap().name,"B");
  assert_eq!(items.find_available_identifier(),2);
  assert!(items.move_item(1,0));
  assert_eq!(items.items[0].name,"B");
  items.remove_item(0);
  assert_eq!(items.len(),1);
  assert_eq!(items.active_item().unwrap().name,"A");}
 #[test]fn empty_active(){
  let mut items=SocketItemsRef::new();
  assert!(items.active_item().is_none());
  items.set_active_index(5);assert_eq!(items.active_index,-1);}
}
