//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_search_link.hh`.
//!
//! Link search operations modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_search_link.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 175;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: editor node creation/linking modelled as data; search-op gathering implemented";

/// A socket that a new node could connect to the dragged socket.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LinkCandidate{pub node_idname:String,pub socket_name:String,
 pub socket_identifier:String,pub is_input:bool,pub weight:i32}
/// One entry in the link-search menu.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SocketLinkOperation{pub name:String,pub weight:i32,
 pub candidate:LinkCandidate}
/// Parameters for gathering link search operations for a node type.
#[derive(Clone,Debug)]
pub struct GatherLinkSearchOpParams{
 pub node_idname:String,pub tree_name:String,
 pub other_socket_identifier:String,pub other_is_input:bool,
 pub items:Vec<SocketLinkOperation>,
}
impl GatherLinkSearchOpParams{
 pub fn new(node_idname:&str,other_identifier:&str,other_is_input:bool)->Self{
  Self{node_idname:node_idname.to_string(),tree_name:String::new(),
   other_socket_identifier:other_identifier.to_string(),
   other_is_input,items:Vec::new()}}
 /// Direction the new node's socket must have (opposite of dragged).
 pub fn wanted_is_input(&self)->bool{!self.other_is_input}
 pub fn add_item(&mut self,socket_name:&str,candidate:LinkCandidate,weight:i32){
  self.items.push(SocketLinkOperation{
   name:socket_name.to_string(),weight,candidate});}
 pub fn add_item_full_name(&mut self,name:&str,candidate:LinkCandidate,weight:i32){
  self.items.push(SocketLinkOperation{
   name:name.to_string(),weight,candidate});}
 /// Sort by weight descending, then name (menu order).
 pub fn sort_items(&mut self){
  self.items.sort_by(|a,b|b.weight.cmp(&a.weight).then(a.name.cmp(&b.name)));}
}
/// Gather ops for a basic node from its declared sockets: every
/// socket of the wanted direction that can connect (same type or
/// implicit conversion) becomes a menu item.
pub fn search_link_ops_for_basic_node(params:&mut GatherLinkSearchOpParams,
 declared:&[(String,String,String,bool)],other_socket_type:&str){
 for (name,identifier,socket_type,is_input) in declared{
  if *is_input!=params.wanted_is_input(){continue;}
  if socket_type!=other_socket_type&&socket_type!="NodeSocketExtend"{
   continue;}
  let weight=if socket_type==other_socket_type{1}else{0};
  params.add_item(name,LinkCandidate{
   node_idname:params.node_idname.clone(),socket_name:name.clone(),
   socket_identifier:identifier.clone(),is_input:*is_input,weight},weight);}
 params.sort_items();}
/// Same, skipping given socket identifiers.
pub fn search_filtered_link_ops_for_basic_node(
 params:&mut GatherLinkSearchOpParams,
 declared:&[(String,String,String,bool)],other_socket_type:&str,
 skip_identifiers:&[String]){
 let filtered:Vec<_>=declared.iter()
  .filter(|(_,id,_,_)|!skip_identifiers.contains(id)).cloned().collect();
 search_link_ops_for_basic_node(params,&filtered,other_socket_type);}
/// Result of executing a link operation: node added + link made.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LinkSearchResult{pub added_node_idname:String,
 pub connected_socket_identifier:String}
pub fn execute_link_operation(op:&SocketLinkOperation)->LinkSearchResult{
 LinkSearchResult{added_node_idname:op.candidate.node_idname.clone(),
  connected_socket_identifier:op.candidate.socket_identifier.clone()}}
#[cfg(test)]
mod tests{use super::*;
 fn declared()->Vec<(String,String,String,bool)>{
  vec![("Image".into(),"Image".into(),"NodeSocketColor".into(),true),
       ("Factor".into(),"Factor".into(),"NodeSocketFloat".into(),true),
       ("Image".into(),"Image".into(),"NodeSocketColor".into(),false)]}
 #[test]fn gathers_connectable_inputs(){
  // Dragging from an output: new node needs inputs.
  let mut params=GatherLinkSearchOpParams::new("CompositorNodeBlur","Image",false);
  search_link_ops_for_basic_node(&mut params,&declared(),"NodeSocketColor");
  assert_eq!(params.items.len(),1);
  assert_eq!(params.items[0].candidate.socket_identifier,"Image");
  let result=execute_link_operation(&params.items[0]);
  assert_eq!(result.added_node_idname,"CompositorNodeBlur");}
 #[test]fn filtered_skips_identifiers(){
  let mut params=GatherLinkSearchOpParams::new("N","Image",false);
  search_filtered_link_ops_for_basic_node(&mut params,&declared(),
   "NodeSocketColor",&["Image".to_string()]);
  assert!(params.items.is_empty());}
}
