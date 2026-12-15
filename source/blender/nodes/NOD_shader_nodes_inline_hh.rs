//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_shader_nodes_inline.hh`.
//!
//! Shader tree inlining modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_shader_nodes_inline.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: repeat-zone inlining internals modelled; group inlining implemented over stand-ins";

/// Which engine output target to keep while inlining.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NodeShaderOutputTarget{All,Eevee,Cycles}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NodeWarningType{Error,Warning,Info}
#[derive(Clone,Debug,PartialEq)]
pub struct InlineErrorMessage{pub node_name:String,pub message:String,
 pub warning_type:NodeWarningType}
/// Parameters for inlining a shader node tree into another.
#[derive(Clone,Debug)]
pub struct InlineShaderNodeTreeParams{
 pub allow_preserving_repeat_zones:bool,
 pub target_engine:NodeShaderOutputTarget,
 pub error_messages:Vec<InlineErrorMessage>,
}
impl Default for InlineShaderNodeTreeParams{fn default()->Self{Self{
 allow_preserving_repeat_zones:false,
 target_engine:NodeShaderOutputTarget::All,error_messages:Vec::new()}}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct InlineNode{pub name:String,pub idname:String,pub is_group:bool}
/// Inline group nodes of `src` into `dst` with prefixed names.
pub fn inline_shader_node_tree(src:&[InlineNode],dst:&mut Vec<InlineNode>,
 groups:&std::collections::HashMap<String,Vec<InlineNode>>,
 params:&mut InlineShaderNodeTreeParams)->bool{
 let mut ok=true;
 for node in src{
  if node.idname=="ShaderNodeRepeatZone"&&!params.allow_preserving_repeat_zones{
   params.error_messages.push(InlineErrorMessage{
    node_name:node.name.clone(),
    message:"Repeat zone cannot be inlined".to_string(),
    warning_type:NodeWarningType::Error});
   ok=false;continue;}
  if node.is_group{
   match groups.get(&node.idname){
    Some(contents)=>{for inner in contents{
     dst.push(InlineNode{name:format!("{}/{}",node.name,inner.name),
      idname:inner.idname.clone(),is_group:false});}}
    None=>{params.error_messages.push(InlineErrorMessage{
      node_name:node.name.clone(),
      message:format!("Unknown group {}",node.idname),
      warning_type:NodeWarningType::Error});ok=false;}}}
  else{dst.push(node.clone());}}
 ok}
#[cfg(test)]
mod tests{use super::*;
 use std::collections::HashMap;
 #[test]fn group_expanded_with_prefix(){
  let src=vec![InlineNode{name:"G".into(),idname:"GroupTree".into(),is_group:true}];
  let mut groups=HashMap::new();
  groups.insert("GroupTree".to_string(),
   vec![InlineNode{name:"BSDF".into(),idname:"ShaderNodeBsdfPrincipled".into(),is_group:false}]);
  let mut dst=Vec::new();let mut params=InlineShaderNodeTreeParams::default();
  assert!(inline_shader_node_tree(&src,&mut dst,&groups,&mut params));
  assert_eq!(dst[0].name,"G/BSDF");}
 #[test]fn repeat_zone_rejected_unless_allowed(){
  let src=vec![InlineNode{name:"R".into(),idname:"ShaderNodeRepeatZone".into(),is_group:false}];
  let mut dst=Vec::new();let mut params=InlineShaderNodeTreeParams::default();
  assert!(!inline_shader_node_tree(&src,&mut dst,&HashMap::new(),&mut params));
  assert_eq!(params.error_messages.len(),1);
  params.allow_preserving_repeat_zones=true;
  assert!(inline_shader_node_tree(&src,&mut dst,&HashMap::new(),&mut params));}
}
