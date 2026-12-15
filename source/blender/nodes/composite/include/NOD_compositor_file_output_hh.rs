//! Rust conversion of upstream Blender file `source/blender/nodes/composite/include/NOD_compositor_file_output.hh`.
//!
//! File-output socket-items accessor modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/include/NOD_compositor_file_output.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 124;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image format/blend IO of items modelled as data";

/// Node idname this accessor serves.
pub const NODE_IDNAME:&str="CompositorNodeOutputFile";
pub const HAS_TYPE:bool=true;
pub const HAS_NAME:bool=true;
pub const HAS_NAME_VALIDATION:bool=true;
pub const HAS_VECTOR_DIMENSIONS:bool=true;
pub const CAN_HAVE_EMPTY_NAME:bool=true;
pub const UNIQUE_NAME_SEPARATOR:char='_';
pub mod operator_idnames{
 pub const ADD_ITEM:&str="NODE_OT_file_output_item_add";
 pub const REMOVE_ITEM:&str="NODE_OT_file_output_item_remove";
 pub const MOVE_ITEM:&str="NODE_OT_file_output_item_move";
}
pub mod ui_idnames{
 pub const LIST:&str="DATA_UL_file_output_items";
}
pub mod rna_names{
 pub const ITEMS:&str="file_output_items";
 pub const ACTIVE_INDEX:&str="active_item_index";
}
/// Socket types a file-output item can have.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ItemSocketType{Float,Vector,Color}
impl ItemSocketType{
 pub fn static_socket_type(self)->&'static str{match self{
  Self::Float=>"SOCK_FLOAT",Self::Vector=>"SOCK_VECTOR",
  Self::Color=>"SOCK_RGBA"}}
}
pub fn supports_socket_type(socket_type:&str)->bool{
 matches!(socket_type,"SOCK_FLOAT"|"SOCK_VECTOR"|"SOCK_RGBA")}
/// One file-output item.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FileOutputItem{
 pub name:String,pub identifier:i32,pub socket_type:ItemSocketType,
 pub vector_socket_dimensions:i32,pub save_as_render:bool,
 pub format:String,
}
impl Default for FileOutputItem{
 fn default()->Self{Self{name:String::new(),identifier:0,
  socket_type:ItemSocketType::Color,vector_socket_dimensions:3,
  save_as_render:true,format:"OPEN_EXR".to_string()}}}
/// Items plus active index (get_items_from_node).
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct FileOutputItems{pub items:Vec<FileOutputItem>,
 pub active_item_index:i32}
impl FileOutputItems{
 pub fn new()->Self{Self{items:Vec::new(),active_item_index:-1}}
 /// Next free identifier: max + 1, or 0 when empty.
 pub fn find_available_identifier(&self)->i32{
  self.items.iter().map(|i|i.identifier).max().map(|m|m+1).unwrap_or(0)}
 /// Validate an item name: strip path separators and characters
 /// that are invalid in file names.
 pub fn validate_name(name:&str)->String{
  name.chars().map(|c|match c{
   '/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|'=>'_',other=>other}).collect()}
 /// Make a name unique among items with the '_' separator.
 pub fn make_unique_name(&self,name:&str)->String{
  let base=Self::validate_name(name);
  if !self.items.iter().any(|i|i.name==base){return base;}
  for n in 1..10000{
   let candidate=format!("{base}{UNIQUE_NAME_SEPARATOR}{n}");
   if !self.items.iter().any(|i|i.name==candidate){return candidate;}}
  base}
 /// Initialize a new item with type and (unique) name and add it.
 pub fn init_with_socket_type_and_name(&mut self,
  socket_type:ItemSocketType,name:&str,dimensions:Option<i32>)->usize{
  let identifier=self.find_available_identifier();
  let unique_name=self.make_unique_name(name);
  self.items.push(FileOutputItem{name:unique_name,identifier,socket_type,
   vector_socket_dimensions:dimensions.unwrap_or(3),
   save_as_render:true,format:"OPEN_EXR".to_string()});
  self.active_item_index=self.items.len() as i32-1;
  self.items.len()-1}
 pub fn copy_item(source:&FileOutputItem)->FileOutputItem{source.clone()}
}
/// Socket identifier for an item: "Item_<identifier>".
pub fn socket_identifier_for_item(item:&FileOutputItem)->String{
 format!("Item_{}",item.identifier)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn accessor_constants(){
  assert_eq!(NODE_IDNAME,"CompositorNodeOutputFile");
  assert!(HAS_TYPE&&CAN_HAVE_EMPTY_NAME);
  assert_eq!(operator_idnames::ADD_ITEM,"NODE_OT_file_output_item_add");
  assert_eq!(rna_names::ITEMS,"file_output_items");}
 #[test]fn supported_types(){
  assert!(supports_socket_type("SOCK_RGBA"));
  assert!(!supports_socket_type("SOCK_GEOMETRY"));}
 #[test]fn items_identifiers_and_names(){
  let mut items=FileOutputItems::new();
  items.init_with_socket_type_and_name(ItemSocketType::Color,"Image",None);
  items.init_with_socket_type_and_name(ItemSocketType::Float,"Image",None);
  assert_eq!(items.items[0].identifier,0);
  assert_eq!(items.items[1].identifier,1);
  assert_eq!(items.items[1].name,"Image_1");
  assert_eq!(socket_identifier_for_item(&items.items[1]),"Item_1");
  assert_eq!(FileOutputItems::validate_name("a/b:c"),"a_b_c");}
}
