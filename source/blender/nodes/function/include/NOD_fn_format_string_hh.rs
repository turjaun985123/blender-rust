//! Rust conversion of upstream Blender file `source/blender/nodes/function/include/NOD_fn_format_string.hh`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/include/NOD_fn_format_string.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[

];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketType{Int,Float,String,Bool,Vector,Color,Rotation,Matrix,Menu}
#[derive(Clone,Debug,PartialEq)]
pub struct FormatStringItem{pub name:String,pub socket_type:SocketType,pub identifier:i32}
pub struct FormatStringItemsAccessor;
impl FormatStringItemsAccessor{
 pub const NODE_IDNAME:&'static str="FunctionNodeFormatString";
 pub const HAS_TYPE:bool=true;pub const HAS_NAME:bool=true;
 pub const HAS_NAME_VALIDATION:bool=true;pub const HAS_CUSTOM_INITIAL_NAME:bool=true;
 pub const UNIQUE_NAME_SEPARATOR:char='_';
 pub const OP_ADD:&'static str="NODE_OT_format_string_item_add";
 pub const OP_REMOVE:&'static str="NODE_OT_format_string_item_remove";
 pub const OP_MOVE:&'static str="NODE_OT_format_string_item_move";
 pub const UI_LIST:&'static str="DATA_UL_format_string_items";
 pub const RNA_ITEMS:&'static str="format_items";
 pub const RNA_ACTIVE_INDEX:&'static str="active_index";
 pub fn supports_socket_type(t:SocketType)->bool{
  matches!(t,SocketType::Int|SocketType::Float|SocketType::String)}
 pub fn socket_identifier_for_item(item:&FormatStringItem)->String{
  format!("Item_{}",item.identifier)}
 pub fn validate_name(name:&str)->String{variable_name_validate(name)}
 pub fn custom_initial_name(existing:&[FormatStringItem],src:&str)->String{
  variable_name_find_short(existing.iter().map(|i|i.name.as_str()),src)}
}
/// Variable names: [A-Za-z_][A-Za-z0-9_]* ; invalid chars become '_',
/// a leading digit gains a '_' prefix, empty becomes "value".
pub fn variable_name_validate(name:&str)->String{
 let mut out=String::new();
 for (i,c) in name.chars().enumerate(){
  if c.is_ascii_alphabetic()||c=='_'||(i>0&&c.is_ascii_digit()){out.push(c);}
  else if c.is_ascii_digit(){out.push('_');out.push(c);}
  else{out.push('_');}}
 if out.is_empty(){"value".to_string()}else{out}}
pub fn make_unique<'a>(existing:impl Iterator<Item=&'a str>,base:&str)->String{
 let taken:Vec<&str>=existing.collect();
 if !taken.contains(&base){return base.to_string();}
 for n in 1..{let cand=format!("{base}_{n}");
  if !taken.contains(&cand.as_str()){return cand;}}
 unreachable!()}
pub fn variable_name_find_short<'a>(existing:impl Iterator<Item=&'a str>,src:&str)->String{
 let taken:Vec<&str>=existing.collect();
 let base=variable_name_validate(src);
 // Prefer the shortest prefix (>=1 char) that is still unique.
 for len in 1..=base.len(){
  let cand=&base[..len];
  if !taken.contains(&cand){return cand.to_string();}}
 make_unique(taken.into_iter(),&base)}
#[derive(Clone,Debug,Default)]
pub struct FormatStringStorage{pub items:Vec<FormatStringItem>,
 pub active_index:i32,pub next_identifier:i32}
impl FormatStringStorage{
 pub fn add_item(&mut self,socket_type:SocketType,name:&str)->Option<&FormatStringItem>{
  if !FormatStringItemsAccessor::supports_socket_type(socket_type){return None;}
  let unique=make_unique(self.items.iter().map(|i|i.name.as_str()),
                         &variable_name_validate(name));
  let id=self.next_identifier;self.next_identifier+=1;
  self.items.push(FormatStringItem{name:unique,socket_type,identifier:id});
  self.active_index=(self.items.len()-1)as i32;
  self.items.last()}
 pub fn remove_item(&mut self,index:usize)->Option<FormatStringItem>{
  if index>=self.items.len(){return None;}
  let it=self.items.remove(index);
  self.active_index=self.active_index.min(self.items.len()as i32-1).max(0);
  Some(it)}
 pub fn move_item(&mut self,from:usize,to:usize)->bool{
  if from>=self.items.len()||to>=self.items.len(){return false;}
  let it=self.items.remove(from);self.items.insert(to,it);
  self.active_index=to as i32;true}
}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn names(){assert_eq!(variable_name_validate("1 a-b"),"_1_a_b");
  assert_eq!(variable_name_validate(""),"value");
  let mut s=FormatStringStorage::default();
  assert!(s.add_item(SocketType::Bool,"x").is_none());
  s.add_item(SocketType::Float,"value");s.add_item(SocketType::Float,"value");
  assert_eq!(s.items[1].name,"value_1");
  assert_eq!(FormatStringItemsAccessor::socket_identifier_for_item(&s.items[1]),"Item_1");}
}
