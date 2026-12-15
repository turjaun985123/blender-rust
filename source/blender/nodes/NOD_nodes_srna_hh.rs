//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_nodes_srna.hh`.
//!
//! Generated tree SRNA holder modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_nodes_srna.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 41;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: runtime RNA generation modelled as data; no RNA runtime";

/// One generated RNA property (name + type tag).
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GeneratedProperty{pub identifier:String,pub type_name:String}
/// Holder for SRNA generated at runtime for a node tree. In the
/// original this owns a runtime BlenderRNA freed on destruction;
/// here it is plain owned data.
#[derive(Clone,Debug,Default)]
pub struct GeneratedTreeSrnaData{
 pub properties_struct_name:Option<String>,
 pub properties:Vec<GeneratedProperty>,
}
impl GeneratedTreeSrnaData{
 pub fn new(struct_name:&str)->Self{Self{
  properties_struct_name:Some(struct_name.to_string()),properties:Vec::new()}}
 pub fn add_property(&mut self,identifier:&str,type_name:&str){
  self.properties.push(GeneratedProperty{
   identifier:identifier.to_string(),type_name:type_name.to_string()});}
 pub fn property(&self,identifier:&str)->Option<&GeneratedProperty>{
  self.properties.iter().find(|p|p.identifier==identifier)}
 pub fn is_generated(&self)->bool{self.properties_struct_name.is_some()}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn generated_properties(){
  let mut d=GeneratedTreeSrnaData::new("GroupProperties");
  d.add_property("factor","FloatProperty");
  assert!(d.is_generated());
  assert_eq!(d.property("factor").unwrap().type_name,"FloatProperty");
  assert!(d.property("missing").is_none());}
 #[test]fn empty_default(){assert!(!GeneratedTreeSrnaData::default().is_generated());}
}
