//! Gathering one sampled object action into an animation.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/object/action_sampled.py";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: bpy action/slot/cache lookup and user-extension hooks omitted; channel assembly implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct SampledChannel { pub target_node: String, pub path: String, pub sampler: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct SampledAnimation { pub name: String, pub channels: Vec<SampledChannel>,
    pub samplers: usize, pub log: Vec<String> }
pub const CHANNELS: &[&str] = &["location", "rotation_quaternion", "scale"];
/// Assemble an animation from per-channel sampler results. A channel
/// whose gather failed is logged and skipped, never aborting the action;
/// extra (non-active) actions are dropped unless export-extra is on.
pub fn gather_action_sampled(action_name: &str, is_active: bool, export_extra: bool,
        gathered: Vec<Result<(String,String), String>>) -> Option<SampledAnimation> {
    if !is_active && !export_extra { return None; }
    let mut channels = Vec::new(); let mut log = Vec::new();
    for (i, g) in gathered.into_iter().enumerate() {
        match g {
            Ok((node, path)) => channels.push(SampledChannel {
                target_node: node, path, sampler: channels.len() }),
            Err(e) => log.push(format!(
                "Animation channels on action '{action_name}' could not be exported. Cause: {e} (channel {i})")),
        }
    }
    if channels.is_empty() && !log.is_empty() { return Some(SampledAnimation{
        name: action_name.into(), channels, samplers: 0, log }); }
    let n = channels.len();
    Some(SampledAnimation { name: action_name.into(), channels, samplers: n, log })
}
pub fn gather_channels(channel_names: &[&str]) -> Vec<&'static str> {
    CHANNELS.iter().copied().filter(|c| channel_names.contains(c)).collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn extra_action_gated() {
        assert!(gather_action_sampled("Walk", false, false, vec![]).is_none());
        let a = gather_action_sampled("Walk", true, false,
            vec![Ok(("n".into(),"translation".into())), Err("boom".into())]).unwrap();
        assert_eq!(a.channels.len(),1); assert_eq!(a.log.len(),1);
    } }

