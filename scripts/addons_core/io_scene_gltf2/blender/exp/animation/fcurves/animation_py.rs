//! Rust port of `exp/animation/fcurves/animation.py`: thin dispatchers
//! from object/material/data fcurve gathering to the channel gatherers,
//! with the empty-channel and user-extension hook behaviour preserved.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/fcurves/animation.py";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: bpy action/user-extension hooks (gatherers supplied by caller)";

/// One gathered channel (node id + target path), sampler aside.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub node: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GatheredFcurves {
    pub channels: Option<Vec<Channel>>,
    pub to_be_sampled: Vec<(String, String, Option<String>, Option<String>)>,
    pub extra_samplers: Vec<(String, String, String, Option<String>)>,
}

/// `gather_animation_fcurves`: empty channels become `None`, but the
/// to-be-sampled list and extra samplers still propagate. The
/// `animation_gather_fcurve` user-extension hook fires only when
/// channels exist.
pub fn gather_animation_fcurves(
    gathered: (Vec<Channel>, Vec<(String, String, Option<String>, Option<String>)>, Vec<(String, String, String, Option<String>)>),
    mut user_extension_hook: impl FnMut(&str),
) -> GatheredFcurves {
    let (channels, to_be_sampled, extra_samplers) = gathered;
    if channels.is_empty() {
        return GatheredFcurves { channels: None, to_be_sampled, extra_samplers };
    }
    user_extension_hook("animation_gather_fcurve");
    GatheredFcurves { channels: Some(channels), to_be_sampled, extra_samplers }
}

/// `gather_animation_material_fcurves`: only channels propagate (sampled
/// material channels are a TODO in the original).
pub fn gather_animation_material_fcurves(
    gathered: (Vec<Channel>, Vec<(String, String, Option<String>, Option<String>)>, Vec<(String, String, String, Option<String>)>),
    mut user_extension_hook: impl FnMut(&str),
) -> Option<Vec<Channel>> {
    let (channels, _, _) = gathered;
    if channels.is_empty() {
        return None;
    }
    user_extension_hook("animation_gather_fcurve_material");
    Some(channels)
}

/// `gather_animation_data_fcurves`.
pub fn gather_animation_data_fcurves(
    gathered: (Vec<Channel>, Vec<(String, String, Option<String>, Option<String>)>, Vec<(String, String, String, Option<String>)>),
) -> Option<Vec<Channel>> {
    let (channels, _, _) = gathered;
    if channels.is_empty() { None } else { Some(channels) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_channels() {
        let mut hooks = Vec::new();
        let out = gather_animation_fcurves(
            (Vec::new(), vec![("o".into(), "OBJECT".into(), None, None)], Vec::new()),
            |name| hooks.push(name.to_string()),
        );
        assert!(out.channels.is_none());
        assert_eq!(out.to_be_sampled.len(), 1);
        assert!(hooks.is_empty());

        let out = gather_animation_fcurves(
            (vec![Channel { node: "n".into(), path: "translation".into() }], Vec::new(), Vec::new()),
            |name| hooks.push(name.to_string()),
        );
        assert!(out.channels.is_some());
        assert_eq!(hooks, ["animation_gather_fcurve"]);
    }
}
