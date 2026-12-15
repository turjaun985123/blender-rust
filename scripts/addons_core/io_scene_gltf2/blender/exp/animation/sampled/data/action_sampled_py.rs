//! Gathering sampled actions for data blocks (mesh, material, light, camera).
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/data/action_sampled.py";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: bpy material/mesh/light/camera ID and cache lookup omitted; dispatch implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataKind { Mesh, Material, Light, Camera, NodeTree }
#[derive(Debug, Clone, PartialEq)]
pub struct DataAnimation { pub name: String, pub kind: DataKind,
    pub channels: Vec<(String,String)>, pub log: Vec<String> }
pub fn kind_of(main_type: &str, type_data: &str) -> Option<DataKind> {
    match (main_type, type_data) {
        ("MESH",_) => Some(DataKind::Mesh),
        ("MATERIAL",_) => Some(DataKind::Material),
        (_,"lights") => Some(DataKind::Light),
        (_,"cameras") => Some(DataKind::Camera),
        (_,"materials") => Some(DataKind::Material),
        (_,"meshes") => Some(DataKind::Mesh),
        _ => None,
    }
}
pub fn gather_action_mesh_sampled(name:&str, channels:Vec<(String,String)>) -> DataAnimation {
    DataAnimation{name:name.into(),kind:DataKind::Mesh,channels,log:vec![]} }
pub fn gather_action_material_sampled(name:&str, channels:Vec<(String,String)>,
        material_identifiers:&[String]) -> Option<DataAnimation> {
    if material_identifiers.is_empty() { return None; }
    Some(DataAnimation{name:name.into(),kind:DataKind::Material,channels,log:vec![]}) }
pub fn gather_action_data_sampled(main_type:&str,type_data:&str,name:&str,
        channels:Vec<(String,String)>) -> Option<DataAnimation> {
    // Lights and cameras route through the generic data path.
    Some(DataAnimation{name:name.into(),kind:kind_of(main_type,type_data)?,channels,log:vec![]}) }
/// Channels are kept only for paths present in the pointer registry
/// (or all channels in non-pointer modes).
pub fn gather_channels(paths:&[String], registered:&[String], pointer_mode:bool) -> Vec<String> {
    paths.iter().filter(|p| !pointer_mode || registered.contains(p)).cloned().collect() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn kinds() { assert_eq!(kind_of("OBJECT","lights"),Some(DataKind::Light));
        assert_eq!(kind_of("X","y"),None); } }

