//! Rust port of `exp/animation/fcurves/channels.py`: grouping an
//! action's fcurves into exportable channels (object/bone/shape-key,
//! material node-tree, light/camera data), extras/additional channel
//! separation, duplicate-target and `needs_baking` sampling decisions.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/fcurves/channels.py";
pub const ORIGINAL_LINES: u32 = 848;
pub const STATUS: &str = "written-partial: bpy fcurve/vtree objects and sampler gathering (modelled as data + callback)";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f64,
    pub value: f64,
    pub interpolation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub data_path: String,
    pub array_index: usize,
    pub keyframes: Vec<Keyframe>,
}

/// Shape-key block summary for skip checks.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub mute: bool,
    pub relative_key_name: String,
}

fn skip_sk(key_blocks: &[KeyBlock], name: &str) -> bool {
    match key_blocks.iter().find(|k| k.name == name) {
        Some(k) => {
            k.name == k.relative_key_name
                || k.mute
                || key_blocks.first().map(|f| f.name == k.name).unwrap_or(false)
        }
        None => true,
    }
}

pub fn get_target_property_name(data_path: &str) -> Option<&str> {
    if data_path.ends_with(']') {
        None
    } else {
        Some(data_path.rsplit('.').next().unwrap_or(data_path))
    }
}

pub fn get_target_object_path(data_path: &str) -> &str {
    if data_path.ends_with(']') {
        return match data_path.rfind('[') {
            Some(idx) => &data_path[..idx],
            None => data_path,
        };
    }
    if let Some(rest) = data_path.strip_prefix("pose.bones[") {
        if let Some(end) = rest.find("\"]") {
            return &data_path[..10 + end + 2];
        }
    }
    match data_path.rfind('.') {
        Some(idx) => &data_path[..idx],
        None => "",
    }
}

fn get_target(property: &str) -> Option<&'static str> {
    Some(match property {
        "delta_location" | "location" => "translation",
        "delta_rotation_euler" | "delta_rotation_quaternion" | "rotation_axis_angle"
        | "rotation_euler" | "rotation_quaternion" => "rotation",
        "delta_scale" | "scale" => "scale",
        "value" => "weights",
        _ => return None,
    })
}

fn get_channel_from_target(target: Option<&str>) -> Option<&'static str> {
    match target {
        Some("rotation") => Some("rotation_quaternion"),
        Some("translation") => Some("location"),
        Some("scale") => Some("scale"),
        _ => None,
    }
}

fn rotation_modes(target_property: Option<&str>) -> (bool, &'static [&'static str]) {
    match target_property {
        Some("rotation_euler") | Some("delta_rotation_euler") => {
            (true, &["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"])
        }
        Some("rotation_quaternion") | Some("delta_rotation_quaternion") => (true, &["QUATERNION"]),
        Some("rotation_axis_angle") => (true, &["AXIS_ANGLE"]),
        _ => (false, &[]),
    }
}

/// Extract `Name` from `pose.bones["Name"]...` / `key_blocks["Name"]...`.
fn bracket_name(path: &str) -> Option<&str> {
    let start = path.find("[\"")? + 2;
    let end = path[start..].find("\"]")? + start;
    Some(&path[start..end])
}

/// One grouped target: channels keyed by property name. Channel groups
/// may contain `None` holes (unkeyed shape keys).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelGroup {
    pub target_type: String, // OBJECT / BONE / SK / EXTRA / NODETREE / MATERIAL / DATA
    pub elem_uuid: String,
    pub bone: Option<String>,
    pub id_type: String,
    pub properties: Vec<(String, Vec<Option<FCurve>>)>,
}

impl ChannelGroup {
    fn push(&mut self, property: &str, fcurve: FCurve) {
        match self.properties.iter_mut().find(|(p, _)| p == property) {
            Some((_, channels)) => channels.push(Some(fcurve)),
            None => self.properties.push((property.to_string(), vec![Some(fcurve)])),
        }
    }
}

/// (uuid, type, channel property, bone) needing sampled baking.
pub type ToBeSampled = (String, String, Option<String>, Option<String>);

#[derive(Clone, Debug, Default)]
pub struct ChannelGroups {
    pub targets: Vec<ChannelGroup>,
    pub to_be_sampled: Vec<ToBeSampled>,
    pub additional: Vec<ChannelGroup>,
    pub extras: Vec<ChannelGroup>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChannelSettings {
    pub extras: bool,
    pub export_anim_pointer: bool,
    pub export_extra_animations: bool,
}

/// Context about the animated object the grouping decisions read.
#[derive(Clone, Debug, Default)]
pub struct ObjectContext {
    pub uuid: String,
    pub object_type: String, // ARMATURE / MESH / ...
    pub rotation_mode: String,
    /// bone name -> rotation mode
    pub bone_rotation_modes: HashMap<String, String>,
    /// bone name -> constraint count
    pub bone_constraints: HashMap<String, usize>,
    pub key_blocks: Vec<KeyBlock>,
    /// scalar custom properties present in the exported extras
    pub extras_scalar_props: Vec<String>,
    pub bone_extras_scalar_props: HashMap<String, Vec<String>>,
}

fn group_mut<'a>(
    groups: &'a mut Vec<ChannelGroup>,
    target_type: &str,
    elem_uuid: &str,
    bone: Option<&str>,
    id_type: &str,
) -> &'a mut ChannelGroup {
    let pos = groups.iter().position(|g| {
        g.target_type == target_type && g.elem_uuid == elem_uuid && g.bone.as_deref() == bone
    });
    match pos {
        Some(i) => &mut groups[i],
        None => {
            groups.push(ChannelGroup {
                target_type: target_type.to_string(),
                elem_uuid: elem_uuid.to_string(),
                bone: bone.map(|b| b.to_string()),
                id_type: id_type.to_string(),
                properties: Vec::new(),
            });
            groups.last_mut().unwrap()
        }
    }
}

/// `needs_baking`: unsupported/mixed interpolation, unequal keyframe
/// counts or times, single keyframe, or constrained pose bone.
pub fn needs_baking(
    channels: &[Option<FCurve>],
    bone_constraint_count: Option<usize>,
    check_armature: bool,
    warnings: &mut Vec<String>,
) -> bool {
    let present: Vec<&FCurve> = channels.iter().flatten().collect();
    if present.is_empty() || present[0].keyframes.is_empty() {
        return true;
    }
    let interpolation = present[0].keyframes[0].interpolation.clone();
    if !matches!(interpolation.as_str(), "BEZIER" | "LINEAR" | "CONSTANT") {
        warnings.push(format!(
            "Baking animation because of an unsupported interpolation method: {interpolation}"
        ));
        return true;
    }
    if present
        .iter()
        .any(|c| c.keyframes.iter().any(|k| k.interpolation != interpolation))
    {
        warnings.push(
            "Baking animation because there are keyframes with different interpolation methods in one channel"
                .into(),
        );
        return true;
    }
    let counts: Vec<usize> = present.iter().map(|c| c.keyframes.len()).collect();
    if counts.iter().any(|c| *c != counts[0]) {
        warnings.push(
            "Baking animation because the number of keyframes is not equal for all channel tracks"
                .into(),
        );
        return true;
    }
    if counts[0] <= 1 {
        return true;
    }
    let times: Vec<Vec<f64>> = present
        .iter()
        .map(|c| c.keyframes.iter().map(|k| k.frame).collect())
        .collect();
    if times.iter().any(|t| *t != times[0]) {
        warnings.push(
            "Baking animation because of differently located keyframes in one channel".into(),
        );
        return true;
    }
    if check_armature && bone_constraint_count.map(|n| n != 0).unwrap_or(false) {
        warnings.push(
            "Baking animation because of unsupported constraints acting on the bone".into(),
        );
        return true;
    }
    false
}

/// Sort shape-key channels by exported key index, with `None` holes.
pub fn channel_group_sorted(
    channels: &[Option<FCurve>],
    key_blocks: &[KeyBlock],
) -> Vec<Option<FCurve>> {
    let exported: Vec<&str> = key_blocks
        .iter()
        .filter(|k| !skip_sk(key_blocks, &k.name))
        .map(|k| k.name.as_str())
        .collect();
    let mut sorted: Vec<Option<FCurve>> = vec![None; exported.len()];
    for channel in channels.iter().flatten() {
        if let Some(name) = bracket_name(&channel.data_path) {
            if let Some(idx) = exported.iter().position(|n| *n == name) {
                sorted[idx] = Some(channel.clone());
            }
        }
    }
    if sorted.iter().all(|c| c.is_none()) {
        // All channels in error: keep original (armature action on mesh).
        return channels.to_vec();
    }
    sorted
}

/// `get_channel_groups` for an object action slot.
pub fn get_channel_groups(
    ctx: &ObjectContext,
    slot_target_id_type: &str,
    fcurves: &[FCurve],
    settings: &ChannelSettings,
    no_sample_option: bool,
) -> ChannelGroups {
    let mut out = ChannelGroups::default();
    let mut multiple_rotation: Vec<String> = Vec::new();
    for fcurve in fcurves {
        if fcurve.keyframes.is_empty() {
            continue;
        }
        let target_property = get_target_property_name(&fcurve.data_path);
        let object_path = get_target_object_path(&fcurve.data_path);
        let mut bone: Option<String> = None;
        let target_type: &str;
        if object_path.is_empty() {
            target_type = if fcurve.data_path.starts_with('[') { "EXTRA" } else { "OBJECT" };
        } else if ctx.object_type == "MESH" && object_path.starts_with("key_blocks") {
            match bracket_name(object_path) {
                Some(name) if !skip_sk(&ctx.key_blocks, name) => target_type = "SK",
                _ => continue,
            }
        } else if ctx.object_type == "ARMATURE" && fcurve.data_path.starts_with("pose.bones[") {
            bone = bracket_name(&fcurve.data_path).map(|n| n.to_string());
            target_type = match target_property {
                Some(prop) if get_target(prop).is_some() => "BONE",
                _ => "EXTRA",
            };
        } else {
            target_type = "EXTRA";
        }

        // Rotation-mode mismatch: keep only the current mode's channels.
        let (is_rotation, modes) = rotation_modes(target_property);
        if is_rotation {
            let current_mode = match &bone {
                Some(b) => ctx.bone_rotation_modes.get(b).cloned().unwrap_or_default(),
                None => ctx.rotation_mode.clone(),
            };
            if !modes.contains(&current_mode.as_str()) {
                let label = bone.clone().unwrap_or_else(|| ctx.uuid.clone());
                if !multiple_rotation.contains(&label) {
                    multiple_rotation.push(label);
                }
                continue;
            }
        }

        if target_type == "EXTRA" {
            if settings.extras && settings.export_anim_pointer {
                if fcurve.data_path.starts_with("[\"") && fcurve.data_path.ends_with("\"]") {
                    let prop = &fcurve.data_path[2..fcurve.data_path.len() - 2];
                    if ctx.extras_scalar_props.iter().any(|p| p == prop) {
                        group_mut(&mut out.extras, "EXTRA", &ctx.uuid, None, slot_target_id_type)
                            .push(&fcurve.data_path, fcurve.clone());
                    }
                    continue;
                }
                if object_path.contains("pose.bones[")
                    && fcurve.data_path.contains("][")
                    && fcurve.data_path.ends_with("\"]")
                {
                    if let (Some(bone_name), Some(prop)) = (
                        bracket_name(&fcurve.data_path),
                        fcurve.data_path.rsplit("[\"").next().and_then(|s| s.strip_suffix("\"]")),
                    ) {
                        let scalar = ctx
                            .bone_extras_scalar_props
                            .get(bone_name)
                            .map(|props| props.iter().any(|p| p == prop))
                            .unwrap_or(false);
                        if scalar {
                            group_mut(
                                &mut out.extras,
                                "EXTRA",
                                &ctx.uuid,
                                Some(bone_name),
                                slot_target_id_type,
                            )
                            .push(&fcurve.data_path, fcurve.clone());
                        }
                    }
                    continue;
                }
                continue;
            }
            let property = match target_property {
                Some(prop) if prop.starts_with("pose.bones[") => prop.to_string(),
                _ => fcurve.data_path.clone(),
            };
            group_mut(&mut out.additional, "EXTRA", &ctx.uuid, bone.as_deref(), slot_target_id_type)
                .push(&property, fcurve.clone());
            continue;
        }

        let property = target_property.unwrap_or(&fcurve.data_path).to_string();
        group_mut(&mut out.targets, target_type, &ctx.uuid, bone.as_deref(), slot_target_id_type)
            .push(&property, fcurve.clone());
    }
    for label in multiple_rotation {
        out.warnings.push(format!("Multiple rotation mode detected for {label}"));
    }

    // Duplicate glTF targets (e.g. location + delta_location) and
    // needs-baking groups move to the sampled list.
    for group in out.targets.iter_mut() {
        let targets: Vec<Option<&str>> =
            group.properties.iter().map(|(p, _)| get_target(p)).collect();
        let mut kept: Vec<(String, Vec<Option<FCurve>>)> = Vec::new();
        for (i, (prop, channels)) in group.properties.drain(..).enumerate() {
            let duplicated = targets.iter().filter(|t| **t == targets[i]).count() > 1;
            if duplicated {
                out.to_be_sampled.push((
                    ctx.uuid.clone(),
                    group.target_type.clone(),
                    get_channel_from_target(targets[i]).map(|s| s.to_string()),
                    None,
                ));
            } else {
                kept.push((prop, channels));
            }
        }
        group.properties = kept;

        let mut kept = Vec::new();
        for (prop, channels) in group.properties.drain(..) {
            let constraints = group
                .bone
                .as_ref()
                .and_then(|b| ctx.bone_constraints.get(b).copied());
            if !no_sample_option
                && needs_baking(&channels, constraints, ctx.object_type == "ARMATURE", &mut out.warnings)
            {
                out.to_be_sampled.push((
                    ctx.uuid.clone(),
                    group.target_type.clone(),
                    get_channel_from_target(get_target(&prop)).map(|s| s.to_string()),
                    group.bone.clone(),
                ));
            } else {
                kept.push((prop, channels));
            }
        }
        group.properties = kept;
        if group.target_type == "SK" {
            for (_, channels) in group.properties.iter_mut() {
                *channels = channel_group_sorted(channels, &ctx.key_blocks);
            }
        }
    }
    out.to_be_sampled.sort();
    out.to_be_sampled.dedup();
    out
}

/// `get_channel_groups_material`: node-tree channels are exportable,
/// plain material properties are additional, custom properties extras.
pub fn get_channel_groups_material(
    mat_uuid: &str,
    slot_target_id_type: &str,
    fcurves: &[FCurve],
    material_extras_scalar_props: &[String],
    settings: &ChannelSettings,
) -> ChannelGroups {
    let mut out = ChannelGroups::default();
    for fcurve in fcurves {
        if fcurve.keyframes.is_empty() {
            continue;
        }
        if fcurve.data_path.starts_with("nodes[") {
            let property = get_target_property_name(&fcurve.data_path)
                .unwrap_or(&fcurve.data_path)
                .to_string();
            group_mut(&mut out.targets, "NODETREE", mat_uuid, None, slot_target_id_type)
                .push(&property, fcurve.clone());
        } else if fcurve.data_path.starts_with('[') {
            if settings.extras
                && settings.export_anim_pointer
                && fcurve.data_path.starts_with("[\"")
                && fcurve.data_path.ends_with("\"]")
            {
                let prop = &fcurve.data_path[2..fcurve.data_path.len() - 2];
                if material_extras_scalar_props.iter().any(|p| p == prop) {
                    group_mut(&mut out.extras, "EXTRA", mat_uuid, None, slot_target_id_type)
                        .push(&fcurve.data_path, fcurve.clone());
                }
            }
        } else {
            let property = get_target_property_name(&fcurve.data_path)
                .unwrap_or(&fcurve.data_path)
                .to_string();
            group_mut(&mut out.additional, "MATERIAL", mat_uuid, None, slot_target_id_type)
                .push(&property, fcurve.clone());
        }
    }
    for group in out.targets.iter_mut() {
        // NB: the original computes the filtered set but never assigns
        // it for material/data groups; properties stay, only
        // to_be_sampled grows. Mirrored here.
        for (prop, channels) in group.properties.clone() {
            if needs_baking(&channels, None, false, &mut out.warnings) {
                out.to_be_sampled.push((
                    mat_uuid.to_string(),
                    group.target_type.clone(),
                    get_channel_from_target(get_target(&prop)).map(|s| s.to_string()),
                    None,
                ));
            }
        }
    }
    out.to_be_sampled.sort();
    out.to_be_sampled.dedup();
    out
}

/// `get_channel_groups_data` for lights/cameras.
pub fn get_channel_groups_data(
    data_uuid: &str,
    slot_target_id_type: &str,
    fcurves: &[FCurve],
    element_extras_props: &[String],
    settings: &ChannelSettings,
) -> ChannelGroups {
    let mut out = ChannelGroups::default();
    for fcurve in fcurves {
        if fcurve.keyframes.is_empty() {
            continue;
        }
        if fcurve.data_path.starts_with('[') {
            if settings.extras
                && settings.export_anim_pointer
                && fcurve.data_path.starts_with("[\"")
                && fcurve.data_path.ends_with("\"]")
            {
                let prop = &fcurve.data_path[2..fcurve.data_path.len() - 2];
                if element_extras_props.iter().any(|p| p == prop) {
                    group_mut(&mut out.extras, "EXTRA", data_uuid, None, slot_target_id_type)
                        .push(&fcurve.data_path, fcurve.clone());
                }
            }
        } else {
            let property = get_target_property_name(&fcurve.data_path)
                .unwrap_or(&fcurve.data_path)
                .to_string();
            group_mut(&mut out.targets, "DATA", data_uuid, None, slot_target_id_type)
                .push(&property, fcurve.clone());
        }
    }
    for group in out.targets.iter_mut() {
        for (prop, channels) in group.properties.clone() {
            if needs_baking(&channels, None, false, &mut out.warnings) {
                out.to_be_sampled.push((
                    data_uuid.to_string(),
                    group.target_type.clone(),
                    get_channel_from_target(get_target(&prop)).map(|s| s.to_string()),
                    None,
                ));
            }
        }
    }
    out.to_be_sampled.sort();
    out.to_be_sampled.dedup();
    out
}

/// One assembled animation channel: target path + sampler id from the
/// caller's sampler gatherer.
#[derive(Clone, Debug, PartialEq)]
pub struct AssembledChannel {
    pub id_type: String,
    pub elem_uuid: String,
    pub bone: Option<String>,
    pub property: String,
    pub sampler: String,
    pub extra_mode: bool,
}

/// Assemble channels from groups (the `gather_animation_*_channels`
/// family): regular groups, extras groups when enabled, and additional
/// samplers when extra animations are exported. `gather_sampler`
/// returns `None` to drop a channel.
pub fn assemble_channels(
    groups: &ChannelGroups,
    settings: &ChannelSettings,
    custom_range: Option<(f64, f64)>,
    mut gather_sampler: impl FnMut(&ChannelGroup, &str, &[Option<FCurve>], bool, Option<(f64, f64)>) -> Option<String>,
) -> (Vec<AssembledChannel>, Vec<(String, String)>) {
    let mut channels = Vec::new();
    let mut additional_samplers = Vec::new();
    for group in groups.targets.iter().filter(|g| !g.properties.is_empty()) {
        for (property, channel_group) in &group.properties {
            if let Some(sampler) = gather_sampler(group, property, channel_group, false, custom_range) {
                channels.push(AssembledChannel {
                    id_type: group.id_type.clone(),
                    elem_uuid: group.elem_uuid.clone(),
                    bone: group.bone.clone(),
                    property: property.clone(),
                    sampler,
                    extra_mode: false,
                });
            }
        }
    }
    if settings.extras && settings.export_anim_pointer {
        for group in groups.extras.iter().filter(|g| !g.properties.is_empty()) {
            for (property, channel_group) in &group.properties {
                if let Some(sampler) =
                    gather_sampler(group, property, channel_group, true, custom_range)
                {
                    channels.push(AssembledChannel {
                        id_type: group.id_type.clone(),
                        elem_uuid: group.elem_uuid.clone(),
                        bone: group.bone.clone(),
                        property: property.clone(),
                        sampler,
                        extra_mode: true,
                    });
                }
            }
        }
    }
    if settings.export_extra_animations {
        for group in groups.additional.iter().filter(|g| !g.properties.is_empty()) {
            for (property, channel_group) in &group.properties {
                if let Some(sampler) =
                    gather_sampler(group, property, channel_group, true, custom_range)
                {
                    additional_samplers.push((property.clone(), sampler));
                }
            }
        }
    }
    (channels, additional_samplers)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve(path: &str, frames: &[f64], interp: &str) -> FCurve {
        FCurve {
            data_path: path.into(),
            array_index: 0,
            keyframes: frames
                .iter()
                .map(|f| Keyframe { frame: *f, value: 0.0, interpolation: interp.into() })
                .collect(),
        }
    }
    #[test]
    fn grouping_and_baking() {
        let ctx = ObjectContext {
            uuid: "obj".into(),
            object_type: "ARMATURE".into(),
            rotation_mode: "QUATERNION".into(),
            bone_rotation_modes: [("Arm".to_string(), "QUATERNION".to_string())].into(),
            ..Default::default()
        };
        let fcurves = vec![
            curve("pose.bones[\"Arm\"].location", &[0.0, 10.0], "LINEAR"),
            curve("pose.bones[\"Arm\"].rotation_euler", &[0.0, 10.0], "LINEAR"),
            curve("[\"health\"]", &[0.0, 10.0], "LINEAR"),
        ];
        let settings = ChannelSettings { extras: true, export_anim_pointer: true, ..Default::default() };
        let mut ctx2 = ctx.clone();
        ctx2.extras_scalar_props = vec!["health".into()];
        let groups = get_channel_groups(&ctx2, "OBJECT", &fcurves, &settings, false);
        // euler channel dropped (mode mismatch), location kept, extra kept
        assert_eq!(groups.targets.len(), 1);
        assert_eq!(groups.targets[0].properties.len(), 1);
        assert_eq!(groups.extras.len(), 1);
        assert!(groups.warnings.iter().any(|w| w.contains("Multiple rotation mode")));
    }
    #[test]
    fn needs_baking_rules() {
        let mut warnings = Vec::new();
        let good = vec![Some(curve("location", &[0.0, 5.0], "LINEAR"))];
        assert!(!needs_baking(&good, None, false, &mut warnings));
        let single = vec![Some(curve("location", &[0.0], "LINEAR"))];
        assert!(needs_baking(&single, None, false, &mut warnings));
        let weird = vec![Some(curve("location", &[0.0, 5.0], "BOUNCE"))];
        assert!(needs_baking(&weird, None, false, &mut warnings));
    }
}
