//! KHR_materials_ior export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/ior.py";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

pub const EXTENSION:&str="KHR_materials_ior";
pub const GLTF_IOR:f64=1.5;
pub const SOCKET:&str="IOR";
pub const POINTER_PATH:&str="/materials/XXX/extensions/KHR_materials_ior/ior";
pub const NEEDS_IOR:&[&str]=&["KHR_materials_specular","KHR_materials_transmission",
    "KHR_materials_volume"];
/// Exported (even at the 1.5 default, as an empty extension) only when
/// specular/transmission/volume is present and the socket is unlinked;
/// the value itself is omitted at the default.
pub fn export_ior(ior:Option<f64>,linked:bool,extensions:&[&str])->Option<Option<f64>>{
    if linked{return None;}
    if !extensions.iter().any(|e|NEEDS_IOR.contains(e)){return None;}
    let v=ior?;
    Some(if (v-GLTF_IOR).abs()<1e-9{None}else{Some(v)})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gating(){assert_eq!(export_ior(Some(1.5),false,&["KHR_materials_volume"]),Some(None));
  assert_eq!(export_ior(Some(1.4),false,&["KHR_materials_volume"]),Some(Some(1.4)));
  assert_eq!(export_ior(Some(1.4),false,&[]),None);}}

