//! Rust port of `exp/animation/anim_utils.py`: sampler linking, pose /
//! shape-key reset decisions, slide bookkeeping, NLA track merging, and
//! the bake-animation gating logic. Scene sampling itself lives in the
//! sampled-animation modules and is supplied by the caller.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/anim_utils.py";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written-partial: bpy pose/shape-key mutation and sampled gathering (decisions + merge logic implemented)";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Sampler {
    pub input_accessor: usize,
    pub output_accessor: usize,
    pub interpolation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub target_node: String,
    pub target_path: String,
    /// Index into `Animation::samplers` once linked; before linking the
    /// sampler travels with the channel in `pending_sampler`.
    pub sampler: usize,
    pub pending_sampler: Option<Sampler>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animation {
    pub name: String,
    pub channels: Vec<Channel>,
    pub samplers: Vec<Sampler>,
    pub extras: Option<HashMap<String, String>>,
}

/// `link_samplers`: move each channel's sampler into the animation's
/// sampler list (deduplicated), storing its index on the channel.
pub fn link_samplers(animation: &mut Animation) {
    for channel in animation.channels.iter_mut() {
        if let Some(sampler) = channel.pending_sampler.take() {
            channel.sampler = match animation.samplers.iter().position(|s| *s == sampler) {
                Some(idx) => idx,
                None => {
                    animation.samplers.push(sampler);
                    animation.samplers.len() - 1
                }
            };
        }
    }
}

/// `reset_bone_matrix` decision: only armatures, only when enabled.
/// (The mutation clears the action and resets pose-bone matrix_basis.)
pub fn should_reset_bone_matrix(reset_pose_bones: bool, object_type: &str) -> bool {
    reset_pose_bones && object_type == "ARMATURE"
}

/// `reset_sk_data` decision: mesh with shape keys, reset enabled, and at
/// least two KEY tracks/actions (single-track exports keep values).
pub fn should_reset_sk_data(
    reset_sk_data: bool,
    object_type: &str,
    key_track_or_action_count: usize,
) -> bool {
    reset_sk_data && object_type == "MESH" && key_track_or_action_count > 1
}

pub type SlideData = HashMap<String, HashMap<String, i64>>;

/// `add_slide_data`: record the slide start frame, and mirror it onto
/// shape-key driver objects under `"<armature>_<key>"`.
pub fn add_slide_data(
    slide: &mut SlideData,
    start_frame: i64,
    uuid: &str,
    key: &str,
    driver_object_uuids: &[String],
    add_drivers: bool,
) {
    slide.entry(uuid.to_string()).or_default().insert(key.to_string(), start_frame);
    if add_drivers {
        for obj in driver_object_uuids {
            slide
                .entry(obj.clone())
                .or_default()
                .insert(format!("{uuid}_{key}"), start_frame);
        }
    }
}

/// `merge_tracks_perform`: merge animations sharing a track name into the
/// first one. Channels already animated (same node+path) are skipped
/// with a warning; sampler indices are offset; extras merge (later
/// wins); single-animation tracks just rename the animation.
pub fn merge_tracks_perform(
    merged_tracks: &[(String, Vec<usize>)],
    mut animations: Vec<Animation>,
    warnings: &mut Vec<String>,
) -> Vec<Animation> {
    let mut to_delete: Vec<usize> = Vec::new();
    for (track_name, indices) in merged_tracks {
        if indices.len() < 2 {
            if let Some(&idx) = indices.first() {
                animations[idx].name = track_name.clone();
            }
            continue;
        }
        let base_idx = indices[0];
        animations[base_idx].name = track_name.clone();
        let mut already_animated: Vec<(String, String)> = animations[base_idx]
            .channels
            .iter()
            .map(|c| (c.target_node.clone(), c.target_path.clone()))
            .collect();
        for &anim_idx in &indices[1..] {
            to_delete.push(anim_idx);
            let other = animations[anim_idx].clone();
            if let Some(extras) = &other.extras {
                let base_extras = animations[base_idx].extras.get_or_insert_with(HashMap::new);
                for (k, v) in extras {
                    base_extras.insert(k.clone(), v.clone());
                }
            }
            let offset_sampler = animations[base_idx].samplers.len();
            animations[base_idx].samplers.extend(other.samplers.iter().cloned());
            for channel in &other.channels {
                let key = (channel.target_node.clone(), channel.target_path.clone());
                if already_animated.contains(&key) {
                    warnings.push(format!(
                        "Some strips have same channel animation ({}), on node {} !",
                        channel.target_path, channel.target_node
                    ));
                    continue;
                }
                let mut merged = channel.clone();
                merged.sampler += offset_sampler;
                animations[base_idx].channels.push(merged);
                already_animated.push(key);
            }
        }
    }
    if to_delete.is_empty() {
        animations
    } else {
        animations
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !to_delete.contains(i))
            .map(|(_, a)| a)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BakeSettings {
    pub bake_animation: bool,
    pub nla_tracks_mode: bool,
    pub force_sampling: bool,
    pub morph_anim: bool,
    pub has_actions: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakePlan {
    None,
    /// Sample object TRS (non-armature, unskinned).
    ObjectTrs,
    /// Sample armature bones.
    Armature,
}

/// TRS bake gating from `bake_animation`, including the original's
/// operator-precedence quirk in the armature branch
/// (`A and B and type == ARMATURE and mode is None or mode == OBJECT`,
/// where the final `or` escapes the preceding `and`s).
pub fn bake_plan(
    settings: &BakeSettings,
    object_type: Option<&str>,
    is_skinned: bool,
    mode: Option<&str>,
) -> BakePlan {
    if !settings.has_actions {
        return BakePlan::None;
    }
    let bake_enabled = settings.bake_animation || settings.nla_tracks_mode;
    if bake_enabled
        && object_type.is_some()
        && object_type != Some("ARMATURE")
        && settings.force_sampling
    {
        if !is_skinned && (mode.is_none() || mode == Some("OBJECT")) {
            return BakePlan::ObjectTrs;
        }
        return BakePlan::None;
    }
    // Armature branch, precedence quirk preserved.
    if (bake_enabled && object_type.is_some() && object_type == Some("ARMATURE") && mode.is_none())
        || mode == Some("OBJECT")
    {
        if object_type == Some("ARMATURE") {
            return BakePlan::Armature;
        }
    }
    BakePlan::None
}

/// Shape-key bake gating: morph animation on, mesh with shape keys, not
/// driver-driven by a parent armature, and not in OBJECT-only mode.
pub fn should_bake_shape_keys(
    settings: &BakeSettings,
    object_type: Option<&str>,
    has_shape_keys: bool,
    parent_is_armature: bool,
    driven_by_parent: bool,
    mode: Option<&str>,
) -> bool {
    if !(settings.bake_animation || settings.nla_tracks_mode) {
        return false;
    }
    if !settings.morph_anim || object_type != Some("MESH") || !has_shape_keys {
        return false;
    }
    if mode == Some("OBJECT") {
        return false;
    }
    !(parent_is_armature && driven_by_parent)
}

/// `bake_data_animation` gating: bake/NLA mode with actions present and
/// at least one animation-pointer path recorded for the element.
pub fn should_bake_data_animation(
    settings: &BakeSettings,
    pointer_path_count: usize,
) -> bool {
    settings.has_actions
        && (settings.bake_animation || settings.nla_tracks_mode)
        && pointer_path_count > 0
}

/// Assemble a baked animation from sampled channels, linking samplers;
/// `None` when there are no channels.
pub fn finish_baked_animation(name: String, channels: Vec<Channel>) -> Option<Animation> {
    if channels.is_empty() {
        return None;
    }
    let mut animation = Animation { name, channels, samplers: Vec::new(), extras: None };
    link_samplers(&mut animation);
    Some(animation)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn anim(name: &str, node: &str, path: &str) -> Animation {
        Animation {
            name: name.into(),
            channels: vec![Channel {
                target_node: node.into(),
                target_path: path.into(),
                sampler: 0,
                pending_sampler: Some(Sampler {
                    input_accessor: 0,
                    output_accessor: 1,
                    interpolation: "LINEAR".into(),
                }),
            }],
            samplers: Vec::new(),
            extras: None,
        }
    }
    #[test]
    fn link_dedupes_samplers() {
        let mut a = anim("A", "n", "translation");
        a.channels.push(a.channels[0].clone());
        link_samplers(&mut a);
        assert_eq!(a.samplers.len(), 1);
        assert_eq!(a.channels[1].sampler, 0);
    }
    #[test]
    fn merge_tracks() {
        let mut a = anim("a", "n1", "translation");
        link_samplers(&mut a);
        let mut b = anim("b", "n1", "rotation");
        link_samplers(&mut b);
        let mut warnings = Vec::new();
        let merged = merge_tracks_perform(
            &[("Track".into(), vec![0, 1])],
            vec![a, b],
            &mut warnings,
        );
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].name, "Track");
        assert_eq!(merged[0].channels.len(), 2);
        assert_eq!(merged[0].channels[1].sampler, 1);
        assert!(warnings.is_empty());
    }
    #[test]
    fn bake_gating() {
        let settings = BakeSettings {
            bake_animation: true,
            force_sampling: true,
            has_actions: true,
            ..Default::default()
        };
        assert_eq!(bake_plan(&settings, Some("MESH"), false, None), BakePlan::ObjectTrs);
        assert_eq!(bake_plan(&settings, Some("MESH"), true, None), BakePlan::None);
        assert_eq!(bake_plan(&settings, Some("ARMATURE"), false, None), BakePlan::Armature);
    }
}
