//! Rust mirror of `source/blender/nodes/NOD_compositor_nodes_srna.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_compositor_nodes_srna.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: RNA struct generation omitted, enum items and data plan kept";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum CompositorNodesInputType{Fallback=0,Value=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct EnumPropertyItem{pub value:i32,pub identifier:&'static str,pub name:&'static str}
pub const COMPOSITOR_NODES_INPUT_TYPE_ITEMS_FALLBACK:&[EnumPropertyItem]=&[
 EnumPropertyItem{value:0,identifier:"FALLBACK",name:"Fallback"}];
pub const COMPOSITOR_NODES_INPUT_TYPE_ITEMS_VALUE:&[EnumPropertyItem]=&[
 EnumPropertyItem{value:0,identifier:"FALLBACK",name:"Fallback"},
 EnumPropertyItem{value:1,identifier:"VALUE",name:"Value"}];
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GeneratedTreeSrnaData{pub tree_name:String,pub for_strip_modifier:bool,pub properties:Vec<String>}
pub fn create_compositor_nodes_rna_for_strip_modifier(tree:&str,inputs:&[&str])->std::sync::Arc<GeneratedTreeSrnaData>{
 std::sync::Arc::new(GeneratedTreeSrnaData{tree_name:tree.into(),for_strip_modifier:true,properties:inputs.iter().map(|s|s.to_string()).collect()}) }
pub fn create_compositor_nodes_rna_for_effect(tree:&str,inputs:&[&str])->std::sync::Arc<GeneratedTreeSrnaData>{
 std::sync::Arc::new(GeneratedTreeSrnaData{tree_name:tree.into(),for_strip_modifier:false,properties:inputs.iter().map(|s|s.to_string()).collect()}) }
#[cfg(test)] mod tests{use super::*;#[test]fn items(){
 assert_eq!(COMPOSITOR_NODES_INPUT_TYPE_ITEMS_VALUE[1].value,CompositorNodesInputType::Value as i32);
 assert!(create_compositor_nodes_rna_for_effect("T",&["a"]).properties.len()==1);}}
