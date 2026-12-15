//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_shader_nodes_multi_function.hh`.
//!
//! Shader multi-function user data modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_shader_nodes_multi_function.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NodeWarningType{Error,Warning,Info}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeWarning{pub warning_type:NodeWarningType,pub message:String}
impl NodeWarning{
 pub fn error(message:&str)->Self{Self{warning_type:NodeWarningType::Error,
  message:message.to_string()}}
 pub fn warning(message:&str)->Self{Self{warning_type:NodeWarningType::Warning,
  message:message.to_string()}}
}
/// User data passed through shader-node multi-function evaluation;
/// collects warnings produced while evaluating.
#[derive(Clone,Debug,Default)]
pub struct ShaderNodesMultiFunctionUserData{pub warnings:Vec<NodeWarning>}
impl ShaderNodesMultiFunctionUserData{
 pub fn new()->Self{Self::default()}
 pub fn add_warning(&mut self,warning:NodeWarning){self.warnings.push(warning);}
 pub fn has_errors(&self)->bool{
  self.warnings.iter().any(|w|w.warning_type==NodeWarningType::Error)}
 pub fn clear(&mut self){self.warnings.clear();}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn warnings_collected(){
  let mut data=ShaderNodesMultiFunctionUserData::new();
  data.add_warning(NodeWarning::warning("clamped"));
  assert!(!data.has_errors());
  data.add_warning(NodeWarning::error("bad input"));
  assert!(data.has_errors());
  data.clear();assert!(data.warnings.is_empty());}
}
