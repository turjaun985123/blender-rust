//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_warning.hh`.
//!
//! Node warning types modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_warning.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Warning severity type.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum NodeWarningType{Error,Warning,Info}
impl NodeWarningType{
 pub fn from_int(v:i32)->Self{match v{
  1=>Self::Warning,2=>Self::Info,_=>Self::Error}}
 pub fn to_int(self)->i32{match self{
  Self::Error=>0,Self::Warning=>1,Self::Info=>2}}
}
/// How warnings propagate through a node tree.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NodeWarningPropagation{All,ErrorsOnly,None}
/// A node warning: type plus message.
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct NodeWarning{pub warning_type:NodeWarningType,pub message:String}
impl Default for NodeWarning{
 fn default()->Self{Self{warning_type:NodeWarningType::Error,
  message:String::new()}}}
impl NodeWarning{
 pub fn new(warning_type:NodeWarningType,message:&str)->Self{Self{
  warning_type,message:message.to_string()}}
 pub fn error(message:&str)->Self{Self::new(NodeWarningType::Error,message)}
 /// Build from a report (severity, message) pair.
 pub fn from_report(severity:i32,message:&str)->Self{
  let warning_type=if severity>=2{NodeWarningType::Error}
   else if severity==1{NodeWarningType::Warning}
   else{NodeWarningType::Info};
  Self::new(warning_type,message)}
}
/// Icon name for a warning type.
pub fn node_warning_type_icon(warning_type:NodeWarningType)->&'static str{
 match warning_type{NodeWarningType::Error=>"ERROR",
  NodeWarningType::Warning=>"ERROR",NodeWarningType::Info=>"INFO"}}
/// Severity rank (higher = more severe).
pub fn node_warning_type_severity(warning_type:NodeWarningType)->i32{
 match warning_type{NodeWarningType::Error=>2,
  NodeWarningType::Warning=>1,NodeWarningType::Info=>0}}
/// Display name of a warning type.
pub fn node_warning_type_name(warning_type:NodeWarningType)->&'static str{
 match warning_type{NodeWarningType::Error=>"Error",
  NodeWarningType::Warning=>"Warning",NodeWarningType::Info=>"Info"}}
/// Whether a warning of this type propagates under the mode.
pub fn warning_is_propagated(propagation:NodeWarningPropagation,
 warning_type:NodeWarningType)->bool{
 match propagation{
  NodeWarningPropagation::All=>true,
  NodeWarningPropagation::ErrorsOnly=>warning_type==NodeWarningType::Error,
  NodeWarningPropagation::None=>false}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn type_round_trip(){
  assert_eq!(NodeWarningType::from_int(1),NodeWarningType::Warning);
  assert_eq!(NodeWarningType::Info.to_int(),2);
  assert_eq!(node_warning_type_name(NodeWarningType::Error),"Error");}
 #[test]fn severity_order(){
  assert!(node_warning_type_severity(NodeWarningType::Error)
   >node_warning_type_severity(NodeWarningType::Warning));}
 #[test]fn propagation_modes(){
  assert!(warning_is_propagated(NodeWarningPropagation::All,NodeWarningType::Info));
  assert!(!warning_is_propagated(NodeWarningPropagation::ErrorsOnly,NodeWarningType::Info));
  assert!(warning_is_propagated(NodeWarningPropagation::ErrorsOnly,NodeWarningType::Error));
  assert!(!warning_is_propagated(NodeWarningPropagation::None,NodeWarningType::Error));}
 #[test]fn from_report(){
  assert_eq!(NodeWarning::from_report(2,"boom").warning_type,NodeWarningType::Error);
  assert_eq!(NodeWarning::default().warning_type,NodeWarningType::Error);}
}
