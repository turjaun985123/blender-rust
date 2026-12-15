//! Rust conversion of upstream Blender file `source/blender/nodes/composite/node_composite_util.cc`.
//!
//! Compositor node type base/poll helpers modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/node_composite_util.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 41;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Tree idname compositor nodes poll for.
pub const COMPOSITOR_TREE_IDNAME:&str="CompositorNodeTree";
/// Poll: compositor nodes only appear in compositor trees.
/// Returns (allowed, disabled hint).
pub fn cmp_node_poll_default(tree_idname:&str)->(bool,Option<&'static str>){
 if tree_idname!=COMPOSITOR_TREE_IDNAME{
  (false,Some("Not a compositor node tree"))}
 else{(true,None)}}
/// Node type base fields set by cmp_node_type_base.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CompositorNodeTypeBase{
 pub idname:String,pub legacy_type:Option<i16>,
 pub poll:&'static str,pub insert_link:&'static str,
 pub gather_link_search_ops:&'static str,
}
/// Initialize a compositor node type: base registration plus the
/// compositor poll, default insert-link and basic link search ops.
pub fn cmp_node_type_base(idname:&str,legacy_type:Option<i16>)
 ->CompositorNodeTypeBase{
 CompositorNodeTypeBase{idname:idname.to_string(),legacy_type,
  poll:"cmp_node_poll_default",
  insert_link:"node_insert_link_default",
  gather_link_search_ops:"search_link_ops_for_basic_node"}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn poll_only_compositor(){
  assert_eq!(cmp_node_poll_default("CompositorNodeTree"),(true,None));
  let (allowed,hint)=cmp_node_poll_default("GeometryNodeTree");
  assert!(!allowed);assert!(hint.is_some());}
 #[test]fn type_base_fields(){
  let base=cmp_node_type_base("CompositorNodeBlur",Some(42));
  assert_eq!(base.idname,"CompositorNodeBlur");
  assert_eq!(base.legacy_type,Some(42));
  assert_eq!(base.poll,"cmp_node_poll_default");}
}
