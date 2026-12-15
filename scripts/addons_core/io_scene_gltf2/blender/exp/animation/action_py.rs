//! Rust port of `exp/animation/action.py`: collecting actions/slots for
//! objects, materials and light/camera data (active action, NLA tracks,
//! broadcast, single-armature), frame-range/slide preparation, and the
//! per-element animation gathering orchestration with track merging.
//!
//! Blender datablocks are modelled by id/name; channel gathering
//! (fcurve/sampled) is supplied by the caller.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/action.py";
pub const ORIGINAL_LINES: u32 = 1583;
pub const STATUS: &str = "written-partial: bpy action/vtree mutation during gathering (collection, range, slide and merge logic implemented)";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct SlotRef {
    pub handle: i64,
    pub identifier: String,
    pub name_display: String,
    pub target_id_type: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionRef {
    pub id: usize,
    pub name: String,
    pub frame_range: (f64, f64),
    pub use_frame_range: bool,
    pub frame_start: f64,
    pub frame_end: f64,
    pub slots: Vec<SlotRef>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlotData {
    pub slot: SlotRef,
    pub target_id_type: String,
    pub track: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionData {
    pub action: ActionRef,
    pub slots: Vec<SlotData>,
    pub name: String,
    pub active: bool,
}

impl ActionData {
    pub fn new(action: ActionRef) -> Self {
        let name = action.name.clone();
        Self { action, slots: Vec::new(), name, active: true }
    }
    /// Adding a slot replaces an existing untracked slot with the same
    /// handle.
    pub fn add_slot(&mut self, slot: SlotRef, target_id_type: &str, track: Option<String>) {
        if let Some(pos) = self
            .slots
            .iter()
            .position(|s| s.slot.handle == slot.handle && s.track.is_none())
        {
            self.slots.remove(pos);
        }
        self.slots.push(SlotData {
            slot,
            target_id_type: target_id_type.to_string(),
            track,
        });
    }
    pub fn sort(&mut self) {
        fn rank(t: &str) -> i64 {
            match t {
                "OBJECT" => 1,
                "KEY" => 2,
                "MESH" => 3,
                "NODETREE" => 4,
                "MATERIAL" => 5,
                "CAMERA" => 6,
                "LIGHT" => 7,
                _ => i64::MAX,
            }
        }
        self.slots.sort_by_key(|s| rank(&s.target_id_type));
    }
    pub fn has_slots(&self) -> bool {
        !self.slots.is_empty()
    }
    pub fn force_name(&mut self, name: String) {
        self.name = name;
    }
}

#[derive(Clone, Debug, Default)]
pub struct ActionsData {
    /// action id -> entries (more than one when forced, e.g. broadcast)
    pub actions: HashMap<usize, Vec<ActionData>>,
    order: Vec<usize>,
}

impl ActionsData {
    pub const DATA_TYPE: &'static str = "ACTION";

    pub fn add_action(&mut self, mut action: ActionData, force_new_action: bool) {
        let id = action.action.id;
        if force_new_action {
            action.active = false;
            if !self.actions.contains_key(&id) {
                self.order.push(id);
            }
            self.actions.entry(id).or_default().push(action);
            return;
        }
        if !self.actions.contains_key(&id) {
            self.order.push(id);
            self.actions.insert(id, vec![action]);
        } else {
            let idx = self.get_active_action(id).map(|i| i as i64).unwrap_or(-1);
            let entries = self.actions.get_mut(&id).unwrap();
            let entry_idx = if idx < 0 { entries.len() - 1 } else { idx as usize };
            for slot in action.slots {
                entries[entry_idx].add_slot(slot.slot, &slot.target_id_type.clone(), slot.track);
            }
        }
    }

    /// All entries sorted by action name (case-insensitive), slots sorted.
    pub fn get(&self) -> Vec<ActionData> {
        let mut values: Vec<ActionData> = self
            .order
            .iter()
            .flat_map(|id| self.actions[id].iter().cloned())
            .collect();
        values.sort_by(|a, b| a.action.name.to_ascii_lowercase().cmp(&b.action.name.to_ascii_lowercase()));
        for action in values.iter_mut() {
            action.sort();
        }
        values
    }

    pub fn exists(&self, action_id: usize, slot: &SlotRef) -> bool {
        self.actions
            .get(&action_id)
            .map(|entries| {
                entries.iter().any(|e| e.slots.iter().any(|s| s.slot.handle == slot.handle))
            })
            .unwrap_or(false)
    }

    pub fn exists_action(&self, action_id: usize) -> bool {
        self.actions.contains_key(&action_id)
    }

    /// Another slot (different handle) with the same target id type.
    pub fn exists_action_slot_target(&self, action_id: usize, slot: &SlotRef) -> bool {
        self.actions
            .get(&action_id)
            .map(|entries| {
                entries.iter().any(|e| {
                    e.slots
                        .iter()
                        .any(|s| s.slot.handle != slot.handle && s.target_id_type == slot.target_id_type)
                })
            })
            .unwrap_or(false)
    }

    pub fn get_active_action(&self, action_id: usize) -> Option<usize> {
        self.actions
            .get(&action_id)?
            .iter()
            .position(|e| e.active)
    }

    pub fn len(&self) -> usize {
        self.actions.len()
    }
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

/// One NLA strip.
#[derive(Clone, Debug, PartialEq)]
pub struct NlaStrip {
    pub name: String,
    pub action: Option<ActionRef>,
    pub action_slot: Option<SlotRef>,
    pub mute: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub strips: Vec<NlaStrip>,
}

/// Animation data of one datablock (object, shape keys, material,
/// node tree, light, camera...).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimationDataModel {
    pub action: Option<ActionRef>,
    pub action_slot: Option<SlotRef>,
    pub nla_tracks: Vec<NlaTrack>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ActionSettings {
    pub animation_mode_actions: bool,
    pub animation_mode_active_actions: bool,
    pub animation_mode_broadcast: bool,
    pub morph_anim: bool,
    pub extras: bool,
    pub export_anim_pointer: bool,
    pub export_anim_single_armature: bool,
    pub action_filter_present: bool,
}

/// Action ids excluded by the action filter (keep == false).
pub type ActionFilter = Vec<usize>;

fn filtered(filter: &ActionFilter, settings: &ActionSettings, action_id: usize) -> bool {
    settings.action_filter_present && filter.contains(&action_id)
}

fn add_active_action(
    actions: &mut ActionsData,
    anim_data: &AnimationDataModel,
    filter: &ActionFilter,
    settings: &ActionSettings,
) {
    if let (Some(action), Some(slot)) = (&anim_data.action, &anim_data.action_slot) {
        if filtered(filter, settings, action.id) {
            return;
        }
        let mut new_action = ActionData::new(action.clone());
        new_action.add_slot(slot.clone(), &slot.target_id_type.clone(), None);
        actions.add_action(new_action, false);
    }
}

/// `__track_extract`: single-strip NLA tracks only; multi-strip tracks
/// warn and are skipped, as are filtered/slotless strips. A second slot
/// with the same target type forces a separate, renamed entry.
pub fn track_extract(
    tracks: &[NlaTrack],
    actions: &mut ActionsData,
    filter: &ActionFilter,
    settings: &ActionSettings,
    warnings: &mut Vec<String>,
) {
    for track in tracks {
        let non_muted: Vec<&NlaStrip> = track
            .strips
            .iter()
            .filter(|s| s.action.is_some() && !s.mute)
            .collect();
        if non_muted.len() > 1 {
            warnings.push(format!(
                "NLA track '{}' has {} strips, but only single-strip tracks are supported in 'actions' mode.",
                track.name,
                track.strips.len()
            ));
            continue;
        }
        for strip in non_muted {
            let action = strip.action.as_ref().unwrap();
            if filtered(filter, settings, action.id) {
                continue;
            }
            let Some(slot) = &strip.action_slot else {
                warnings.push(format!(
                    "Strip '{}' on track '{}' has no action slot assigned, and will be ignored.",
                    strip.name, track.name
                ));
                continue;
            };
            let mut new_action = ActionData::new(action.clone());
            new_action.add_slot(slot.clone(), &slot.target_id_type.clone(), Some(track.name.clone()));
            if actions.exists_action_slot_target(action.id, slot) {
                new_action.force_name(format!("{}-{}", action.name, slot.name_display));
                actions.add_action(new_action, true);
            } else {
                actions.add_action(new_action, false);
            }
        }
    }
}

fn collect_from(
    actions: &mut ActionsData,
    anim_data: Option<&AnimationDataModel>,
    filter: &ActionFilter,
    settings: &ActionSettings,
    warnings: &mut Vec<String>,
) {
    if let Some(anim_data) = anim_data {
        add_active_action(actions, anim_data, filter, settings);
        if settings.animation_mode_actions {
            track_extract(&anim_data.nla_tracks, actions, filter, settings, warnings);
        }
    }
}

/// `__get_data_blender_actions` (lights/cameras).
pub fn get_data_blender_actions(
    anim_data: Option<&AnimationDataModel>,
    filter: &ActionFilter,
    settings: &ActionSettings,
    warnings: &mut Vec<String>,
) -> ActionsData {
    let mut actions = ActionsData::default();
    collect_from(&mut actions, anim_data, filter, settings, warnings);
    actions
}

/// `__get_material_blender_actions`: material + node tree.
pub fn get_material_blender_actions(
    material_anim: Option<&AnimationDataModel>,
    node_tree_anim: Option<&AnimationDataModel>,
    filter: &ActionFilter,
    settings: &ActionSettings,
    warnings: &mut Vec<String>,
) -> ActionsData {
    let mut actions = ActionsData::default();
    collect_from(&mut actions, material_anim, filter, settings, warnings);
    collect_from(&mut actions, node_tree_anim, filter, settings, warnings);
    actions
}

/// Object animation sources for `__get_obj_blender_actions`.
#[derive(Clone, Debug, Default)]
pub struct ObjectAnimSources {
    pub object_type: String,
    pub object_anim: Option<AnimationDataModel>,
    pub shape_key_anim: Option<AnimationDataModel>,
    pub data_anim: Option<AnimationDataModel>,
    pub has_data: bool,
}

/// `__is_armature_slot`: any bone channel in the slot's channelbag.
pub fn is_armature_slot(fcurve_data_paths: &[&str]) -> bool {
    fcurve_data_paths.iter().any(|p| p.get(..10) == Some("pose.bones"))
}

/// `__get_obj_blender_actions` (broadcast handled separately).
pub fn get_obj_blender_actions(
    sources: &ObjectAnimSources,
    filter: &ActionFilter,
    settings: &ActionSettings,
    warnings: &mut Vec<String>,
    single_armature: Option<(&[ActionRef], &dyn Fn(&ActionRef, &SlotRef) -> bool)>,
) -> ActionsData {
    let mut actions = ActionsData::default();
    collect_from(&mut actions, sources.object_anim.as_ref(), filter, settings, warnings);
    if settings.morph_anim && sources.object_type == "MESH" {
        collect_from(&mut actions, sources.shape_key_anim.as_ref(), filter, settings, warnings);
    }
    if settings.extras && settings.export_anim_pointer && sources.object_type != "ARMATURE" {
        collect_from(&mut actions, sources.data_anim.as_ref(), filter, settings, warnings);
    }
    // Single-armature: every armature-slot action in the file.
    if settings.export_anim_single_armature && sources.object_type == "ARMATURE" {
        if let Some((all_actions, slot_is_armature)) = single_armature {
            let current_action_id = sources
                .object_anim
                .as_ref()
                .and_then(|a| a.action.as_ref())
                .map(|a| a.id);
            for act in all_actions {
                if Some(act.id) == current_action_id || actions.exists_action(act.id) {
                    continue;
                }
                let mut already_added = false;
                for slot in act.slots.iter().filter(|s| s.target_id_type == "OBJECT") {
                    if !slot_is_armature(act, slot) || actions.exists(act.id, slot) {
                        continue;
                    }
                    if filtered(filter, settings, act.id) {
                        continue;
                    }
                    let mut new_action = ActionData::new(act.clone());
                    new_action.add_slot(slot.clone(), &slot.target_id_type.clone(), None);
                    if already_added {
                        new_action.force_name(format!("{}-{}", act.name, slot.name_display));
                        actions.add_action(new_action, true);
                    } else {
                        actions.add_action(new_action, false);
                        already_added = true;
                    }
                }
            }
        }
    }
    actions
}

/// `__get_obj_blender_actions_broadcast`: every action/slot matching the
/// object's slot target types is broadcast onto it. (The original scans
/// all actions; matching is supplied here as candidate entries.)
pub fn get_obj_blender_actions_broadcast(candidates: Vec<ActionData>) -> ActionsData {
    let mut actions = ActionsData::default();
    for candidate in candidates {
        actions.add_action(candidate, true);
    }
    actions
}

/// `__gather_extras`: action custom properties when extras are exported.
pub fn gather_extras(
    extras_enabled: bool,
    action_extras: Option<HashMap<String, String>>,
) -> Option<HashMap<String, String>> {
    if extras_enabled {
        action_extras
    } else {
        None
    }
}

// ---------------------------------------------------------------------
// Frame ranges and slide

#[derive(Clone, Copy, Debug)]
pub struct RangeSettings {
    pub frame_step: i64,
    pub frame_range: bool,
    pub negative_frames_crop: bool,
    pub negative_frames_slide: bool,
    pub anim_slide_to_zero: bool,
    pub animation_mode_active_actions: bool,
    pub scene_frame_start: i64,
    pub scene_frame_end: i64,
}

/// ranges[element][action name] = (start, end)
pub type Ranges = HashMap<String, HashMap<String, (i64, i64)>>;
/// slide[element][action name] = start frame
pub type Slide = HashMap<String, HashMap<String, i64>>;

pub fn align_frame_start(reference: Option<i64>, frame: i64, frame_step: i64) -> i64 {
    let Some(reference) = reference else {
        return frame;
    };
    if frame_step == 1 {
        return frame;
    }
    let diff = (frame - reference) as f64 / frame_step as f64;
    reference + frame_step * diff.ceil() as i64
}

fn add_slide(slide: &mut Slide, start: i64, used_id: &str, action_name: &str) {
    slide
        .entry(used_id.to_string())
        .or_default()
        .insert(action_name.to_string(), start);
}

/// `__range_set` for one slot. `fcurve_range` is the channelbag's
/// (min, max) frame range, used when the action range is a single frame.
/// Returns (new reference, start, end).
#[allow(clippy::too_many_arguments)]
pub fn range_set(
    ranges: &mut Ranges,
    slide: &mut Slide,
    track_slide: &mut HashMap<Option<String>, i64>,
    used_id: &str,
    action: &ActionRef,
    track: Option<&str>,
    reference: Option<i64>,
    fcurve_range: Option<(f64, f64)>,
    settings: &RangeSettings,
) -> (Option<i64>, i64, i64) {
    let mut start = action.frame_range.0 as i64;
    let mut end = action.frame_range.1 as i64;
    if end - start == 1 {
        if let Some((min, max)) = fcurve_range {
            start = min as i64;
            end = max as i64;
        }
    }
    if start < 0 && settings.negative_frames_crop {
        start = 0;
    }
    if settings.frame_range {
        start = start.max(settings.scene_frame_start);
        end = end.min(settings.scene_frame_end);
    }
    ranges
        .entry(used_id.to_string())
        .or_default()
        .insert(
            action.name.clone(),
            (align_frame_start(reference, start, settings.frame_step), end),
        );
    let mut new_reference = reference;
    if reference.is_none() {
        new_reference = Some(start);
        for per_action in ranges.values_mut() {
            for range in per_action.values_mut() {
                range.0 = align_frame_start(new_reference, range.0, settings.frame_step);
            }
        }
    }

    let is_stash_track = track
        .map(|t| t.starts_with("NlaTrack") || t.starts_with("[Action Stash]"))
        .unwrap_or(false);
    if settings.negative_frames_slide {
        match track {
            Some(t) if !is_stash_track => {
                let key = Some(t.to_string());
                if track_slide.get(&key).map(|s| start < *s).unwrap_or(true) {
                    track_slide.insert(key, start);
                }
            }
            Some(_) => {
                if start < 0 {
                    add_slide(slide, start, used_id, &action.name);
                }
            }
            None => {
                if settings.animation_mode_active_actions {
                    if track_slide.get(&None).map(|s| start < *s).unwrap_or(true) {
                        track_slide.insert(None, start);
                    }
                } else if start < 0 {
                    add_slide(slide, start, used_id, &action.name);
                }
            }
        }
    }
    if settings.anim_slide_to_zero && start > 0 {
        match track {
            Some(t) if !is_stash_track => {
                let key = Some(t.to_string());
                if track_slide.get(&key).map(|s| start < *s).unwrap_or(true) {
                    track_slide.insert(key, start);
                }
            }
            Some(_) => add_slide(slide, start, used_id, &action.name),
            None => {
                if settings.animation_mode_active_actions {
                    if track_slide.get(&None).map(|s| start < *s).unwrap_or(true) {
                        track_slide.insert(None, start);
                    }
                } else {
                    add_slide(slide, start, used_id, &action.name);
                }
            }
        }
    }
    (new_reference, start, end)
}

/// One element's actions for `prepare_actions_range`.
#[derive(Clone, Debug)]
pub struct RangeElement {
    pub used_id: String,
    pub is_armature: bool,
    pub actions: ActionsData,
    /// shape-key driver object ids (armatures with morph animation)
    pub sk_driver_ids: Vec<String>,
}

/// `prepare_actions_range` over objects (material/light/camera elements
/// are passed the same way, without drivers). `bake_animation` adds
/// scene-range entries for KEY slots and actionless objects.
pub fn prepare_actions_range(
    elements: &[RangeElement],
    bake_animation: bool,
    morph_anim: bool,
    settings: &RangeSettings,
    fcurve_range: &dyn Fn(&ActionRef, &SlotRef) -> Option<(f64, f64)>,
) -> (Ranges, Slide) {
    let mut ranges: Ranges = HashMap::new();
    let mut slide: Slide = HashMap::new();
    let mut track_slide: HashMap<Option<String>, i64> = HashMap::new();
    let mut reference: Option<i64> = None;
    for element in elements {
        ranges.entry(element.used_id.clone()).or_default();
        let action_datas = element.actions.get();
        for action_data in &action_datas {
            for slot in &action_data.slots {
                let (new_ref, start, end) = range_set(
                    &mut ranges,
                    &mut slide,
                    &mut track_slide,
                    &element.used_id,
                    &action_data.action,
                    slot.track.as_deref(),
                    reference,
                    fcurve_range(&action_data.action, &slot.slot),
                    settings,
                );
                reference = new_ref;
                if slot.target_id_type == "KEY" && bake_animation {
                    ranges.entry(element.used_id.clone()).or_default().insert(
                        element.used_id.clone(),
                        (
                            align_frame_start(reference, settings.scene_frame_start, settings.frame_step),
                            settings.scene_frame_end,
                        ),
                    );
                }
                if element.is_armature && morph_anim {
                    for driver_id in &element.sk_driver_ids {
                        ranges.entry(driver_id.clone()).or_default().insert(
                            format!("{}_{}", element.used_id, action_data.action.name),
                            (align_frame_start(reference, start, settings.frame_step), end),
                        );
                    }
                }
            }
        }
        if action_datas.is_empty() && bake_animation {
            ranges.entry(element.used_id.clone()).or_default().insert(
                element.used_id.clone(),
                (
                    align_frame_start(reference, settings.scene_frame_start, settings.frame_step),
                    settings.scene_frame_end,
                ),
            );
            if element.is_armature && morph_anim {
                for driver_id in &element.sk_driver_ids {
                    ranges.entry(driver_id.clone()).or_default().insert(
                        format!("{}_{}", element.used_id, element.used_id),
                        (
                            align_frame_start(reference, settings.scene_frame_start, settings.frame_step),
                            settings.scene_frame_end,
                        ),
                    );
                }
            }
        }
    }
    // Track-level slide: apply the earliest start per track.
    if (settings.negative_frames_slide || settings.anim_slide_to_zero) && !track_slide.is_empty() {
        for element in elements {
            for action_data in element.actions.get() {
                for slot in &action_data.slots {
                    if let Some(start) = track_slide.get(&slot.track) {
                        if settings.negative_frames_slide && *start < 0 {
                            add_slide(&mut slide, *start, &element.used_id, &action_data.action.name);
                        } else if settings.anim_slide_to_zero {
                            add_slide(&mut slide, *start, &element.used_id, &action_data.action.name);
                        }
                    }
                }
            }
        }
    }
    (ranges, slide)
}

// ---------------------------------------------------------------------
// Gathering orchestration

#[derive(Clone, Debug, PartialEq)]
pub struct GatheredAnimation {
    pub name: String,
    pub channel_count: usize,
    pub track_name: Option<String>,
    pub action_name: String,
}

/// Merge bookkeeping shared by the gatherers: which animation indices
/// belong to which merge track.
pub type MergedTracks = Vec<(String, Vec<usize>)>;

fn record_merge_track(
    tracks: &mut MergedTracks,
    merge_mode: &str,
    track_name: Option<&str>,
    action_name: &str,
    animation_index: usize,
) {
    let key = match merge_mode {
        "NLA_TRACK" => match track_name {
            Some(t) if !t.starts_with("NlaTrack") && !t.starts_with("[Action Stash]") => {
                t.to_string()
            }
            _ => return,
        },
        "ACTION" => action_name.to_string(),
        _ => return, // NONE or unknown: no merging
    };
    match tracks.iter_mut().find(|(k, _)| *k == key) {
        Some((_, indices)) => indices.push(animation_index),
        None => tracks.push((key, vec![animation_index])),
    }
}

/// Per-element gathering (object/material/data variants share this
/// shape): for each action, gather channels per slot via the callback;
/// animations with no channels are dropped; merge tracks recorded.
/// Returns the animations; `offset` is the count already gathered.
pub fn gather_element_action_animations(
    actions: &ActionsData,
    tracks: &mut MergedTracks,
    offset: usize,
    merge_mode: &str,
    mut gather_channels: impl FnMut(&ActionData, &SlotData) -> usize,
) -> Vec<GatheredAnimation> {
    let mut animations = Vec::new();
    for action_data in actions.get() {
        let mut channel_count = 0usize;
        let mut track_name: Option<String> = None;
        for slot in &action_data.slots {
            track_name = slot.track.clone();
            channel_count += gather_channels(&action_data, slot);
        }
        if channel_count == 0 {
            continue;
        }
        let index = offset + animations.len();
        record_merge_track(tracks, merge_mode, track_name.as_deref(), &action_data.name, index);
        animations.push(GatheredAnimation {
            name: action_data.action.name.clone(),
            channel_count,
            track_name,
            action_name: action_data.name.clone(),
        });
    }
    animations
}

/// `gather_actions_animations` merge-mode tail: ACTIVE_ACTIONS merges
/// everything into one named animation; merge NONE returns as-is.
pub fn final_merge_tracks(
    animation_count: usize,
    animation_mode_active_actions: bool,
    merged_name_setting: &str,
    merge_mode: &str,
    tracks: MergedTracks,
) -> Option<MergedTracks> {
    if merge_mode == "NONE" && !animation_mode_active_actions {
        return None;
    }
    if animation_mode_active_actions {
        let name = if merged_name_setting.is_empty() {
            "Animation".to_string()
        } else {
            merged_name_setting.to_string()
        };
        return Some(vec![(name, (0..animation_count).collect())]);
    }
    Some(tracks)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn slot(handle: i64, target: &str) -> SlotRef {
        SlotRef {
            handle,
            identifier: format!("slot{handle}"),
            name_display: format!("Slot {handle}"),
            target_id_type: target.into(),
        }
    }
    fn action(id: usize, name: &str, range: (f64, f64)) -> ActionRef {
        ActionRef {
            id,
            name: name.into(),
            frame_range: range,
            use_frame_range: false,
            frame_start: range.0,
            frame_end: range.1,
            slots: Vec::new(),
        }
    }
    #[test]
    fn actions_data_merging_slots() {
        let mut actions = ActionsData::default();
        let mut first = ActionData::new(action(1, "Walk", (0.0, 20.0)));
        first.add_slot(slot(1, "OBJECT"), "OBJECT", None);
        actions.add_action(first, false);
        let mut second = ActionData::new(action(1, "Walk", (0.0, 20.0)));
        second.add_slot(slot(2, "KEY"), "KEY", None);
        actions.add_action(second, false);
        assert_eq!(actions.len(), 1);
        let values = actions.get();
        assert_eq!(values[0].slots.len(), 2);
        assert_eq!(values[0].slots[0].target_id_type, "OBJECT");
        assert!(actions.exists_action_slot_target(1, &slot(3, "OBJECT")));
    }
    #[test]
    fn track_extract_rules() {
        let settings = ActionSettings { animation_mode_actions: true, ..Default::default() };
        let mut actions = ActionsData::default();
        let mut warnings = Vec::new();
        let tracks = vec![
            NlaTrack {
                name: "Good".into(),
                strips: vec![NlaStrip {
                    name: "s".into(),
                    action: Some(action(2, "Run", (0.0, 10.0))),
                    action_slot: Some(slot(1, "OBJECT")),
                    mute: false,
                }],
            },
            NlaTrack {
                name: "Bad".into(),
                strips: vec![
                    NlaStrip { name: "a".into(), action: Some(action(3, "X", (0.0, 1.0))), action_slot: Some(slot(1, "OBJECT")), mute: false },
                    NlaStrip { name: "b".into(), action: Some(action(4, "Y", (0.0, 1.0))), action_slot: Some(slot(1, "OBJECT")), mute: false },
                ],
            },
        ];
        track_extract(&tracks, &mut actions, &Vec::new(), &settings, &mut warnings);
        assert_eq!(actions.len(), 1);
        assert_eq!(warnings.len(), 1);
    }
    #[test]
    fn range_and_slide() {
        let settings = RangeSettings {
            frame_step: 1,
            frame_range: false,
            negative_frames_crop: false,
            negative_frames_slide: true,
            anim_slide_to_zero: false,
            animation_mode_active_actions: false,
            scene_frame_start: 1,
            scene_frame_end: 250,
        };
        let mut actions = ActionsData::default();
        let mut data = ActionData::new(action(1, "Neg", (-10.0, 20.0)));
        data.add_slot(slot(1, "OBJECT"), "OBJECT", None);
        actions.add_action(data, false);
        let elements = vec![RangeElement {
            used_id: "obj".into(),
            is_armature: false,
            actions,
            sk_driver_ids: Vec::new(),
        }];
        let (ranges, slide) = prepare_actions_range(&elements, false, false, &settings, &|_, _| None);
        assert_eq!(ranges["obj"]["Neg"], (-10, 20));
        assert_eq!(slide["obj"]["Neg"], -10);
        assert_eq!(align_frame_start(Some(0), 7, 5), 10);
    }
}
