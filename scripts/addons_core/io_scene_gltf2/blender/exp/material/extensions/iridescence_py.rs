//! KHR_materials_iridescence export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/extensions/iridescence.py";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: bpy Principled-BSDF socket/node-tree search and texture gathering omitted; factor/default logic implemented";

pub const EXTENSION:&str="KHR_materials_iridescence";
pub const GLTF_IRIDESCENCE_IOR:f64=1.3;
pub const SOCKETS:&[&str]=&["Thin Film Thickness","Thin Film IOR",
    "Iridescence Factor","Iridescence Thickness Minimum"];
pub const POINTER_PATHS:&[(&str,&str)]=&[
 ("factor","/materials/XXX/extensions/KHR_materials_iridescence/iridescenceFactor"),
 ("ior","/materials/XXX/extensions/KHR_materials_iridescence/iridescenceIor"),
 ("thickness_max","/materials/XXX/extensions/KHR_materials_iridescence/iridescenceThicknessMaximum"),
 ("thickness_min","/materials/XXX/extensions/KHR_materials_iridescence/iridescenceThicknessMinimum")];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Iridescence{pub factor:Option<f64>,pub ior:Option<f64>,
    pub thickness_min:Option<f64>,pub thickness_max:Option<f64>,
    pub texture:bool,pub thickness_texture:bool}
/// Defaults omitted: ior 1.3, thickness 100..400 nm; factor 0 with no
/// texture drops the extension.
pub fn export_iridescence(factor:Option<f64>,ior:Option<f64>,
        thickness_min:Option<f64>,thickness_max:Option<f64>,
        texture:bool,thickness_texture:bool)->Option<Iridescence>{
    let f=factor.unwrap_or(0.0);
    if f==0.0&&!texture{return None;}
    Some(Iridescence{
        factor:if f!=0.0{Some(f)}else{None},
        ior:ior.filter(|v|(v-GLTF_IRIDESCENCE_IOR).abs()>0.0001),
        thickness_min:thickness_min.filter(|v|(v-100.0).abs()>0.0001),
        thickness_max:thickness_max.filter(|v|(v-400.0).abs()>0.0001),
        texture,thickness_texture})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults_omitted(){
  let i=export_iridescence(Some(0.5),Some(1.3),Some(100.0),Some(400.0),false,false).unwrap();
  assert_eq!(i.ior,None);assert_eq!(i.thickness_max,None);
  assert!(export_iridescence(Some(0.0),None,None,None,false,false).is_none());}}

