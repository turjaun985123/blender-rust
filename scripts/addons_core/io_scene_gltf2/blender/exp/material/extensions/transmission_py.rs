//! KHR_materials_transmission export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/transmission.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_transmission";
pub const SOCKET:&str="Transmission Weight";
pub const POINTER_PATH:&str="/materials/XXX/extensions/KHR_materials_transmission/transmissionFactor";
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Transmission{pub factor:Option<f64>,pub texture:bool}
/// Texture without factor implies 1; zero factor drops the extension.
pub fn export_transmission(factor:Option<f64>,texture:bool)->Option<Transmission>{
    let f=factor.unwrap_or(0.0);
    if f==0.0&&!texture{return None;}
    Some(Transmission{factor:if f!=0.0{Some(f)}else{Some(1.0)},texture})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn factor(){assert!(export_transmission(Some(0.0),false).is_none());
  assert_eq!(export_transmission(None,true).unwrap().factor,Some(1.0));}}

