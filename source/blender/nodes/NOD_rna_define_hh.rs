//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_rna_define.hh`.
//!
//! RNA accessor helpers modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_rna_define.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: RNA runtime/update tagging modelled as data; accessor logic implemented over stand-ins";

/// Stand-in node storage: an enum member plus a flag word.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct NodeStorage{pub enum_member:i32,pub flags:i32}
/// Enum property accessors over a node's stored member.
#[derive(Clone,Copy,Debug)]
pub struct EnumRnaAccessors{
 pub getter:fn(&NodeStorage)->i32,
 pub setter:fn(&mut NodeStorage,i32),
}
/// Boolean property accessors over a flag in a node's stored member.
#[derive(Clone,Copy,Debug)]
pub struct BooleanRnaAccessors{
 pub getter:fn(&NodeStorage)->bool,
 pub setter:fn(&mut NodeStorage,bool),
}
/// Accessors for a plain enum member.
pub fn enum_accessors()->EnumRnaAccessors{EnumRnaAccessors{
 getter:|s|s.enum_member,setter:|s,v|s.enum_member=v}}
/// Accessors for flag bit 0; use flag_get/flag_set for other bits
/// (function pointers cannot capture the flag value).
pub fn boolean_flag_accessors()->BooleanRnaAccessors{
 BooleanRnaAccessors{getter:|s|s.flags&1!=0,
  setter:|s,v|{if v{s.flags|=1;}else{s.flags&=!1;}}}}
pub fn flag_get(storage:&NodeStorage,flag:i32)->bool{storage.flags&flag!=0}
pub fn flag_set(storage:&mut NodeStorage,flag:i32,value:bool){
 if value{storage.flags|=flag;}else{storage.flags&=!flag;}}
/// One enum property item.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EnumPropertyItem{pub value:i32,pub identifier:String,pub name:String}
impl EnumPropertyItem{
 pub fn new(value:i32,identifier:&str,name:&str)->Self{Self{value,
  identifier:identifier.to_string(),name:name.to_string()}}
}
/// Filter enum items.
pub fn enum_items_filter<F:Fn(&EnumPropertyItem)->bool>(
 items:&[EnumPropertyItem],keep:F)->Vec<EnumPropertyItem>{
 items.iter().filter(|i|keep(i)).cloned().collect()}
/// Structure types available per socket type (item filter logic).
pub fn structure_type_items(socket_type:&str)->Vec<EnumPropertyItem>{
 let mut items=vec![EnumPropertyItem::new(0,"SINGLE","Single")];
 let field_capable=matches!(socket_type,
  "NodeSocketFloat"|"NodeSocketInt"|"NodeSocketBool"|"NodeSocketVector"|
  "NodeSocketColor"|"NodeSocketRotation"|"NodeSocketMatrix"|"NodeSocketIntVector");
 if field_capable{items.push(EnumPropertyItem::new(1,"FIELD","Field"));}
 if matches!(socket_type,"NodeSocketFloat"|"NodeSocketVector"|"NodeSocketBool"){
  items.push(EnumPropertyItem::new(2,"GRID","Grid"));}
 items}
/// Update callbacks declared by the header, as names.
pub const UPDATE_CALLBACKS:&[&str]=&[
 "rna_Node_update","rna_Node_socket_update","rna_Node_update_relations",
 "rna_Node_Viewer_shortcut_node_set"];
#[cfg(test)]
mod tests{use super::*;
 #[test]fn enum_accessors_round_trip(){
  let acc=enum_accessors();let mut s=NodeStorage::default();
  (acc.setter)(&mut s,3);assert_eq!((acc.getter)(&s),3);}
 #[test]fn flag_accessors(){
  let mut s=NodeStorage::default();
  flag_set(&mut s,0b100,true);
  assert!(flag_get(&s,0b100));assert!(!flag_get(&s,0b010));
  flag_set(&mut s,0b100,false);assert!(!flag_get(&s,0b100));
  let acc=boolean_flag_accessors();(acc.setter)(&mut s,true);
  assert!((acc.getter)(&s));}
 #[test]fn items_filter_and_structure_types(){
  let items=structure_type_items("NodeSocketFloat");
  assert_eq!(items.len(),3);
  let single=enum_items_filter(&items,|i|i.identifier=="SINGLE");
  assert_eq!(single.len(),1);
  assert_eq!(structure_type_items("NodeSocketGeometry").len(),1);}
}
