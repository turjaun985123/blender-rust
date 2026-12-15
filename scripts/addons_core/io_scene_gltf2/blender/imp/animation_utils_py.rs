//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Shared animation helpers: NLA stash simulation, restore, fcurve creation, action/slot cache.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/animation_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 176;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy action/slot/channelbag/NLA mutation omitted (stash, restore, fcurve and action-cache logic modelled over plain data)";

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation { CubicSpline, Linear, Step }
impl Interpolation {
    pub fn from_gltf(s: Option<&str>) -> Self {
        match s {
            Some("CUBICSPLINE") => Self::CubicSpline,
            Some("STEP") => Self::Step,
            _ => Self::Linear,
        }
    }
    /// Blender keyframe interpolation identifier.
    pub fn blender_identifier(self) -> &'static str {
        match self {
            Self::CubicSpline => "BEZIER",
            Self::Linear => "LINEAR",
            Self::Step => "CONSTANT",
        }
    }
    /// Cubic-spline keys also get AUTO handles on both sides.
    pub fn auto_handles(self) -> bool { self == Self::CubicSpline }
}

/// Which ID type an action slot targets, derived from the channel path.
/// Only TRS and weights go through this helper; pointer animation has its
/// own copy elsewhere.
pub fn id_type_from_path(path: &str) -> Option<&'static str> {
    match path {
        "translation" | "rotation" | "scale" => Some("OBJECT"),
        "weights" => Some("KEY"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NlaStrip { pub action_name: String, pub slot: String,
                      pub frame_start: f32, pub frame_end: f32 }
#[derive(Debug, Clone, PartialEq)]
pub struct NlaTrack { pub name: String, pub strips: Vec<NlaStrip>,
                      pub lock: bool, pub mute: bool }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationData {
    pub tracks: Vec<NlaTrack>,
    pub action: Option<String>,
    pub action_slot: Option<String>,
}

/// Simulate Blender's stash: new track at the top, one strip spanning the
/// action frame range, track locked and muted.
pub fn simulate_stash(data: &mut AnimationData, track_name: &str, action_name: &str,
                      slot: &str, start_frame: f32, action_frame_range: (f32, f32)) {
    data.tracks.insert(0, NlaTrack {
        name: track_name.to_string(),
        strips: vec![NlaStrip {
            action_name: action_name.to_string(), slot: slot.to_string(),
            frame_start: action_frame_range.0, frame_end: action_frame_range.1,
        }],
        lock: true, mute: true,
    });
    let _ = start_frame; // strip placement frame in Blender; range kept above
}

/// Restore: first matching non-empty track wins; otherwise clear the
/// active action (slot cleared first, as in the original).
pub fn restore_animation_on_object(data: &mut AnimationData, anim_name: &str) {
    for track in &data.tracks {
        if track.name != anim_name || track.strips.is_empty() { continue; }
        data.action = Some(track.strips[0].action_name.clone());
        data.action_slot = Some(track.strips[0].slot.clone());
        return;
    }
    data.action_slot = None;
    data.action = None;
}

#[derive(Debug, Clone, PartialEq)]
pub struct FCurvePlan {
    pub data_path: String,
    pub index: usize,
    pub group_name: String,
    /// Flat (frame, value) coordinate pairs.
    pub coords: Vec<f32>,
    pub interpolation: Interpolation,
}
impl FCurvePlan {
    pub fn key_count(&self) -> usize { self.coords.len() / 2 }
    pub fn handle_type(&self) -> Option<&'static str> {
        if self.interpolation.auto_handles() { Some("AUTO") } else { None }
    }
}

/// Plan an fcurve; duplicate (data_path, index) in the channelbag is a
/// soft failure in the original (returns None), modelled by `existing`.
pub fn make_fcurve(existing: &[(String, usize)], coords: Vec<f32>, data_path: &str,
                   index: usize, group_name: &str,
                   interpolation: Option<&str>) -> Option<FCurvePlan> {
    if existing.iter().any(|(p, i)| p == data_path && *i == index) { return None; }
    Some(FCurvePlan {
        data_path: data_path.to_string(), index,
        group_name: group_name.to_string(), coords,
        interpolation: Interpolation::from_gltf(interpolation),
    })
}

/// Action cache keyed by animation index, then object name, then slot
/// target ID type. One action per glTF animation, shared by all objects.
#[derive(Debug, Default)]
pub struct ActionCache {
    pub actions: HashMap<usize, String>,
    pub slots: HashMap<(usize, String, &'static str), String>,
    /// (data key, action, slot) triples awaiting NLA stash.
    pub needs_stash: Vec<(String, String, String)>,
}
impl ActionCache {
    /// Get or create the (action, slot) for an object. Bones resolve to
    /// their armature object before calling (`object_name` already so).
    /// Returns None for paths this helper does not support.
    pub fn get_or_create(&mut self, anim_idx: usize, track_name: &str,
                         object_name: &str, path: &str) -> Option<(String, String)> {
        let use_id = id_type_from_path(path)?;
        let action = self.actions.entry(anim_idx)
            .or_insert_with(|| track_name.to_string()).clone();
        let key = (anim_idx, object_name.to_string(), use_id);
        if let Some(slot) = self.slots.get(&key) {
            return Some((action, slot.clone()));
        }
        // Slot display name is the object name for both OBJECT and KEY;
        // for KEY that also drives automatic slot assignment in Blender.
        let slot = object_name.to_string();
        let stash_key = if use_id == "KEY" {
            format!("{object_name}.shape_keys")
        } else { object_name.to_string() };
        self.needs_stash.push((stash_key, action.clone(), slot.clone()));
        self.slots.insert(key, slot.clone());
        Some((action, slot))
    }
    pub fn layer_name() -> &'static str { "layer0" }
    pub fn strip_type() -> &'static str { "KEYFRAME" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interpolation_mapping() {
        assert_eq!(Interpolation::from_gltf(Some("CUBICSPLINE")).blender_identifier(), "BEZIER");
        assert_eq!(Interpolation::from_gltf(None).blender_identifier(), "LINEAR");
        assert_eq!(Interpolation::from_gltf(Some("STEP")).blender_identifier(), "CONSTANT");
    }
    #[test]
    fn restore_clears_when_no_track() {
        let mut d = AnimationData { action: Some("a".into()),
            action_slot: Some("s".into()), ..Default::default() };
        restore_animation_on_object(&mut d, "missing");
        assert_eq!(d.action, None);
        assert_eq!(d.action_slot, None);
    }
    #[test]
    fn cache_shares_action_per_animation() {
        let mut c = ActionCache::default();
        let a = c.get_or_create(0, "Walk", "Cube", "translation").unwrap();
        let b = c.get_or_create(0, "Walk", "Cube", "rotation").unwrap();
        assert_eq!(a, b);
        assert_eq!(c.needs_stash.len(), 1);
        assert!(c.get_or_create(0, "Walk", "Cube", "pointer").is_none());
    }
}
