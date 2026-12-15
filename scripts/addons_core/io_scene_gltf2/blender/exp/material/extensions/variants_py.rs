//! KHR_materials_variants gather.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/variants.py";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

#[derive(Debug,Clone,PartialEq)]
pub struct Variant{pub name:String}
/// Variant by index from the scene's variant name list.
pub fn gather_variant(variant_idx:usize,variant_names:&[String])->Option<Variant>{
    variant_names.get(variant_idx).map(|n|Variant{name:n.clone()})}
pub fn gather_all_variants(variant_names:&[String])->Vec<Variant>{
    variant_names.iter().map(|n|Variant{name:n.clone()}).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn by_index(){
  let names=vec!["Red".to_string(),"Blue".to_string()];
  assert_eq!(gather_variant(1,&names).unwrap().name,"Blue");
  assert!(gather_variant(2,&names).is_none());}}

