//! Rust conversion of upstream Blender file `source/blender/nodes/composite/node_composite_util.hh`.
//!
//! Compositor node utility declarations modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/node_composite_util.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Declared functions of the original header.
pub const DECLARED_FUNCTIONS:&[&str]=&[
 "cmp_node_poll_default","cmp_node_type_base"];
/// Tree idname compositor nodes poll for.
pub const COMPOSITOR_TREE_IDNAME:&str="CompositorNodeTree";
/// Poll signature: (tree idname) -> (allowed, disabled hint).
pub fn cmp_node_poll_default(tree_idname:&str)->(bool,Option<&'static str>){
 if tree_idname!=COMPOSITOR_TREE_IDNAME{
  (false,Some("Not a compositor node tree"))}
 else{(true,None)}}
/// Node type base produced by cmp_node_type_base.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CompositorNodeTypeBase{
 pub idname:String,pub legacy_type:Option<i16>}
pub fn cmp_node_type_base(idname:&str,legacy_type:Option<i16>)
 ->CompositorNodeTypeBase{
 CompositorNodeTypeBase{idname:idname.to_string(),legacy_type}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn declarations_present(){
  assert_eq!(DECLARED_FUNCTIONS.len(),2);
  assert!(cmp_node_poll_default(COMPOSITOR_TREE_IDNAME).0);
  assert!(!cmp_node_poll_default("ShaderNodeTree").0);}
 #[test]fn type_base(){
  let base=cmp_node_type_base("CompositorNodeCrop",None);
  assert_eq!(base.legacy_type,None);}
}
