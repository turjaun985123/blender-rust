//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_srna.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_srna.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: RNA struct generation and update callback internals omitted";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum GeometryNodesInputType{
 Fallback=0,Value=1,Attribute=2,Layer=3,BuiltinClosure=4}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct EnumPropertyItem{pub value:i32,pub identifier:&'static str,pub name:&'static str}
const fn item(v:GeometryNodesInputType,id:&'static str,name:&'static str)->EnumPropertyItem{
 EnumPropertyItem{value:v as i32,identifier:id,name}}
pub const ITEMS_FALLBACK:&[EnumPropertyItem]=&[item(GeometryNodesInputType::Fallback,"FALLBACK","Fallback")];
pub const ITEMS_VALUE:&[EnumPropertyItem]=&[item(GeometryNodesInputType::Fallback,"FALLBACK","Fallback"),
 item(GeometryNodesInputType::Value,"VALUE","Value")];
pub const ITEMS_VALUE_OR_ATTRIBUTE:&[EnumPropertyItem]=&[item(GeometryNodesInputType::Value,"VALUE","Value"),
 item(GeometryNodesInputType::Attribute,"ATTRIBUTE","Attribute")];
pub const ITEMS_VALUE_OR_ATTRIBUTE_OR_LAYER:&[EnumPropertyItem]=&[item(GeometryNodesInputType::Value,"VALUE","Value"),
 item(GeometryNodesInputType::Attribute,"ATTRIBUTE","Attribute"),item(GeometryNodesInputType::Layer,"LAYER","Layer")];
pub const ITEMS_FALLBACK_OR_BUILTIN_CLOSURE:&[EnumPropertyItem]=&[item(GeometryNodesInputType::Fallback,"FALLBACK","Fallback"),
 item(GeometryNodesInputType::BuiltinClosure,"BUILTIN_CLOSURE","Built-in Closure")];
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GeneratedTreeSrnaData{pub tree_name:String,pub properties:Vec<String>}
pub fn create_geometry_nodes_rna_for_modifier(tree:&str,inputs:&[&str])->std::sync::Arc<GeneratedTreeSrnaData>{
 std::sync::Arc::new(GeneratedTreeSrnaData{tree_name:tree.into(),properties:inputs.iter().map(|s|s.to_string()).collect()})}
pub fn geometry_nodes_property_update(property:&str)->String{format!("update:{property}")}
#[cfg(test)] mod tests{use super::*;#[test]fn items(){
 assert_eq!(ITEMS_VALUE_OR_ATTRIBUTE_OR_LAYER.len(),3);
 assert_eq!(GeometryNodesInputType::BuiltinClosure as i32,4);}}
