//! Selecting sampled data channels (material/light/camera properties).
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/data/channels.py";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written-partial: bpy/node-tree traversal and pointer registry mutation omitted; channel selection implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct DataChannelInfo { pub channel:String, pub path:String, pub animated:bool,
    pub interpolation:String, pub additional:bool }
#[derive(Debug, Clone, PartialEq)]
pub struct GatheredDataChannel { pub channel:String, pub pointer_path:String,
    pub sampler_index:usize }
pub const EXAMPLE_POINTERS: &[&str] = &[
    "/materials/XXX/pbrMetallicRoughness/baseColorFactor",
    "/materials/XXX/emissiveFactor",
    "/extensions/KHR_lights_punctual/lights/XXX/intensity",
    "/cameras/XXX/perspective/yfov"];
pub fn is_node_tree_channel(channel:&str) -> bool { channel.starts_with("node_tree.") }
/// Animated channels only; in NLA_TRACKS/SCENE modes every registered
/// path is considered, in action modes only the action's own paths.
pub fn gather_data_sampled_channels(infos:&[DataChannelInfo], animation_mode:&str,
        export_pointer:bool) -> Vec<GatheredDataChannel> {
    if !export_pointer { return Vec::new(); }
    let mut out=Vec::new();
    for info in infos {
        if !info.animated && !matches!(animation_mode,"NLA_TRACKS"|"SCENE") { continue; }
        if info.path.is_empty() { continue; }
        out.push(GatheredDataChannel{channel:info.channel.clone(),
            pointer_path:info.path.clone(),sampler_index:out.len()});
    }
    out
}
pub fn gather_sampled_data_channel(info:&DataChannelInfo, sampler_index:usize)
        -> Option<GatheredDataChannel> {
    if !info.animated { return None; }
    Some(GatheredDataChannel{channel:info.channel.clone(),
        pointer_path:info.path.clone(),sampler_index}) }
pub fn gather_target(info:&DataChannelInfo) -> &str { &info.path }
pub fn gather_sampler(info:&DataChannelInfo) -> Option<usize> {
    if info.animated {Some(0)} else {None} }
pub fn effective_interpolation(info:&DataChannelInfo, fallback:&str) -> String {
    if info.animated {info.interpolation.clone()} else {fallback.into()} }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn pointer_required() {
        let i=vec![DataChannelInfo{channel:"c".into(),path:"/materials/0/emissiveFactor".into(),
            animated:true,interpolation:"LINEAR".into(),additional:false}];
        assert!(gather_data_sampled_channels(&i,"ACTIONS",false).is_empty());
        assert_eq!(gather_data_sampled_channels(&i,"ACTIONS",true).len(),1);
    } }

