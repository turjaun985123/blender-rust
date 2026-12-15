//! Rust conversion of upstream Blender file `source/blender/nodes/geometry/include/NOD_geo_bake.hh`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/include/NOD_geo_bake.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 132;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: draw/UI context acquisition and blend file IO omitted; item accessor and bake-state strings implemented";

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
pub enum SocketType{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 Geometry,IntVector,Menu,Bundle,Closure}
#[derive(Clone,Debug,PartialEq)]
pub struct BakeItem{pub name:String,pub socket_type:SocketType,pub identifier:i32}
pub struct BakeItemsAccessor;
impl BakeItemsAccessor{
 pub const NODE_IDNAME:&'static str="GeometryNodeBake";
 pub const HAS_TYPE:bool=true;pub const HAS_NAME:bool=true;
 pub const OP_ADD:&'static str="NODE_OT_bake_node_item_add";
 pub const OP_REMOVE:&'static str="NODE_OT_bake_node_item_remove";
 pub const OP_MOVE:&'static str="NODE_OT_bake_node_item_move";
 pub const UI_LIST:&'static str="DATA_UL_bake_node_items";
 pub const RNA_ITEMS:&'static str="bake_items";
 pub const RNA_ACTIVE_INDEX:&'static str="active_index";
 /// Delegates to the simulation items rule: data types plus geometry,
 /// but not menu/bundle/closure stand-ins.
 pub fn supports_socket_type(t:SocketType)->bool{
  !matches!(t,SocketType::Menu|SocketType::Bundle|SocketType::Closure)}
 pub fn socket_identifier_for_item(item:&BakeItem)->String{
  format!("Item_{}",item.identifier)}
}
pub fn make_unique<'a>(existing:impl Iterator<Item=&'a str>,base:&str)->String{
 let taken:Vec<&str>=existing.collect();
 if !taken.contains(&base){return base.to_string();}
 for n in 1..{let cand=format!("{base}_{n}");
  if !taken.contains(&cand.as_str()){return cand;}}
 unreachable!()}
#[derive(Clone,Debug,Default)]
pub struct BakeStorage{pub items:Vec<BakeItem>,pub active_index:i32,
 pub next_identifier:i32}
impl BakeStorage{
 pub fn add_item(&mut self,socket_type:SocketType,name:&str)->Option<&BakeItem>{
  if !BakeItemsAccessor::supports_socket_type(socket_type){return None;}
  let base=if name.is_empty(){"Value"}else{name};
  let unique=make_unique(self.items.iter().map(|i|i.name.as_str()),base);
  let id=self.next_identifier;self.next_identifier+=1;
  self.items.push(BakeItem{name:unique,socket_type,identifier:id});
  self.active_index=(self.items.len()-1)as i32;self.items.last()}
 pub fn remove_item(&mut self,index:usize)->Option<BakeItem>{
  if index>=self.items.len(){return None;}
  let it=self.items.remove(index);
  self.active_index=self.active_index.min(self.items.len()as i32-1).max(0);Some(it)}
 pub fn move_item(&mut self,from:usize,to:usize)->bool{
  if from>=self.items.len()||to>=self.items.len(){return false;}
  let it=self.items.remove(from);self.items.insert(to,it);
  self.active_index=to as i32;true}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BakeTarget{Packed,OnDisk}
#[derive(Clone,Debug,Default)]
pub struct BakeDrawContext{
 pub baked_range:Option<(i32,i32)>,pub frame_range:Option<(i32,i32)>,
 pub bake_still:bool,pub is_baked:bool,pub bake_target:Option<BakeTarget>,
 pub is_bakeable_in_current_context:bool}
impl BakeDrawContext{
 pub fn baked_string(&self)->String{
  match self.baked_range{
   None=>"Not baked".to_string(),
   Some((a,b)) if self.bake_still=>format!("Baked frame {a}"),
   Some((a,b))=>format!("Baked frames {a} - {b}")}}
 pub fn bake_state_string(&self)->Option<String>{
  if !self.is_bakeable_in_current_context{
   return Some("Baking not available in this context".to_string());}
  if self.is_baked{Some(self.baked_string())}else{None}}
 pub fn can_bake(&self)->bool{self.is_bakeable_in_current_context}
 pub fn can_delete_bake(&self)->bool{self.is_baked}
}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn bake_items(){let mut s=BakeStorage::default();
  assert!(s.add_item(SocketType::Menu,"M").is_none());
  s.add_item(SocketType::Geometry,"Geo");s.add_item(SocketType::Geometry,"Geo");
  assert_eq!(s.items[1].name,"Geo_1");
  assert_eq!(BakeItemsAccessor::socket_identifier_for_item(&s.items[0]),"Item_0");}
 #[test]fn state_string(){let c=BakeDrawContext{is_baked:true,
   baked_range:Some((1,10)),is_bakeable_in_current_context:true,..Default::default()};
  assert_eq!(c.bake_state_string().as_deref(),Some("Baked frames 1 - 10"));}
}
