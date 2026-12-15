//! Selecting animated bone channels for sampled export.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/armature/channels.py";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: bpy/vtree traversal, KHR_animation_pointer registration and hooks omitted; channel selection implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInfo { pub channel: String, pub animated: bool,
    pub interpolation: String, pub is_pointer: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct GatheredChannel { pub channel: String, pub path: String,
    pub sampler_index: usize, pub pointer_path: Option<String> }
pub const CHANNELS: &[&str] = &["location", "rotation_quaternion", "scale"];
pub const PATH_MAP: &[(&str,&str)] = &[("location","translation"), ("rotation_quaternion","rotation"), ("scale","scale")];
pub fn path_for(channel: &str) -> Option<&'static str> {
    PATH_MAP.iter().find(|(a,_)| *a==channel).map(|(_,b)| *b)
}
/// Keep only animated channels (in canonical TRS/weights order),
/// assigning sampler indices sequentially. Pointer channels are kept
/// only when KHR_animation_pointer export is enabled.
pub fn gather_sampled_channels(infos: &[ChannelInfo], export_pointer: bool,
        node_index: usize) -> Vec<GatheredChannel> {
    let mut out = Vec::new();
    for name in CHANNELS {
        for info in infos.iter().filter(|i| &i.channel==name) {
            if !info.animated { continue; }
            if info.is_pointer && !export_pointer { continue; }
            let path = match path_for(name) { Some(p)=>p, None=>continue };
            out.push(GatheredChannel { channel: name.to_string(), path: path.into(),
                sampler_index: out.len(),
                pointer_path: if info.is_pointer {
                    Some(format!("/nodes/{node_index}/{path}")) } else { None } });
        }
    }
    out
}
pub fn gather_sampled_channel(info: &ChannelInfo, sampler_index: usize)
        -> Option<GatheredChannel> {
    if !info.animated { return None; }
    Some(GatheredChannel { channel: info.channel.clone(),
        path: path_for(&info.channel)?.into(), sampler_index, pointer_path: None })
}
pub fn gather_target(channel: &str) -> Option<&'static str> { path_for(channel) }
pub fn gather_sampler(channel: &str, animated: bool) -> Option<usize> {
    if animated && path_for(channel).is_some() { Some(0) } else { None }
}
/// Interpolation fallback: a non-animated channel still needs a sampler
/// shape when its node channel is animated by another action.
pub fn effective_interpolation(info: &ChannelInfo, fallback: &str) -> String {
    if info.animated { info.interpolation.clone() } else { fallback.into() }
}
/// Armature-object channel: the armature object's own TRS channels are
/// gathered alongside bones unless the armature object is removed.
pub fn gather_armature_object_channel(armature_object_remove:bool,
        infos:&[ChannelInfo], node_index:usize) -> Vec<GatheredChannel> {
    if armature_object_remove { return Vec::new(); }
    gather_sampled_channels(infos,true,node_index) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn only_animated_in_order() {
        let infos = vec![ChannelInfo{channel:CHANNELS[CHANNELS.len()-1].into(),animated:true,interpolation:"LINEAR".into(),is_pointer:false}];
        let g = gather_sampled_channels(&infos,false,0);
        assert_eq!(g.len(),1); assert_eq!(g[0].sampler_index,0);
    } }

