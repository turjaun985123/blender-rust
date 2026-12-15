//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_items_ops.hh`.
//!
//! Socket-items operators modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_items_ops.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 451;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: wmOperator/RNA plumbing modelled as data; add/remove/move logic implemented";

/// Move direction for the move-item operator (0 = up, 1 = down in
/// the original RNA enum).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MoveDirection{Up,Down}
impl MoveDirection{
 pub fn from_int(v:i32)->Self{if v==1{Self::Down}else{Self::Up}}
 pub fn to_int(self)->i32{match self{Self::Up=>0,Self::Down=>1}}
 pub fn delta(self)->i32{match self{Self::Up=>-1,Self::Down=>1}}
}
/// Item list the operators act on.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct OperatedItems{pub names:Vec<String>,pub active_index:i32}
impl OperatedItems{
 pub fn new()->Self{Self{names:Vec::new(),active_index:-1}}
 fn clamp_active(&mut self){
  self.active_index=if self.names.is_empty(){-1}
   else{self.active_index.clamp(0,self.names.len() as i32-1)};}
}
/// Operator properties shared by the item operators.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct OperatorProps{
 pub node_identifier:i32,pub index:i32,pub show_dialog:bool,
 pub init_from_active:bool,pub direction:MoveDirection}
impl Default for MoveDirection{fn default()->Self{Self::Up}}
/// Whether an add dialog is needed (accessor has type or name).
pub fn add_needs_dialog(has_type:bool,has_name:bool,show_dialog:bool)->bool{
 show_dialog&&(has_type||has_name)}
/// Add an item; optionally initialized from the active item's name.
/// Returns the new index.
pub fn add_item(items:&mut OperatedItems,props:&OperatorProps,
 new_name:&str)->usize{
 let name=if props.init_from_active&&items.active_index>=0{
   items.names[items.active_index as usize].clone()}
  else{new_name.to_string()};
 items.names.push(name);
 items.active_index=items.names.len() as i32-1;
 items.names.len()-1}
/// Remove the active item; false when there is none.
pub fn remove_active_item(items:&mut OperatedItems)->bool{
 if items.active_index<0||items.names.is_empty(){return false;}
 items.names.remove(items.active_index as usize);
 items.clamp_active();true}
/// Remove the item at the operator's index property.
pub fn remove_item_by_index(items:&mut OperatedItems,props:&OperatorProps)->bool{
 let index=props.index;
 if index<0||index as usize>=items.names.len(){return false;}
 items.names.remove(index as usize);
 items.clamp_active();true}
/// Move the active item one step; false at the ends.
pub fn move_active_item(items:&mut OperatedItems,direction:MoveDirection)->bool{
 let from=items.active_index;
 let to=from+direction.delta();
 if from<0||to<0||to as usize>=items.names.len(){return false;}
 items.names.swap(from as usize,to as usize);
 items.active_index=to;true}
/// Operator idnames created by make_common_operators for an accessor
/// prefix (add/remove/move).
pub fn common_operator_idnames(prefix:&str)->[String;3]{
 [format!("{prefix}_add"),format!("{prefix}_remove"),format!("{prefix}_move")]}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn add_remove_move_flow(){
  let mut items=OperatedItems::new();
  let props=OperatorProps::default();
  add_item(&mut items,&props,"A");
  add_item(&mut items,&props,"B");
  assert_eq!(items.active_index,1);
  assert!(move_active_item(&mut items,MoveDirection::Up));
  assert_eq!(items.names,vec!["B".to_string(),"A".to_string()]);
  assert!(!move_active_item(&mut items,MoveDirection::Up));
  assert!(remove_active_item(&mut items));
  assert_eq!(items.names,vec!["A".to_string()]);}
 #[test]fn remove_by_index_and_dialog(){
  let mut items=OperatedItems::new();
  add_item(&mut items,&OperatorProps::default(),"A");
  let props=OperatorProps{index:5,..OperatorProps::default()};
  assert!(!remove_item_by_index(&mut items,&props));
  assert!(add_needs_dialog(true,false,true));
  assert!(!add_needs_dialog(false,false,true));}
 #[test]fn direction_round_trip(){
  assert_eq!(MoveDirection::from_int(1).to_int(),1);
  assert_eq!(MoveDirection::Up.delta(),-1);}
}
