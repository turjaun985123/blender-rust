//! Pose-mode editing: enter/exit pose mode, motion-path calculate /
//! update / clear / range operators, flip & auto-side bone naming,
//! rotation-mode setting, hide/reveal, and quaternion flipping.
//! Depsgraph motion-path baking, RNA and notifiers are actions; path
//! points are baked from a caller-supplied per-frame sampler.

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_edit.cc";
pub const ORIGINAL_LINES: u32 = 836;
pub const STATUS: &str = "written-partial: depsgraph motion-path baking replaced by caller-supplied frame sampler, RNA/notifier/popup execution recorded as actions, name flipping covers standard L/R suffix forms";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    NotifyModePose,
    NotifyModeObject,
    NotifyBoneSelect,
    NotifyPose,
    NotifyAnimViz,
    TagSyncToEval,
    TagGeometry,
    ReportWarning(String),
    ShowPathsDialog,
    RenameBone { from: String, to: String },
    InsertKeyframe(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, Interface }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Armature, Mesh, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotMode { Quat, Xyz, Xzy, Yxz, Yzx, Zxy, Zyx, AxisAngle }

impl RotMode {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "QUATERNION" => Self::Quat, "XYZ" => Self::Xyz, "XZY" => Self::Xzy,
            "YXZ" => Self::Yxz, "YZX" => Self::Yzx, "ZXY" => Self::Zxy,
            "ZYX" => Self::Zyx, "AXIS_ANGLE" => Self::AxisAngle, _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Quat => "QUATERNION", Self::Xyz => "XYZ", Self::Xzy => "XZY",
            Self::Yxz => "YXZ", Self::Yzx => "YZX", Self::Zxy => "ZXY",
            Self::Zyx => "ZYX", Self::AxisAngle => "AXIS_ANGLE",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MotionPath {
    pub points: Vec<(i32, [f32; 3])>,
    pub start_frame: i32,
    pub end_frame: i32,
}

#[derive(Clone, Debug)]
pub struct PoseBone {
    pub name: String,
    pub selected: bool,
    pub selectable: bool,
    pub hidden: bool,
    pub rot_mode: RotMode,
    pub quat: [f32; 4],
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub path: Option<MotionPath>,
    pub has_keyframes: bool,
}
impl PoseBone {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), selected: false, selectable: true, hidden: false,
               rot_mode: RotMode::Quat, quat: [1.0, 0.0, 0.0, 0.0],
               head: [0.0; 3], tail: [0.0, 0.0, 1.0], path: None, has_keyframes: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathDisplayType { Range, CurrentFrame }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathRange { Scene, Manual }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeLocation { Heads, Tails }

#[derive(Clone, Debug)]
pub struct AnimVizSettings {
    pub display_type: PathDisplayType,
    pub range: PathRange,
    pub bake_location: BakeLocation,
    pub start_frame: i32,
    pub end_frame: i32,
    pub recalc_paths: bool,
}
impl Default for AnimVizSettings {
    fn default() -> Self {
        Self { display_type: PathDisplayType::Range, range: PathRange::Scene,
               bake_location: BakeLocation::Heads, start_frame: 1, end_frame: 250,
               recalc_paths: false }
    }
}

#[derive(Clone, Debug)]
pub struct PoseObject {
    pub name: String,
    pub object_type: ObjectType,
    pub editable: bool,
    pub in_pose_mode: bool,
    pub restore_pose_mode: bool,
    pub bones: Vec<PoseBone>,
    pub avs: AnimVizSettings,
}
impl PoseObject {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), object_type: ObjectType::Armature, editable: true,
               in_pose_mode: false, restore_pose_mode: false, bones: Vec::new(),
               avs: AnimVizSettings::default() }
    }
}

/// Which object pose operators act on: properties space uses the
/// context object directly, elsewhere the pose armature of the active
/// object (a mesh parented to an armature resolves to the armature).
pub fn pose_object_from_context<'a>(
    in_properties_space: bool,
    context_object: Option<&'a PoseObject>,
    active_pose_armature: Option<&'a PoseObject>,
) -> Option<&'a PoseObject> {
    if in_properties_space { context_object } else { active_pose_armature }
}

pub fn posemode_enter_ex(object: &mut PoseObject, actions: &mut Vec<Action>) -> bool {
    if object.object_type != ObjectType::Armature { return false; }
    object.restore_pose_mode = object.in_pose_mode;
    object.in_pose_mode = true;
    actions.push(Action::TagSyncToEval);
    true
}
pub fn posemode_enter(object: &mut PoseObject, actions: &mut Vec<Action>) -> bool {
    if !object.editable {
        actions.push(Action::ReportWarning("Cannot pose libdata".into()));
        return false;
    }
    let ok = posemode_enter_ex(object, actions);
    if ok { actions.push(Action::NotifyModePose); }
    ok
}
pub fn posemode_exit_ex(object: &mut PoseObject, actions: &mut Vec<Action>) -> bool {
    object.restore_pose_mode = object.in_pose_mode;
    object.in_pose_mode = false;
    actions.push(Action::TagSyncToEval);
    true
}
pub fn posemode_exit(object: &mut PoseObject, actions: &mut Vec<Action>) -> bool {
    let ok = posemode_exit_ex(object, actions);
    if ok { actions.push(Action::NotifyModeObject); }
    ok
}

/* Motion paths. */

pub type FrameSampler<'a> = dyn Fn(&str, i32, BakeLocation) -> [f32; 3] + 'a;

fn bake_path(bone: &mut PoseBone, avs: &AnimVizSettings, sampler: &FrameSampler<'_>) {
    let points = (avs.start_frame..=avs.end_frame)
        .map(|frame| (frame, sampler(&bone.name, frame, avs.bake_location)))
        .collect();
    bone.path = Some(MotionPath { points, start_frame: avs.start_frame, end_frame: avs.end_frame });
}

pub fn recalculate_paths(object: &mut PoseObject, sampler: &FrameSampler<'_>,
                         actions: &mut Vec<Action>) {
    object.avs.recalc_paths = true;
    let avs = object.avs.clone();
    for bone in &mut object.bones {
        if bone.path.is_some() { bake_path(bone, &avs, sampler); }
    }
    object.avs.recalc_paths = false;
    actions.push(Action::TagSyncToEval);
}

pub fn paths_calculate_invoke(object: Option<&PoseObject>, actions: &mut Vec<Action>) -> OpStatus {
    if object.is_none() { return OpStatus::Cancelled; }
    actions.push(Action::ShowPathsDialog);
    OpStatus::Interface
}

pub fn paths_calculate_exec(object: &mut PoseObject, settings: AnimVizSettings,
                            sampler: &FrameSampler<'_>, actions: &mut Vec<Action>) -> OpStatus {
    object.avs = settings;
    let avs = object.avs.clone();
    let mut any = false;
    for bone in &mut object.bones {
        if bone.selected {
            bake_path(bone, &avs, sampler);
            any = true;
        }
    }
    if !any { return OpStatus::Cancelled; }
    actions.push(Action::NotifyAnimViz);
    actions.push(Action::TagSyncToEval);
    OpStatus::Finished
}

pub fn paths_update_poll(object: Option<&PoseObject>) -> bool {
    object.is_some_and(|o| o.in_pose_mode && o.bones.iter().any(|b| b.path.is_some()))
}

pub fn paths_update_exec(object: &mut PoseObject, sampler: &FrameSampler<'_>,
                         actions: &mut Vec<Action>) -> OpStatus {
    if !paths_update_poll(Some(object)) { return OpStatus::Cancelled; }
    recalculate_paths(object, sampler, actions);
    actions.push(Action::NotifyAnimViz);
    OpStatus::Finished
}

pub fn clear_paths(object: &mut PoseObject, only_selected: bool) -> usize {
    let mut cleared = 0;
    for bone in &mut object.bones {
        if bone.path.is_some() && (!only_selected || bone.selected) {
            bone.path = None;
            cleared += 1;
        }
    }
    cleared
}

pub fn paths_clear_exec(object: &mut PoseObject, only_selected: bool,
                        actions: &mut Vec<Action>) -> OpStatus {
    clear_paths(object, only_selected);
    actions.push(Action::NotifyAnimViz);
    OpStatus::Finished
}

pub fn paths_clear_description(only_selected: bool) -> &'static str {
    if only_selected { "Clear paths of selected bones" } else { "Clear paths of all bones" }
}

pub fn paths_range_update_exec(object: &mut PoseObject, scene_start: i32, scene_end: i32,
                               actions: &mut Vec<Action>) -> OpStatus {
    object.avs.start_frame = scene_start;
    object.avs.end_frame = scene_end;
    object.avs.range = PathRange::Scene;
    actions.push(Action::NotifyAnimViz);
    OpStatus::Finished
}

/* Naming. */

const SIDE_PAIRS: &[(&str, &str)] = &[
    (".L", ".R"), ("_L", "_R"), ("-L", "-R"), (" L", " R"),
    (".l", ".r"), ("_l", "_r"), ("-l", "-r"),
    (".Left", ".Right"), ("_Left", "_Right"), (".left", ".right"),
    ("_left", "_right"), ("Left", "Right"), ("left", "right"),
];

fn strip_dot_number(name: &str) -> &str {
    if let Some(dot) = name.rfind('.') {
        let suffix = &name[dot + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            return &name[..dot];
        }
    }
    name
}

/// Flip the side suffix of a bone name; `None` when it has none.
pub fn flip_bone_name(name: &str, do_strip_numbers: bool) -> Option<String> {
    let base = if do_strip_numbers { strip_dot_number(name) } else { name };
    for (left, right) in SIDE_PAIRS {
        if let Some(stem) = base.strip_suffix(left) {
            return Some(format!("{stem}{right}"));
        }
        if let Some(stem) = base.strip_suffix(right) {
            return Some(format!("{stem}{left}"));
        }
    }
    // Prefix forms like "L_arm" / "Left_arm".
    for (left, right) in [("L_", "R_"), ("Left_", "Right_"), ("left_", "right_")] {
        if let Some(stem) = base.strip_prefix(left) {
            return Some(format!("{right}{stem}"));
        }
        if let Some(stem) = base.strip_prefix(right) {
            return Some(format!("{left}{stem}"));
        }
    }
    None
}

fn unique_bone_name(object: &PoseObject, desired: &str, self_index: usize) -> String {
    let taken = |candidate: &str| {
        object.bones.iter().enumerate()
            .any(|(i, b)| i != self_index && b.name == candidate)
    };
    if !taken(desired) { return desired.to_string(); }
    for n in 1..10_000 {
        let candidate = format!("{desired}.{n:03}");
        if !taken(&candidate) { return candidate; }
    }
    desired.to_string()
}

pub fn flip_names_exec(object: &mut PoseObject, do_strip_numbers: bool,
                       actions: &mut Vec<Action>) -> OpStatus {
    // Two-phase: rename through temporary names so L/R swaps of a pair
    // do not collide with each other.
    let renames: Vec<(usize, String)> = object.bones.iter().enumerate()
        .filter(|(_, b)| b.selected)
        .filter_map(|(i, b)| flip_bone_name(&b.name, do_strip_numbers).map(|n| (i, n)))
        .collect();
    if renames.is_empty() { return OpStatus::Cancelled; }
    for (i, _) in &renames {
        object.bones[*i].name = format!("\u{1}flip{i}");
    }
    for (i, new_name) in renames {
        let from = object.bones[i].name.clone();
        let unique = unique_bone_name(object, &new_name, i);
        object.bones[i].name = unique.clone();
        actions.push(Action::RenameBone { from, to: unique });
    }
    actions.push(Action::NotifyPose);
    OpStatus::Finished
}

/// Tag a name with .L/.R according to which side of `axis` the bone
/// lies on; returns None when the bone straddles the axis.
pub fn autoside_name(name: &str, axis: usize, head: [f32; 3], tail: [f32; 3]) -> Option<String> {
    let mid = (head[axis] + tail[axis]) * 0.5;
    if mid.abs() <= 1e-6 { return None; }
    let stem = SIDE_PAIRS.iter()
        .find_map(|(l, r)| name.strip_suffix(l).or_else(|| name.strip_suffix(r)))
        .unwrap_or(name);
    Some(format!("{stem}{}", if mid > 0.0 { ".L" } else { ".R" }))
}

pub fn autoside_names_exec(object: &mut PoseObject, axis: usize,
                           actions: &mut Vec<Action>) -> OpStatus {
    let mut changed = false;
    for i in 0..object.bones.len() {
        if !object.bones[i].selected { continue; }
        let bone = &object.bones[i];
        if let Some(new_name) = autoside_name(&bone.name, axis, bone.head, bone.tail) {
            if new_name != bone.name {
                let from = bone.name.clone();
                let unique = unique_bone_name(object, &new_name, i);
                object.bones[i].name = unique.clone();
                actions.push(Action::RenameBone { from, to: unique });
                changed = true;
            }
        }
    }
    if changed { actions.push(Action::NotifyPose); }
    OpStatus::Finished
}

/* Rotation mode, hide/reveal, quaternion flip. */

pub fn rotation_mode_set_exec(object: &mut PoseObject, mode: RotMode,
                              actions: &mut Vec<Action>) -> OpStatus {
    let mut changed = false;
    for bone in &mut object.bones {
        if bone.selected && bone.rot_mode != mode {
            bone.rot_mode = mode;
            changed = true;
        }
    }
    if changed {
        actions.push(Action::NotifyPose);
        actions.push(Action::TagGeometry);
    }
    OpStatus::Finished
}

pub fn hide_exec(object: &mut PoseObject, unselected: bool, actions: &mut Vec<Action>) -> OpStatus {
    for bone in &mut object.bones {
        if bone.selected != unselected {
            bone.hidden = true;
            bone.selected = false;
        }
    }
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

pub fn reveal_exec(object: &mut PoseObject, select: bool, actions: &mut Vec<Action>) -> OpStatus {
    for bone in &mut object.bones {
        if bone.hidden {
            bone.hidden = false;
            if select && bone.selectable {
                bone.selected = true;
            }
        }
    }
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

/// Negate selected quaternions (same orientation, opposite sign),
/// keyframing bones that already have keyframes.
pub fn flip_quats_exec(object: &mut PoseObject, actions: &mut Vec<Action>) -> OpStatus {
    let mut any = false;
    for bone in &mut object.bones {
        if bone.selected {
            bone.quat = bone.quat.map(|q| -q);
            any = true;
            if bone.has_keyframes {
                actions.push(Action::InsertKeyframe(bone.name.clone()));
            }
        }
    }
    if !any { return OpStatus::Cancelled; }
    actions.push(Action::NotifyPose);
    OpStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["REGISTER", "UNDO"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "POSE_OT_paths_calculate", name: "Calculate Bone Paths", description: "Calculate paths for the selected bones", flags: REG_UNDO, properties: &["display_type:enum(default=RANGE)", "range:enum(default=SCENE)", "bake_location:enum(default=HEADS)"] },
    OperatorDef { idname: "POSE_OT_paths_update", name: "Update Bone Paths", description: "Recalculate paths for bones that already have them", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_paths_clear", name: "Clear Bone Paths", description: "Clear bone paths", flags: REG_UNDO, properties: &["only_selected:bool(skip_save)"] },
    OperatorDef { idname: "POSE_OT_paths_range_update", name: "Update Range from Scene", description: "Update frame range for motion paths from the Scene's current frame range", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_flip_names", name: "Flip Names", description: "Flips (and corrects) the axis suffixes of the names of selected bones", flags: REG_UNDO, properties: &["do_strip_numbers:bool"] },
    OperatorDef { idname: "POSE_OT_autoside_names", name: "Auto-Name by Axis", description: "Automatically renames the selected bones according to which side of the target axis they fall on", flags: REG_UNDO, properties: &["axis:enum(XAXIS=0,YAXIS=1,ZAXIS=2)"] },
    OperatorDef { idname: "POSE_OT_rotation_mode_set", name: "Set Rotation Mode", description: "Set the rotation representation used by selected bones", flags: REG_UNDO, properties: &["type:enum(rotation modes)"] },
    OperatorDef { idname: "POSE_OT_hide", name: "Hide Selected", description: "Tag selected bones to not be visible in Pose Mode", flags: REG_UNDO, properties: &["unselected:bool"] },
    OperatorDef { idname: "POSE_OT_reveal", name: "Reveal Selected", description: "Reveal all bones hidden in Pose Mode", flags: REG_UNDO, properties: &["select:bool(default=true)"] },
    OperatorDef { idname: "POSE_OT_quaternions_flip", name: "Flip Quaternions", description: "Flip quaternion values to achieve desired rotations, while maintaining the same orientations", flags: REG_UNDO, properties: &[] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PoseObject {
        let mut object = PoseObject::new("Rig");
        object.in_pose_mode = true;
        let mut left = PoseBone::new("arm.L");
        left.selected = true;
        left.head = [1.0, 0.0, 0.0];
        left.tail = [2.0, 0.0, 0.0];
        let mut right = PoseBone::new("arm.R");
        right.selected = true;
        object.bones = vec![left, right, PoseBone::new("spine")];
        object
    }

    #[test]
    fn enter_exit_and_libdata() {
        let mut object = fixture();
        object.in_pose_mode = false;
        let mut actions = Vec::new();
        assert!(posemode_enter(&mut object, &mut actions));
        assert!(object.in_pose_mode);
        assert!(posemode_exit(&mut object, &mut actions));
        object.editable = false;
        assert!(!posemode_enter(&mut object, &mut actions));
    }

    #[test]
    fn paths_lifecycle() {
        let mut object = fixture();
        let sampler = |_: &str, frame: i32, _: BakeLocation| [frame as f32, 0.0, 0.0];
        let mut actions = Vec::new();
        let settings = AnimVizSettings { start_frame: 1, end_frame: 3, ..Default::default() };
        assert_eq!(paths_calculate_exec(&mut object, settings, &sampler, &mut actions),
                   OpStatus::Finished);
        assert_eq!(object.bones[0].path.as_ref().unwrap().points.len(), 3);
        assert!(paths_update_poll(Some(&object)));
        assert_eq!(clear_paths(&mut object, true), 2);
        assert!(!paths_update_poll(Some(&object)));
    }

    #[test]
    fn flip_names_swaps_pair() {
        let mut object = fixture();
        let mut actions = Vec::new();
        assert_eq!(flip_names_exec(&mut object, false, &mut actions), OpStatus::Finished);
        assert_eq!(object.bones[0].name, "arm.R");
        assert_eq!(object.bones[1].name, "arm.L");
        assert_eq!(flip_bone_name("leg.L.001", true).as_deref(), Some("leg.R"));
        assert_eq!(autoside_name("arm", 0, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).as_deref(),
                   Some("arm.L"));
    }

    #[test]
    fn hide_reveal_and_quat_flip() {
        let mut object = fixture();
        let mut actions = Vec::new();
        hide_exec(&mut object, false, &mut actions);
        assert!(object.bones[0].hidden && !object.bones[0].selected);
        reveal_exec(&mut object, true, &mut actions);
        assert!(!object.bones[0].hidden && object.bones[0].selected);
        flip_quats_exec(&mut object, &mut actions);
        assert_eq!(object.bones[0].quat, [-1.0, 0.0, 0.0, -0.0]);
    }
}
