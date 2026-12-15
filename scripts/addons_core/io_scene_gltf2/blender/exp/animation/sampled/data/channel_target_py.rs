//! KHR_animation_pointer channel target for sampled data.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/data/channel_target.py";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: bpy ID resolution omitted; pointer target construction implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct PointerTarget { pub path: String, pub extensions: String,
    pub node: Option<String>, pub extras: Option<String> }
pub fn bone_data_path(bone:&str, channel:&str) -> String {
    format!("pose.bones[\"{bone}\"].{channel}") }
/// In ACTIONS/ACTIVE_ACTIONS modes the registered pointer path is used
/// verbatim; otherwise the channel itself is the path tail.
pub fn gather_path(registered:Option<&str>, channel:&str, animation_mode:&str) -> String {
    if matches!(animation_mode,"ACTIONS"|"ACTIVE_ACTIONS") {
        if let Some(p)=registered { return p.to_string(); }
    }
    channel.to_string()
}
pub fn gather_data_sampled_channel_target(registered:Option<&str>, channel:&str,
        animation_mode:&str, node:Option<&str>) -> PointerTarget {
    PointerTarget{ path:gather_path(registered,channel,animation_mode),
        extensions:"KHR_animation_pointer".into(),
        node:node.map(|s|s.to_string()), extras:None } }
pub fn gather_extensions() -> &'static str { "KHR_animation_pointer" }
pub fn gather_extras(enabled:bool, extras:Option<String>) -> Option<String> {
    if enabled {extras} else {None} }
pub fn gather_node(node:Option<&str>) -> Option<String> { node.map(|s|s.to_string()) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn pointer_path() {
        assert_eq!(gather_path(Some("/materials/0/emissiveFactor"),"x","ACTIONS"),
                   "/materials/0/emissiveFactor");
        assert_eq!(bone_data_path("Arm","location"),"pose.bones[\"Arm\"].location");
    } }

