//! Rust mirror of `source/blender/nodes/NOD_defaults.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_defaults.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: context/Main ID handling omitted, default tree layout kept";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct DefaultNode{pub idname:String,pub location:[i32;2]}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct DefaultTree{pub nodes:Vec<DefaultNode>,pub links:Vec<(String,String,String,String)>}
fn n(id:&str,x:i32,y:i32)->DefaultNode{DefaultNode{idname:id.into(),location:[x,y]}}
pub fn node_tree_shader_default()->DefaultTree{DefaultTree{
 nodes:vec![n("ShaderNodeOutputMaterial",300,300),n("ShaderNodeBsdfPrincipled",10,300)],
 links:vec![("ShaderNodeBsdfPrincipled".into(),"BSDF".into(),"ShaderNodeOutputMaterial".into(),"Surface".into())]}}
pub fn node_tree_composit_default_init()->DefaultTree{DefaultTree{
 nodes:vec![n("CompositorNodeRLayers",185,400),n("CompositorNodeComposite",500,400)],
 links:vec![("CompositorNodeRLayers".into(),"Image".into(),"CompositorNodeComposite".into(),"Image".into())]}}
#[cfg(test)] mod tests{use super::*;#[test]fn defaults(){
 assert_eq!(node_tree_shader_default().links.len(),1);
 assert_eq!(node_tree_composit_default_init().nodes[0].idname,"CompositorNodeRLayers");}}
