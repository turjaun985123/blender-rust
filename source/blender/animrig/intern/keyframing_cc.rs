//! Rust equivalent of upstream `keyframing.cc`: keyframe insertion/deletion
//! into layered actions. Stand-ins: an ID owns a property-value map and
//! AnimData with a layered action (one strip per layer, channelbags by
//! slot); reports are collected strings; depsgraph tagging is a flag.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/keyframing.cc";
pub const ORIGINAL_LINES: u32 = 920;
pub const STATUS: &str = "written-partial: RNA resolution, NLA value remapping, visual keying and depsgraph tagging are stand-ins; action/layer/slot preparation is simplified to first layer/strip";

// eInsertKeyFlags / eKeying_Flag / FCurve flags, verified against headers.
pub const INSERTKEY_NOFLAGS: i16 = 0;
pub const INSERTKEY_NEEDED: i16 = 1 << 0;
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
pub const INSERTKEY_FAST: i16 = 1 << 2;
pub const INSERTKEY_REPLACE: i16 = 1 << 4;
pub const INSERTKEY_NO_USERPREF: i16 = 1 << 6;
pub const INSERTKEY_OVERWRITE_FULL: i16 = 1 << 7;
pub const INSERTKEY_CYCLE_AWARE: i16 = 1 << 9;
pub const INSERTKEY_AVAILABLE: i16 = 1 << 10;
pub const KEYING_FLAG_VISUALKEY: i16 = 1 << 2;
pub const KEYING_FLAG_XYZ2RGB: i16 = 1 << 3;
pub const KEYING_FLAG_CYCLEAWARE: i16 = 1 << 8;
pub const MANUALKEY_FLAG_INSERTNEEDED: i16 = 1 << 11;
pub const FCURVE_PROTECTED: i16 = 1 << 3;
pub const FCURVE_MUTED: i16 = 1 << 4;
pub const FCURVE_INT_VALUES: i16 = 1 << 11;
pub const FCURVE_DISCRETE_VALUES: i16 = 1 << 12;
pub const ACT_MUTED: i32 = 1 << 9;

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SingleKeyingResult {
    Success = 0,
    UnknownFailure,
    CannotCreateFcurve,
    FcurveNotKeyframeable,
    NoKeyNeeded,
    UnableToInsertToNlaStack,
    IdNotEditable,
    IdNotAnimatable,
    NoValidLayer,
    NoValidStrip,
    NoValidSlot,
    CannotResolvePath,
}
pub const KEYING_RESULT_MAX: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportType { Info, Warning, Error }

#[derive(Clone, Debug, Default)]
pub struct ReportList {
    pub reports: Vec<(ReportType, String)>,
}
impl ReportList {
    pub fn add(&mut self, level: ReportType, message: String) {
        self.reports.push((level, message));
    }
}

pub fn single_keying_result_message(result: SingleKeyingResult) -> Option<(ReportType, &'static str)> {
    use SingleKeyingResult::*;
    Some(match result {
        Success => (ReportType::Info, "Successfully inserted a key."),
        UnknownFailure => (ReportType::Error, "Keyframe insertion failed for an unknown reason."),
        CannotCreateFcurve => (ReportType::Error, "Failed to create the F-Curve."),
        FcurveNotKeyframeable => (ReportType::Error,
            "The F-Curve is not keyable. It may be locked or sampled."),
        NoKeyNeeded => (ReportType::Error,
            "Due to the setting 'Only Insert Needed' no keyframe was inserted."),
        UnableToInsertToNlaStack => (ReportType::Error,
            "Due to the NLA stack setup, no key was inserted."),
        IdNotEditable => (ReportType::Error,
            "Inserting key has been skipped because the ID cannot be edited."),
        IdNotAnimatable => (ReportType::Error,
            "Inserting key has been skipped because the ID cannot be keyed."),
        NoValidLayer => (ReportType::Error, "No valid layer. Cannot insert key."),
        NoValidStrip => (ReportType::Error, "No valid strip. Cannot insert key."),
        NoValidSlot => (ReportType::Error, "No valid slot. Cannot insert key."),
        CannotResolvePath => (ReportType::Error, "Invalid RNA path. Cannot insert key."),
    })
}

pub fn generate_single_keying_result_report(
    result: SingleKeyingResult, reports: &mut ReportList,
) {
    if let Some((level, message)) = single_keying_result_message(result) {
        reports.add(level, message.to_string());
    }
}

#[derive(Clone, Debug)]
pub struct CombinedKeyingResult {
    result_counter: [i32; KEYING_RESULT_MAX],
}
impl Default for CombinedKeyingResult {
    fn default() -> Self { Self { result_counter: [0; KEYING_RESULT_MAX] } }
}
impl CombinedKeyingResult {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, result: SingleKeyingResult, count: i32) {
        self.result_counter[result as usize] += count;
    }
    pub fn merge(&mut self, other: &CombinedKeyingResult) {
        for i in 0..KEYING_RESULT_MAX {
            self.result_counter[i] += other.result_counter[i];
        }
    }
    pub fn get_count(&self, result: SingleKeyingResult) -> i32 {
        self.result_counter[result as usize]
    }
    pub fn has_errors(&self) -> bool {
        self.result_counter[1..].iter().any(|&c| c > 0)
    }
    pub fn generate_reports(&self, reports: &mut ReportList, report_level: ReportType) {
        use SingleKeyingResult::*;
        if !self.has_errors() && self.get_count(Success) == 0 {
            reports.add(ReportType::Warning,
                "No keys have been inserted and no errors have been reported.".into());
            return;
        }
        let mut errors: Vec<String> = Vec::new();
        let mut push = |result: SingleKeyingResult, text: &str| {
            let count = self.get_count(result);
            if count > 0 {
                errors.push(text.replace("{:d}", &count.to_string()));
            }
        };
        push(UnknownFailure, "There were {:d} keying failures for unknown reasons.");
        push(CannotCreateFcurve,
            "Could not create {:d} F-Curve(s). This can happen when only inserting to available F-Curves.");
        push(FcurveNotKeyframeable,
            "{:d} F-Curve(s) are not keyframeable. They might be locked or sampled.");
        push(NoKeyNeeded,
            "Due to the setting 'Only Insert Needed', {:d} keyframe(s) have not been inserted.");
        push(UnableToInsertToNlaStack,
            "Due to the NLA stack setup, {:d} keyframe(s) have not been inserted.");
        push(IdNotEditable,
            "Inserting keys on {:d} data-block(s) has been skipped because they are not editable.");
        push(IdNotAnimatable,
            "Inserting keys on {:d} data-block(s) has been skipped because they cannot be animated.");
        push(CannotResolvePath,
            "Inserting keys on {:d} data-block(s) has been skipped because the RNA path wasn't valid for them.");
        push(NoValidLayer,
            "Inserting keys on {:d} data-block(s) has been skipped because there were no layers that could accept the keys.");
        push(NoValidStrip,
            "Inserting keys on {:d} data-block(s) has been skipped because there were no strips that could accept the keys.");
        push(NoValidSlot,
            "Inserting keys on {:d} data-block(s) has been skipped because of missing action slots.");
        if errors.is_empty() {
            reports.add(ReportType::Warning,
                "Encountered unhandled error during keyframing".into());
        } else if errors.len() == 1 {
            reports.add(report_level, errors.remove(0));
        } else {
            let mut message = "Inserting keyframes failed:".to_string();
            for error in errors {
                message += &format!("\n- {error}");
            }
            reports.add(report_level, message);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StructKind { Object, PoseBone, Other }

/// Default channel group: pose-bone name, or "Object Transforms" for
/// object location/rotation/scale paths.
pub fn default_channel_group_for_path(
    struct_kind: StructKind, pose_bone_name: Option<&str>, prop_rna_path: &str,
) -> Option<String> {
    match struct_kind {
        StructKind::PoseBone => pose_bone_name.map(|n| n.to_string()),
        StructKind::Object => {
            if prop_rna_path.contains("location")
                || prop_rna_path.contains("rotation")
                || prop_rna_path.contains("scale") {
                Some("Object Transforms".to_string())
            } else {
                None
            }
        }
        StructKind::Other => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropertyType { Float, Int, Boolean, Enum, Other }

pub fn fcurve_flags_for_property_type(prop_type: PropertyType) -> i16 {
    match prop_type {
        PropertyType::Float => 0,
        PropertyType::Int => FCURVE_INT_VALUES,
        _ => FCURVE_DISCRETE_VALUES | FCURVE_INT_VALUES,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Keyframe { pub frame: f32, pub value: f32, pub keyframe_type: i8 }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i16,
    pub group_name: Option<String>,
    pub keys: Vec<Keyframe>,
    pub has_samples: bool,
}
impl FCurve {
    pub fn new(rna_path: &str, array_index: i32) -> Self {
        Self {
            rna_path: rna_path.into(), array_index, flag: 0,
            group_name: None, keys: Vec::new(), has_samples: false,
        }
    }
    pub fn is_keyframable(&self) -> bool {
        self.flag & FCURVE_PROTECTED == 0 && !self.has_samples
    }
    pub fn is_empty(&self) -> bool { self.keys.is_empty() && !self.has_samples }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].frame { return self.keys[0].value; }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].frame {
                let t = (frame - pair[0].frame) / (pair[1].frame - pair[0].frame);
                return pair[0].value + t * (pair[1].value - pair[0].value);
            }
        }
        self.keys[self.keys.len() - 1].value
    }
    pub fn has_keyframe_at(&self, frame: f32) -> bool {
        self.flag & FCURVE_MUTED == 0 && self.keys.iter().any(|k| k.frame == frame)
    }
    fn insert_key(&mut self, frame: f32, value: f32, keytype: i8, flag: i16) -> SingleKeyingResult {
        if flag & INSERTKEY_NEEDED != 0 && !self.keys.is_empty() {
            let existing = self.keys.iter().find(|k| k.frame == frame);
            let needed = match existing {
                Some(key) => key.value != value,
                None => (self.evaluate(frame) - value).abs() > f32::EPSILON,
            };
            if !needed {
                return SingleKeyingResult::NoKeyNeeded;
            }
        }
        match self.keys.iter_mut().find(|k| k.frame == frame) {
            Some(key) => {
                key.value = value;
                key.keyframe_type = keytype;
            }
            None => {
                if flag & INSERTKEY_REPLACE != 0 {
                    return SingleKeyingResult::UnknownFailure;
                }
                let pos = self.keys.iter().position(|k| k.frame > frame)
                    .unwrap_or(self.keys.len());
                self.keys.insert(pos, Keyframe { frame, value, keyframe_type: keytype });
            }
        }
        SingleKeyingResult::Success
    }
}

pub fn update_autoflags_fcurve_direct(fcu: &mut FCurve, prop_type: PropertyType) {
    fcu.flag &= !(FCURVE_INT_VALUES | FCURVE_DISCRETE_VALUES);
    fcu.flag |= fcurve_flags_for_property_type(prop_type);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneKeyingSettings {
    pub keying_flag: i16,
    pub user_keying_flag: i16,
}

pub fn is_keying_flag(scene: Option<&SceneKeyingSettings>, user_flag: i16, flag: i16) -> bool {
    match scene {
        Some(scene) => (scene.keying_flag & flag) != 0 || (user_flag & flag) != 0,
        None => user_flag & flag != 0,
    }
}

pub fn get_keyframing_flags(scene: &SceneKeyingSettings) -> i16 {
    let mut flag = INSERTKEY_NOFLAGS;
    if is_keying_flag(Some(scene), scene.user_keying_flag, KEYING_FLAG_VISUALKEY) {
        flag |= INSERTKEY_MATRIX;
    }
    if is_keying_flag(Some(scene), scene.user_keying_flag, KEYING_FLAG_CYCLEAWARE) {
        flag |= INSERTKEY_CYCLE_AWARE;
    }
    if is_keying_flag(Some(scene), scene.user_keying_flag, MANUALKEY_FLAG_INSERTNEEDED) {
        flag |= INSERTKEY_NEEDED;
    }
    flag
}

pub fn key_insertion_may_create_fcurve(insert_key_flags: i16) -> bool {
    insert_key_flags & (INSERTKEY_REPLACE | INSERTKEY_AVAILABLE) == 0
}

pub type SlotHandle = i32;
pub const SLOT_UNASSIGNED: SlotHandle = 0;

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: SlotHandle,
    pub identifier: String,
    /// Two-letter ID type prefix suitability, e.g. "OB", "MA"; empty = any.
    pub idtype: String,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    /// Channelbags by slot handle.
    pub channelbags: HashMap<SlotHandle, Vec<FCurve>>,
}
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub strips: Vec<Strip>,
}
#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub flag: i32,
    pub is_linked: bool,
    pub is_override_library: bool,
    pub layers: Vec<Layer>,
    pub slots: Vec<Slot>,
    pub last_slot_handle: SlotHandle,
}
impl Action {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), flag: 0, is_linked: false,
            is_override_library: false, layers: Vec::new(), slots: Vec::new(),
            last_slot_handle: 0,
        }
    }
    pub fn slot_for_handle(&self, handle: SlotHandle) -> Option<&Slot> {
        self.slots.iter().find(|s| s.handle == handle)
    }
    fn fcurves_for_slot(&self, handle: SlotHandle) -> Vec<&FCurve> {
        let mut out = Vec::new();
        for layer in &self.layers {
            for strip in &layer.strips {
                if let Some(bag) = strip.channelbags.get(&handle) {
                    out.extend(bag.iter());
                }
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub action: Option<Action>,
    pub slot_handle: SlotHandle,
    /// NLA tweak-edit remap: action_frame = scene_frame - offset.
    pub nla_frame_offset: Option<f32>,
    /// Set when keyframing would fail due to NLA stack setup.
    pub nla_blocks_keying: bool,
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    /// Two-letter type prefix, e.g. "OB".
    pub idtype: String,
    pub editable: bool,
    pub animatable: bool,
    pub adt: Option<AnimData>,
    /// Property values by RNA path; presence means the path resolves.
    pub properties: HashMap<String, Vec<f32>>,
    pub property_types: HashMap<String, PropertyType>,
    /// Visual-keying values by path, used with INSERTKEY_MATRIX.
    pub visual_values: HashMap<String, Vec<f32>>,
    pub struct_kind: StructKind,
    pub pose_bone_name: Option<String>,
    /// Depsgraph tag stand-in.
    pub tagged_for_update: bool,
}
impl Id {
    pub fn new(name: &str, idtype: &str) -> Self {
        Self {
            name: name.into(), idtype: idtype.into(), editable: true,
            animatable: true, adt: Some(AnimData::default()),
            properties: HashMap::new(), property_types: HashMap::new(),
            visual_values: HashMap::new(), struct_kind: StructKind::Object,
            pose_bone_name: None, tagged_for_update: false,
        }
    }
    pub fn set_property(&mut self, path: &str, values: Vec<f32>) {
        self.properties.insert(path.into(), values);
    }
}

pub fn get_property_values(id: &Id, path: &str, visual_key: bool) -> Option<Vec<f32>> {
    if visual_key {
        if let Some(values) = id.visual_values.get(path) {
            return Some(values.clone());
        }
    }
    id.properties.get(path).cloned()
}

fn assigned_action_has_keyframe_at(adt: &AnimData, frame: f32) -> bool {
    let Some(action) = &adt.action else { return false };
    if action.flag & ACT_MUTED != 0 { return false; }
    action.fcurves_for_slot(adt.slot_handle)
        .iter().any(|fcu| fcu.has_keyframe_at(frame))
}

pub fn id_frame_has_keyframe(id: Option<&Id>, frame: f32) -> bool {
    let Some(id) = id else { return false };
    let Some(adt) = &id.adt else { return false };
    if id.idtype == "OB" {
        // NLA tweak-edit remap for objects.
        let remapped = frame - adt.nla_frame_offset.unwrap_or(0.0);
        return assigned_action_has_keyframe_at(adt, remapped);
    }
    assigned_action_has_keyframe_at(adt, frame)
}

/// Insert directly into an existing FCurve using the ID's property value.
pub fn insert_keyframe_direct(
    id: &Id, prop_path: &str, fcu: &mut FCurve, fcurve_frame: f32,
    keytype: i8, flag: i16,
) -> SingleKeyingResult {
    if !fcu.is_keyframable() {
        return SingleKeyingResult::FcurveNotKeyframeable;
    }
    let prop_type = id.property_types.get(prop_path).copied()
        .unwrap_or(PropertyType::Float);
    update_autoflags_fcurve_direct(fcu, prop_type);
    let values = get_property_values(id, prop_path, flag & INSERTKEY_MATRIX != 0);
    let Some(values) = values else {
        return SingleKeyingResult::UnknownFailure;
    };
    let index = fcu.array_index;
    if index < 0 || index as usize >= values.len() {
        return SingleKeyingResult::UnknownFailure;
    }
    fcu.insert_key(fcurve_frame, values[index as usize], keytype, flag)
}

#[derive(Clone, Debug)]
pub struct RnaPath {
    pub path: String,
    pub index: Option<i32>,
}
impl RnaPath {
    pub fn new(path: &str) -> Self { Self { path: path.into(), index: None } }
    pub fn with_index(path: &str, index: i32) -> Self {
        Self { path: path.into(), index: Some(index) }
    }
}

fn nla_time_remap(id: &Id, time: f32) -> f32 {
    match &id.adt {
        Some(adt) if adt.action.is_some() => time - adt.nla_frame_offset.unwrap_or(0.0),
        _ => time,
    }
}

/// Ensure action/layer/strip/slot for keying; returns slot handle or the
/// failure result. Creates what's missing unless creation is prohibited.
fn prep_action_for_keying(
    id: &mut Id, insert_key_flags: i16,
) -> Result<SlotHandle, SingleKeyingResult> {
    let may_create = key_insertion_may_create_fcurve(insert_key_flags);
    let adt = id.adt.as_mut().unwrap();
    if adt.action.is_none() {
        if !may_create {
            return Err(SingleKeyingResult::CannotCreateFcurve);
        }
        adt.action = Some(Action::new(&format!("{}Action", &id.name[2.min(id.name.len())..])));
    }
    let action = adt.action.as_mut().unwrap();
    if action.is_linked || action.is_override_library {
        return Err(SingleKeyingResult::IdNotEditable);
    }
    if action.layers.is_empty() {
        if !may_create {
            return Err(SingleKeyingResult::NoValidLayer);
        }
        action.layers.push(Layer { name: "Layer".into(), strips: Vec::new() });
    }
    if action.layers[0].strips.is_empty() {
        if !may_create {
            return Err(SingleKeyingResult::NoValidStrip);
        }
        action.layers[0].strips.push(Strip::default());
    }
    if adt.slot_handle == SLOT_UNASSIGNED
        || action.slot_for_handle(adt.slot_handle).is_none() {
        // Reuse a suitable slot, else create one.
        let suitable = action.slots.iter()
            .find(|s| s.idtype.is_empty() || s.idtype == id.idtype)
            .map(|s| s.handle);
        match suitable {
            Some(handle) => adt.slot_handle = handle,
            None => {
                if !may_create {
                    return Err(SingleKeyingResult::NoValidSlot);
                }
                action.last_slot_handle += 1;
                let handle = action.last_slot_handle;
                action.slots.push(Slot {
                    handle,
                    identifier: format!("{}Slot", id.idtype),
                    idtype: id.idtype.clone(),
                });
                adt.slot_handle = handle;
            }
        }
    }
    Ok(adt.slot_handle)
}

/// Main keyframe insertion API.
pub fn insert_keyframes(
    id: &mut Id,
    channel_group: Option<&str>,
    rna_paths: &[RnaPath],
    frame: Option<f32>,
    eval_time: f32,
    keytype: i8,
    insert_key_flags: i16,
) -> CombinedKeyingResult {
    let mut combined = CombinedKeyingResult::new();
    if !id.editable {
        combined.add(SingleKeyingResult::IdNotEditable, 1);
        return combined;
    }
    if !id.animatable || id.adt.is_none() {
        combined.add(SingleKeyingResult::IdNotAnimatable, 1);
        return combined;
    }
    if id.adt.as_ref().unwrap().action.is_none()
        && insert_key_flags & INSERTKEY_AVAILABLE != 0 {
        combined.add(SingleKeyingResult::CannotCreateFcurve, 1);
        return combined;
    }
    if id.adt.as_ref().unwrap().nla_blocks_keying {
        combined.add(SingleKeyingResult::UnableToInsertToNlaStack, 1);
        return combined;
    }
    let scene_frame = frame.unwrap_or(eval_time);
    let fcurve_frame = nla_time_remap(id, scene_frame);
    let slot_handle = match prep_action_for_keying(id, insert_key_flags) {
        Ok(handle) => handle,
        Err(result) => {
            combined.add(result, 1);
            return combined;
        }
    };
    for rna_path in rna_paths {
        let Some(values) = get_property_values(
            id, &rna_path.path, insert_key_flags & INSERTKEY_MATRIX != 0) else {
            combined.add(SingleKeyingResult::CannotResolvePath, 1);
            continue;
        };
        let indices: Vec<i32> = match rna_path.index {
            Some(index) => vec![index],
            None => (0..values.len() as i32).collect(),
        };
        for index in indices {
            if index < 0 || index as usize >= values.len() {
                combined.add(SingleKeyingResult::CannotResolvePath, 1);
                continue;
            }
            let group = channel_group.map(|g| g.to_string()).or_else(|| {
                default_channel_group_for_path(
                    id.struct_kind, id.pose_bone_name.as_deref(), &rna_path.path)
            });
            let adt = id.adt.as_mut().unwrap();
            let action = adt.action.as_mut().unwrap();
            let bag = action.layers[0].strips[0]
                .channelbags.entry(slot_handle).or_default();
            let existing = bag.iter_mut().find(|f| {
                f.rna_path == rna_path.path && f.array_index == index
            });
            let fcu = match existing {
                Some(fcu) => fcu,
                None => {
                    if !key_insertion_may_create_fcurve(insert_key_flags) {
                        combined.add(SingleKeyingResult::CannotCreateFcurve, 1);
                        continue;
                    }
                    let mut fcu = FCurve::new(&rna_path.path, index);
                    fcu.group_name = group;
                    bag.push(fcu);
                    bag.last_mut().unwrap()
                }
            };
            if !fcu.is_keyframable() {
                combined.add(SingleKeyingResult::FcurveNotKeyframeable, 1);
                continue;
            }
            let result = fcu.insert_key(
                fcurve_frame, values[index as usize], keytype, insert_key_flags);
            combined.add(result, 1);
        }
    }
    if combined.get_count(SingleKeyingResult::Success) > 0 {
        id.tagged_for_update = true;
    }
    combined
}

/// Delete keyframes at `cfra` for a path; returns how many were deleted.
/// Empty FCurves are removed.
pub fn delete_keyframe(
    reports: &mut ReportList, id: &mut Id, rna_path: &RnaPath, cfra: f32,
) -> i32 {
    if id.adt.is_none() {
        reports.add(ReportType::Error,
            "No ID block and/or AnimData to delete keyframe from".into());
        return 0;
    }
    if !id.properties.contains_key(&rna_path.path) {
        reports.add(ReportType::Error,
            format!("Invalid RNA path: {}", rna_path.path));
        return 0;
    }
    let adt = id.adt.as_mut().unwrap();
    if adt.action.is_none() {
        reports.add(ReportType::Error,
            format!("No action to delete keyframes from for ID = {}", id.name));
        return 0;
    }
    let slot_handle = adt.slot_handle;
    let action = adt.action.as_mut().unwrap();
    let mut deleted = 0;
    for layer in &mut action.layers {
        for strip in &mut layer.strips {
            if let Some(bag) = strip.channelbags.get_mut(&slot_handle) {
                for fcu in bag.iter_mut() {
                    if fcu.rna_path != rna_path.path { continue; }
                    if let Some(index) = rna_path.index {
                        if index != fcu.array_index { continue; }
                    }
                    let before = fcu.keys.len();
                    fcu.keys.retain(|k| k.frame != cfra);
                    if fcu.keys.len() != before { deleted += 1; }
                }
                bag.retain(|fcu| !fcu.is_empty());
            }
        }
    }
    if deleted > 0 {
        id.tagged_for_update = true;
    }
    deleted
}

/// Remove all FCurves for a path; returns how many keys they held.
pub fn clear_keyframe(
    reports: &mut ReportList, id: &mut Id, rna_path: &RnaPath,
) -> i32 {
    if id.adt.is_none() {
        reports.add(ReportType::Error,
            "No ID block and/or AnimData to delete keyframe from".into());
        return 0;
    }
    if !id.properties.contains_key(&rna_path.path) {
        reports.add(ReportType::Error,
            format!("Invalid RNA path: {}", rna_path.path));
        return 0;
    }
    let adt = id.adt.as_mut().unwrap();
    if adt.action.is_none() {
        reports.add(ReportType::Error,
            format!("No action to delete keyframes from for ID = {}", id.name));
        return 0;
    }
    let slot_handle = adt.slot_handle;
    let action = adt.action.as_mut().unwrap();
    let mut key_count = 0;
    for layer in &mut action.layers {
        for strip in &mut layer.strips {
            if let Some(bag) = strip.channelbags.get_mut(&slot_handle) {
                bag.retain(|fcu| {
                    let matches = fcu.rna_path == rna_path.path
                        && rna_path.index.map_or(true, |i| i == fcu.array_index);
                    if matches { key_count += fcu.keys.len() as i32; }
                    !matches
                });
            }
        }
    }
    if key_count > 0 {
        id.tagged_for_update = true;
    }
    key_count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object() -> Id {
        let mut id = Id::new("OBCube", "OB");
        id.set_property("location", vec![1.0, 2.0, 3.0]);
        id.set_property("scale", vec![1.0, 1.0, 1.0]);
        id
    }
    fn fcurve_count(id: &Id) -> usize {
        let adt = id.adt.as_ref().unwrap();
        adt.action.as_ref().unwrap().fcurves_for_slot(adt.slot_handle).len()
    }

    #[test]
    fn insert_all_elements_creates_action_and_group() {
        let mut id = object();
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0, 0);
        assert_eq!(result.get_count(SingleKeyingResult::Success), 3);
        assert_eq!(fcurve_count(&id), 3);
        let adt = id.adt.as_ref().unwrap();
        let fcu = adt.action.as_ref().unwrap()
            .fcurves_for_slot(adt.slot_handle)[0];
        assert_eq!(fcu.group_name.as_deref(), Some("Object Transforms"));
        assert!(id_frame_has_keyframe(Some(&id), 1.0));
    }

    #[test]
    fn insert_single_element_and_reuse() {
        let mut id = object();
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 1)],
                         Some(1.0), 1.0, 0, 0);
        assert_eq!(fcurve_count(&id), 1);
        id.set_property("location", vec![9.0, 9.0, 9.0]);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 1)], Some(5.0), 5.0, 0, 0);
        assert_eq!(result.get_count(SingleKeyingResult::Success), 1);
        assert_eq!(fcurve_count(&id), 1);
    }

    #[test]
    fn only_available_and_only_replace() {
        let mut id = object();
        let result = insert_keyframes(&mut id, None, &[RnaPath::new("location")],
                                      Some(1.0), 1.0, 0, INSERTKEY_AVAILABLE);
        assert_eq!(result.get_count(SingleKeyingResult::Success), 0);
        insert_keyframes(&mut id, None, &[RnaPath::with_index("location", 0)],
                         Some(1.0), 1.0, 0, 0);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 0)],
            Some(2.0), 2.0, 0, INSERTKEY_REPLACE);
        assert_eq!(result.get_count(SingleKeyingResult::Success), 0);
        let result = insert_keyframes(
            &mut id, None, &[RnaPath::with_index("location", 0)],
            Some(1.0), 1.0, 0, INSERTKEY_REPLACE);
        assert_eq!(result.get_count(SingleKeyingResult::Success), 1);
    }

    #[test]
    fn invalid_path_and_uneditable() {
        let mut id = object();
        let result = insert_keyframes(&mut id, None, &[RnaPath::new("nope")],
                                      Some(1.0), 1.0, 0, 0);
        assert_eq!(result.get_count(SingleKeyingResult::CannotResolvePath), 1);
        id.editable = false;
        let result = insert_keyframes(&mut id, None, &[RnaPath::new("location")],
                                      Some(1.0), 1.0, 0, 0);
        assert_eq!(result.get_count(SingleKeyingResult::IdNotEditable), 1);
    }

    #[test]
    fn delete_and_clear() {
        let mut id = object();
        insert_keyframes(&mut id, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0, 0);
        let mut reports = ReportList::default();
        assert_eq!(delete_keyframe(&mut reports, &mut id, &RnaPath::new("location"), 1.0), 3);
        assert_eq!(fcurve_count(&id), 0);
        insert_keyframes(&mut id, None, &[RnaPath::new("location")], Some(1.0), 1.0, 0, 0);
        assert_eq!(clear_keyframe(&mut reports, &mut id, &RnaPath::new("location")), 3);
    }

    #[test]
    fn combined_reports() {
        let mut combined = CombinedKeyingResult::new();
        combined.add(SingleKeyingResult::CannotCreateFcurve, 2);
        combined.add(SingleKeyingResult::NoKeyNeeded, 1);
        assert!(combined.has_errors());
        let mut reports = ReportList::default();
        combined.generate_reports(&mut reports, ReportType::Error);
        assert_eq!(reports.reports.len(), 1);
        assert!(reports.reports[0].1.contains("Could not create 2"));
        let empty = CombinedKeyingResult::new();
        let mut reports = ReportList::default();
        empty.generate_reports(&mut reports, ReportType::Error);
        assert_eq!(reports.reports[0].0, ReportType::Warning);
    }

    #[test]
    fn keyframing_flags_from_scene() {
        let scene = SceneKeyingSettings {
            keying_flag: KEYING_FLAG_VISUALKEY | MANUALKEY_FLAG_INSERTNEEDED,
            user_keying_flag: KEYING_FLAG_CYCLEAWARE,
        };
        assert_eq!(get_keyframing_flags(&scene),
                   INSERTKEY_MATRIX | INSERTKEY_CYCLE_AWARE | INSERTKEY_NEEDED);
        assert!(key_insertion_may_create_fcurve(0));
        assert!(!key_insertion_may_create_fcurve(INSERTKEY_AVAILABLE));
    }
}
