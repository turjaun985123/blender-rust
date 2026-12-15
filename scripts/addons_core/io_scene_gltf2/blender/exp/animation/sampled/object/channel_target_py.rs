//! Animation channel target for sampled object channels.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/object/channel_target.py";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelTarget { pub node: Option<String>, pub path: String,
    pub extensions: Option<String>, pub extras: Option<String> }
pub const PATH_MAP: &[(&str,&str)] = &[("location","translation"), ("rotation_quaternion","rotation"), ("scale","scale")];
pub const HOOK: &str = "gather_animation_object_sampled_channel_target_hook";
pub fn gather_path(channel: &str) -> Option<&'static str> {
    PATH_MAP.iter().find(|(a,_)| *a==channel).map(|(_,b)| *b)
}
pub fn gather_channel_target(node: Option<&str>, channel: &str,
        extras_enabled: bool, extras: Option<String>) -> Option<ChannelTarget> {
    Some(ChannelTarget { node: node.map(|s| s.to_string()),
        path: gather_path(channel)?.to_string(),
        extensions: None,
        extras: if extras_enabled { extras } else { None } })
}
pub fn gather_extensions() -> Option<String> { None }
pub fn gather_extras(enabled: bool, extras: Option<String>) -> Option<String> {
    if enabled { extras } else { None }
}
pub fn gather_node(node: Option<&str>) -> Option<String> { node.map(|s| s.to_string()) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn paths() { for (a,b) in PATH_MAP { assert_eq!(gather_path(a), Some(*b)); }
        assert_eq!(gather_path("nope"), None); } }

