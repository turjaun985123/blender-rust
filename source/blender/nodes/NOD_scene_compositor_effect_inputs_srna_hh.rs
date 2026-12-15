//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_scene_compositor_effect_inputs_srna.hh`.
//!
//! Scene compositor effect inputs SRNA modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_scene_compositor_effect_inputs_srna.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: runtime RNA generation modelled as data; no RNA runtime";

/// One effect input exposed as a generated property.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EffectInputProperty{pub identifier:String,pub socket_type:String}
/// Generated SRNA data for a scene compositor effect tree.
#[derive(Clone,Debug,Default)]
pub struct SceneCompositorEffectInputsSrna{
 pub tree_name:String,pub properties:Vec<EffectInputProperty>}
/// Build the generated data from the tree's group inputs.
pub fn create_scene_compositor_effect_inputs_srna(
 tree_name:&str,group_inputs:&[(&str,&str)])->SceneCompositorEffectInputsSrna{
 SceneCompositorEffectInputsSrna{tree_name:tree_name.to_string(),
  properties:group_inputs.iter().map(|(id,ty)|EffectInputProperty{
   identifier:id.to_string(),socket_type:ty.to_string()}).collect()}}
impl SceneCompositorEffectInputsSrna{
 pub fn property(&self,identifier:&str)->Option<&EffectInputProperty>{
  self.properties.iter().find(|p|p.identifier==identifier)}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn properties_from_group_inputs(){
  let d=create_scene_compositor_effect_inputs_srna("Effect",
   &[("factor","NodeSocketFloat"),("image","NodeSocketColor")]);
  assert_eq!(d.properties.len(),2);
  assert_eq!(d.property("image").unwrap().socket_type,"NodeSocketColor");}
 #[test]fn empty_tree(){
  let d=create_scene_compositor_effect_inputs_srna("Effect",&[]);
  assert!(d.properties.is_empty());}
}
