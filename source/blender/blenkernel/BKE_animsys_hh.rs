//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_animsys.hh` (commit 7d892b4e).
//! Animation system: keying sets, drivers, NLA evaluation, time markers.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_animsys.hh";
pub const ORIGINAL_LINES: u32 = 412;
pub const STATUS: &str = "written-partial: RNA paths resolve against a name-to-value property map; action/NLA/driver evaluation interpolates keyframes linearly, keying sets and time markers are data-level";

use std::collections::HashMap;
#[derive(Clone, Copy, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
/// Evaluation context: depsgraph plus explicit evaluation time
/// (F-Curves/drivers may evaluate at a different time, e.g. NLA).
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationEvalContext {
    pub frame_current: f32,
    pub eval_time: f32,
}
pub fn bke_animsys_eval_context_construct(depsgraph: &Depsgraph) -> AnimationEvalContext {
    AnimationEvalContext { frame_current: depsgraph.frame_current, eval_time: depsgraph.frame_current }
}
pub fn bke_animsys_eval_context_construct_at(depsgraph: &Depsgraph, eval_time: f32) -> AnimationEvalContext {
    AnimationEvalContext { frame_current: depsgraph.frame_current, eval_time }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezierKey { pub frame: f32, pub value: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: String,
    pub keys: Vec<BezierKey>,
    pub driver_expression: String,
    pub driver_targets: Vec<DriverTarget>,
}
impl FCurve {
    /// Evaluate at `time` (linear between keys, clamped outside).
    pub fn evaluate(&self, time: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if time <= self.keys[0].frame { return self.keys[0].value; }
        for window in self.keys.windows(2) {
            let (a, b) = (window[0], window[1]);
            if time <= b.frame {
                let span = b.frame - a.frame;
                let t = if span > 0.0 { (time - a.frame) / span } else { 0.0 };
                return a.value + (b.value - a.value) * t;
            }
        }
        self.keys.last().unwrap().value
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DriverTarget {
    pub id_name: String,
    pub rna_path: String,
    pub transform_channel: i32,
}
#[derive(Clone, Debug, Default)]
pub struct BAction {
    pub name: String,
    pub fcurves: Vec<FCurve>,
}
#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub action: Option<BAction>,
    pub drivers: Vec<FCurve>,
    pub nla_tracks: Vec<NlaTrack>,
    pub recalc: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NlaStrip {
    pub action_name: String,
    pub frame_start: f32,
    pub frame_end: f32,
    pub action_frame_start: f32,
    pub action_frame_end: f32,
    pub influence: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub strips: Vec<NlaStrip>,
    pub is_solo: bool,
    pub is_muted: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String,
    pub anim_data: Option<Box<AnimData>>,
    /// Animated property values by RNA path (RNA stand-in).
    pub properties: HashMap<String, Vec<f32>>,
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub ids: Vec<Id> }

/// Keying-set path grouping/settings (DNA enums, subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum KspGrouping { None = 0, NamedGroup = 1, KeyingSet = 2 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KsPath {
    pub id_name: String,
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: String,
    pub grouping: i16,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyingSet {
    pub name: String,
    pub description: String,
    pub paths: Vec<KsPath>,
    pub active_path_index: i32,
    pub flag: i16,
}
/// Add a keying set; returns its index.
pub fn bke_keyingset_add(list: &mut Vec<KeyingSet>, name: &str, description: &str) -> usize {
    list.push(KeyingSet { name: name.to_owned(), description: description.to_owned(),
        ..Default::default() });
    list.len() - 1
}
/// Add a path to a keying set; returns its index.
pub fn bke_keyingset_add_path(
    ks: &mut KeyingSet, id_name: &str, rna_path: &str, array_index: i32, group_name: &str,
) -> usize {
    ks.paths.push(KsPath {
        id_name: id_name.to_owned(), rna_path: rna_path.to_owned(),
        array_index, group_name: group_name.to_owned(), grouping: 0,
    });
    ks.paths.len() - 1
}
pub fn bke_keyingset_find_path<'a>(ks: &'a KeyingSet, rna_path: &str) -> Option<&'a KsPath> {
    ks.paths.iter().find(|p| p.rna_path == rna_path)
}
pub fn bke_keyingsets_copy(list: &[KeyingSet]) -> Vec<KeyingSet> { list.to_vec() }
/// Visit IDs referenced by keying sets.
pub fn bke_keyingsets_foreach_id(keyingsets: &[KeyingSet], mut func: impl FnMut(&str)) {
    for ks in keyingsets {
        for path in &ks.paths {
            if !path.id_name.is_empty() { func(&path.id_name); }
        }
    }
}
pub fn bke_keyingset_free_path(ks: &mut KeyingSet, path_index: usize) {
    if path_index < ks.paths.len() { ks.paths.remove(path_index); }
}
pub fn bke_keyingset_free_paths(ks: &mut KeyingSet) { ks.paths.clear(); }
pub fn bke_keyingsets_free(list: &mut Vec<KeyingSet>) { list.clear(); }
/// Placeholder serialization: set names + path RNA paths.
pub fn bke_keyingsets_blend_write(list: &[KeyingSet]) -> Vec<u8> {
    list.iter().map(|ks| {
        let paths = ks.paths.iter().map(|p| p.rna_path.as_str()).collect::<Vec<_>>().join(",");
        format!("{}\t{}", ks.name, paths)
    }).collect::<Vec<_>>().join("\n").into_bytes()
}
pub fn bke_keyingsets_blend_read_data(data: &[u8], list: &mut Vec<KeyingSet>) {
    list.clear();
    for line in String::from_utf8_lossy(data).lines() {
        let (name, paths) = line.split_once('\t').unwrap_or((line, ""));
        let mut ks = KeyingSet { name: name.to_owned(), ..Default::default() };
        for path in paths.split(',').filter(|p| !p.is_empty()) {
            bke_keyingset_add_path(&mut ks, "", path, -1, "");
        }
        list.push(ks);
    }
}
/// Rename a bone in all fcurve RNA paths of the owner's action.
pub fn bke_action_fix_paths_rename(owner_id: &mut Id, old_name: &str, new_name: &str) {
    let old = format!("pose.bones[\"{old_name}\"]");
    let new = format!("pose.bones[\"{new_name}\"]");
    if let Some(adt) = &mut owner_id.anim_data {
        if let Some(action) = &mut adt.action {
            for fcurve in &mut action.fcurves {
                fcurve.rna_path = fcurve.rna_path.replace(&old, &new);
            }
        }
        for driver in &mut adt.drivers {
            driver.rna_path = driver.rna_path.replace(&old, &new);
        }
    }
}
/// Map from target ID name to driver targets referencing it.
pub type DriverMap = HashMap<String, Vec<DriverTarget>>;
pub fn bke_animdata_build_driver_target_map(bmain: &Main) -> DriverMap {
    let mut map: DriverMap = HashMap::new();
    for id in &bmain.ids {
        if let Some(adt) = &id.anim_data {
            for driver in &adt.drivers {
                for target in &driver.driver_targets {
                    map.entry(target.id_name.clone()).or_default().push(target.clone());
                }
            }
        }
    }
    map
}
/// Rewrite RNA path prefixes in action fcurves and drivers.
pub fn bke_animdata_fix_paths(id: &mut Id, old_prefix: &str, new_prefix: &str) {
    if let Some(adt) = &mut id.anim_data {
        let fix = |fcurve: &mut FCurve| {
            if let Some(rest) = fcurve.rna_path.strip_prefix(old_prefix) {
                fcurve.rna_path = format!("{new_prefix}{rest}");
            }
        };
        if let Some(action) = &mut adt.action {
            for fcurve in &mut action.fcurves { fix(fcurve); }
        }
        for driver in &mut adt.drivers { fix(driver); }
    }
}
/// Remove fcurves/drivers whose path starts with `prefix`.
pub fn bke_animdata_fix_paths_remove(id: &mut Id, prefix: &str) -> bool {
    let Some(adt) = &mut id.anim_data else { return false };
    let mut changed = false;
    if let Some(action) = &mut adt.action {
        let before = action.fcurves.len();
        action.fcurves.retain(|f| !f.rna_path.starts_with(prefix));
        changed |= action.fcurves.len() != before;
    }
    let before = adt.drivers.len();
    adt.drivers.retain(|f| !f.rna_path.starts_with(prefix));
    changed |= adt.drivers.len() != before;
    changed
}
pub fn bke_animdata_driver_path_remove(id: &mut Id, prefix: &str) -> bool {
    let Some(adt) = &mut id.anim_data else { return false };
    let before = adt.drivers.len();
    adt.drivers.retain(|f| !f.rna_path.starts_with(prefix));
    adt.drivers.len() != before
}
/// Remove drivers for one RNA struct (path prefix in this reduction).
pub fn bke_animdata_drivers_remove_for_rna_struct(id: &mut Id, struct_path_prefix: &str) -> bool {
    bke_animdata_driver_path_remove(id, struct_path_prefix)
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnimationBasePathChange {
    pub src_basepath: String,
    pub dst_basepath: String,
}
/// Copy animation from `src_id` to `dst_id`, remapping base paths.
pub fn bke_animdata_copy_by_basepath(
    _bmain: &Main, dst_id: &mut Id, src_id: &Id, changes: &[AnimationBasePathChange],
) {
    let Some(src_adt) = &src_id.anim_data else { return };
    let mut adt = (**src_adt).clone();
    let remap = |fcurve: &mut FCurve| {
        for change in changes {
            if let Some(rest) = fcurve.rna_path.strip_prefix(&change.src_basepath) {
                fcurve.rna_path = format!("{}{rest}", change.dst_basepath);
            }
        }
    };
    if let Some(action) = &mut adt.action {
        for fcurve in &mut action.fcurves { remap(fcurve); }
    }
    for driver in &mut adt.drivers { remap(driver); }
    dst_id.anim_data = Some(Box::new(adt));
}
/// NLA keyframing context: strip time remapping for key insertion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NlaKeyframingContext {
    pub strip_frame_start: f32,
    pub strip_frame_end: f32,
    pub action_frame_start: f32,
    pub action_frame_end: f32,
}
pub fn bke_animsys_get_nla_keyframing_context(
    adt: &AnimData, eval_time: f32,
) -> Option<NlaKeyframingContext> {
    for track in &adt.nla_tracks {
        if track.is_muted { continue; }
        for strip in &track.strips {
            if eval_time >= strip.frame_start && eval_time <= strip.frame_end {
                return Some(NlaKeyframingContext {
                    strip_frame_start: strip.frame_start,
                    strip_frame_end: strip.frame_end,
                    action_frame_start: strip.action_frame_start,
                    action_frame_end: strip.action_frame_end,
                });
            }
        }
    }
    None
}
/// Remap a scene time to action time inside the strip.
pub fn bke_animsys_nla_remap_keyframe_values(context: &NlaKeyframingContext, scene_time: f32) -> f32 {
    let span = context.strip_frame_end - context.strip_frame_start;
    let t = if span > 0.0 { (scene_time - context.strip_frame_start) / span } else { 0.0 };
    context.action_frame_start
        + t.clamp(0.0, 1.0) * (context.action_frame_end - context.action_frame_start)
}
pub fn bke_animsys_free_nla_keyframing_context_cache(cache: &mut Vec<NlaKeyframingContext>) {
    cache.clear();
}
/// AnimData recalc flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimDataRecalc(pub i32);
impl AnimDataRecalc {
    pub const DRIVERS: Self = Self(1 << 0);
    pub const ANIM: Self = Self(1 << 1);
    pub const ALL: Self = Self(Self::DRIVERS.0 | Self::ANIM.0);
}
/// Resolved RNA path (property map entry + array index).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathResolvedRna {
    pub rna_path: String,
    pub array_index: i32,
}
pub fn bke_animsys_rna_path_resolve(
    id: &Id, rna_path: &str, array_index: i32,
) -> Option<PathResolvedRna> {
    let values = id.properties.get(rna_path)?;
    if array_index >= 0 && array_index as usize >= values.len() { return None; }
    Some(PathResolvedRna { rna_path: rna_path.to_owned(), array_index })
}
pub fn bke_animsys_read_from_rna_path(id: &Id, anim_rna: &PathResolvedRna) -> Option<f32> {
    id.properties.get(&anim_rna.rna_path)
        .and_then(|values| values.get(anim_rna.array_index.max(0) as usize).copied())
}
pub fn bke_animsys_write_to_rna_path(id: &mut Id, anim_rna: &PathResolvedRna, value: f32) -> bool {
    match id.properties.get_mut(&anim_rna.rna_path)
        .and_then(|values| values.get_mut(anim_rna.array_index.max(0) as usize)) {
        Some(slot) => { *slot = value; true }
        None => false,
    }
}
fn apply_fcurves(id: &mut Id, fcurves: &[FCurve], eval_time: f32, influence: f32) {
    for fcurve in fcurves {
        let value = fcurve.evaluate(eval_time);
        let values = id.properties.entry(fcurve.rna_path.clone())
            .or_insert_with(|| vec![0.0; (fcurve.array_index.max(0) + 1) as usize]);
        let index = fcurve.array_index.max(0) as usize;
        if index >= values.len() { values.resize(index + 1, 0.0); }
        values[index] = values[index] * (1.0 - influence) + value * influence;
    }
}
/// Evaluate action + NLA + drivers into the ID properties.
pub fn bke_animsys_evaluate_action_nla(
    id: &mut Id, anim_eval_context: &AnimationEvalContext, actions: &HashMap<String, BAction>,
) {
    let Some(adt) = id.anim_data.clone() else { return };
    if let Some(action) = &adt.action {
        apply_fcurves(id, &action.fcurves, anim_eval_context.eval_time, 1.0);
    }
    let any_solo = adt.nla_tracks.iter().any(|t| t.is_solo);
    for track in &adt.nla_tracks {
        if track.is_muted || (any_solo && !track.is_solo) { continue; }
        for strip in &track.strips {
            let time = anim_eval_context.eval_time;
            if time < strip.frame_start || time > strip.frame_end { continue; }
            if let Some(action) = actions.get(&strip.action_name) {
                let context = NlaKeyframingContext {
                    strip_frame_start: strip.frame_start,
                    strip_frame_end: strip.frame_end,
                    action_frame_start: strip.action_frame_start,
                    action_frame_end: strip.action_frame_end,
                };
                let action_time = bke_animsys_nla_remap_keyframe_values(&context, time);
                apply_fcurves(id, &action.fcurves, action_time, strip.influence);
            }
        }
    }
}
pub fn bke_animsys_evaluate_animdata(
    id: &mut Id, anim_eval_context: &AnimationEvalContext,
    actions: &HashMap<String, BAction>, recalc: AnimDataRecalc,
) {
    if recalc.0 & AnimDataRecalc::ANIM.0 != 0 {
        bke_animsys_evaluate_action_nla(id, anim_eval_context, actions);
    }
    if recalc.0 & AnimDataRecalc::DRIVERS.0 != 0 {
        if let Some(adt) = id.anim_data.clone() {
            apply_fcurves(id, &adt.drivers, anim_eval_context.eval_time, 1.0);
        }
    }
}
pub fn animsys_evaluate_action(
    id: &mut Id, action: &BAction, anim_eval_context: &AnimationEvalContext,
) {
    apply_fcurves(id, &action.fcurves, anim_eval_context.eval_time, 1.0);
}
pub fn animsys_evaluate_action_group(
    id: &mut Id, action: &BAction, group_name: &str,
    anim_eval_context: &AnimationEvalContext,
) {
    let fcurves: Vec<FCurve> = action.fcurves.iter()
        .filter(|f| f.group_name == group_name).cloned().collect();
    apply_fcurves(id, &fcurves, anim_eval_context.eval_time, 1.0);
}
pub fn bke_animsys_eval_animdata(depsgraph: &Depsgraph, id: &mut Id) {
    let context = bke_animsys_eval_context_construct(depsgraph);
    bke_animsys_evaluate_animdata(id, &context, &HashMap::new(), AnimDataRecalc::ALL);
}
pub fn bke_animsys_eval_driver_unshare(_depsgraph: &Depsgraph, id: &mut Id) {
    if let Some(adt) = &mut id.anim_data {
        adt.drivers = adt.drivers.clone();
    }
}
pub fn bke_animsys_eval_driver(
    depsgraph: &Depsgraph, id: &mut Id, driver_index: usize,
) {
    let Some(driver) = id.anim_data.as_ref()
        .and_then(|adt| adt.drivers.get(driver_index).cloned()) else { return };
    apply_fcurves(id, &[driver], depsgraph.frame_current, 1.0);
}
pub fn bke_animsys_update_driver_array(id: &mut Id) {
    if let Some(adt) = &mut id.anim_data {
        adt.recalc |= AnimDataRecalc::DRIVERS.0;
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimeMarker {
    pub name: String,
    pub frame: i32,
    pub camera_name: String,
    pub flag: i32,
}
/// Placeholder serialization: name/frame/camera per line.
pub fn bke_time_markers_blend_write(markers: &[TimeMarker]) -> Vec<u8> {
    markers.iter().map(|m| format!("{}\t{}\t{}", m.name, m.frame, m.camera_name))
        .collect::<Vec<_>>().join("\n").into_bytes()
}
pub fn bke_time_markers_blend_read(data: &[u8], markers: &mut Vec<TimeMarker>) {
    markers.clear();
    for line in String::from_utf8_lossy(data).lines() {
        let mut parts = line.split('\t');
        if let (Some(name), Some(frame)) = (parts.next(), parts.next()) {
            markers.push(TimeMarker {
                name: name.to_owned(),
                frame: frame.parse().unwrap_or(0),
                camera_name: parts.next().unwrap_or_default().to_owned(),
                flag: 0,
            });
        }
    }
}
pub fn bke_copy_time_marker(marker_src: &TimeMarker, _flag: i32) -> TimeMarker {
    marker_src.clone()
}
pub fn bke_copy_time_markers(markers_src: &[TimeMarker]) -> Vec<TimeMarker> {
    markers_src.to_vec()
}
pub fn bke_free_time_marker(_marker: TimeMarker, _do_id_user: bool) {}
pub fn bke_free_time_markers(markers: &mut Vec<TimeMarker>, _do_id_user: bool) {
    markers.clear();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluate_action_and_nla() {
        let fcurve = FCurve {
            rna_path: "location".into(), array_index: 0,
            keys: vec![BezierKey { frame: 1.0, value: 0.0 },
                       BezierKey { frame: 11.0, value: 10.0 }],
            ..Default::default()
        };
        assert_eq!(fcurve.evaluate(6.0), 5.0);
        let mut id = Id {
            name: "OBCube".into(),
            anim_data: Some(Box::new(AnimData {
                action: Some(BAction { name: "Move".into(), fcurves: vec![fcurve] }),
                ..Default::default()
            })),
            properties: HashMap::new(),
        };
        let context = AnimationEvalContext { frame_current: 6.0, eval_time: 6.0 };
        bke_animsys_evaluate_action_nla(&mut id, &context, &HashMap::new());
        assert_eq!(id.properties["location"][0], 5.0);
        let mut ks_list = Vec::new();
        let i = bke_keyingset_add(&mut ks_list, "Loc", "");
        bke_keyingset_add_path(&mut ks_list[i], "", "location", 0, "");
        assert!(bke_keyingset_find_path(&ks_list[i], "location").is_some());
        let markers = vec![TimeMarker { name: "M1".into(), frame: 10, ..Default::default() }];
        let bytes = bke_time_markers_blend_write(&markers);
        let mut back = Vec::new();
        bke_time_markers_blend_read(&bytes, &mut back);
        assert_eq!(back[0].frame, 10);
    }
}
