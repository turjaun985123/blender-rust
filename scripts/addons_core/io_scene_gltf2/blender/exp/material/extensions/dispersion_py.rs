//! KHR_materials_dispersion export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/dispersion.py";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

pub const EXTENSION:&str="KHR_materials_dispersion";
pub const SOCKET:&str="Dispersion";
pub const POINTER_PATH:&str="/materials/XXX/extensions/KHR_materials_dispersion/dispersion";
/// Dispersion requires KHR_materials_volume and a non-zero value.
pub fn export_dispersion(dispersion:Option<f64>,has_volume:bool)->Option<f64>{
    if !has_volume{return None;}
    dispersion.filter(|d|*d!=0.0)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gated(){assert_eq!(export_dispersion(Some(0.5),true),Some(0.5));
  assert_eq!(export_dispersion(Some(0.5),false),None);
  assert_eq!(export_dispersion(Some(0.0),true),None);}}

