//! Pose transforms: apply pose as rest pose, apply visual transform,
//! copy/paste pose (with flip and blend factor), and clear
//! location/rotation/scale/transforms/user-transforms, honouring
//! locks, mirror editing and auto-keying. Copy-buffer file IO, RNA,
//! depsgraph and notifiers are recorded as actions.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_transform.cc";
pub const ORIGINAL_LINES: u32 = 1618;
pub const STATUS: &str = "written-partial: pose-matrix/rest-pose recomputation reduced to head/tail/length transfer over stand-in transforms, copy-buffer blend-file IO and RNA/depsgraph execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagGeometry(String),
    NotifyPose(String),
    ReportError(String),
    ReportWarning(String),
    WriteCopyBuffer(String),
    ReadCopyBuffer(String),
    InsertKeyframe { bone: String, channels: &'static str },
    ResetConstraint { bone: String, constraint: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }

pub fn copybuffer_filepath(temp_dir: &str) -> String {
    format!("{}/copybuffer_pose.blend", temp_dir.trim_end_matches('/'))
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdProperty {
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    String(String),
    FloatArray(Vec<f32>),
    IntArray(Vec<i32>),
}

/// Blend an ID property towards a target; non-interpolatable values
/// snap over when factor > 0.5, mismatched types are left alone.
pub fn blend_id_property(prop: &mut IdProperty, target: &IdProperty, factor: f32) {
    let lerp = |a: f32, b: f32| a + (b - a) * factor;
    match (prop, target) {
        (IdProperty::Int(p), IdProperty::Int(t)) => {
            *p = lerp(*p as f32, *t as f32).round() as i32;
        }
        (IdProperty::Float(p), IdProperty::Float(t)) => *p = lerp(*p, *t),
        (IdProperty::Double(p), IdProperty::Double(t)) => {
            *p += (*t - *p) * f64::from(factor);
        }
        (IdProperty::FloatArray(p), IdProperty::FloatArray(t)) if p.len() == t.len() => {
            for (a, b) in p.iter_mut().zip(t) { *a = lerp(*a, *b); }
        }
        (IdProperty::IntArray(p), IdProperty::IntArray(t)) if p.len() == t.len() => {
            for (a, b) in p.iter_mut().zip(t) {
                *a = lerp(*a as f32, *b as f32).round() as i32;
            }
        }
        (p, t) => {
            if factor > 0.5 && std::mem::discriminant(p) == std::mem::discriminant(t) {
                *p = t.clone();
            }
        }
    }
}

pub fn blend_properties(copy: &HashMap<String, IdProperty>,
                        paste: &mut HashMap<String, IdProperty>, factor: f32) {
    for (name, copy_prop) in copy {
        if let Some(paste_prop) = paste.get_mut(name) {
            blend_id_property(paste_prop, copy_prop, factor);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BboneValues {
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub ease1: f32,
    pub ease2: f32,
    pub scale_in: [f32; 3],
    pub scale_out: [f32; 3],
}
impl Default for BboneValues {
    fn default() -> Self {
        Self { curve_in_x: 0.0, curve_in_z: 0.0, curve_out_x: 0.0, curve_out_z: 0.0,
               roll1: 0.0, roll2: 0.0, ease1: 0.0, ease2: 0.0,
               scale_in: [1.0; 3], scale_out: [1.0; 3] }
    }
}

pub fn blend_bbone_values(copy: &BboneValues, paste: &mut BboneValues,
                          factor: f32, do_flip: bool) {
    let flip = if do_flip { -1.0 } else { 1.0 };
    let lerp = |a: f32, b: f32| a + (b - a) * factor;
    paste.curve_in_x = lerp(paste.curve_in_x, copy.curve_in_x * flip);
    paste.curve_in_z = lerp(paste.curve_in_z, copy.curve_in_z);
    paste.curve_out_x = lerp(paste.curve_out_x, copy.curve_out_x * flip);
    paste.curve_out_z = lerp(paste.curve_out_z, copy.curve_out_z);
    paste.roll1 = lerp(paste.roll1, copy.roll1 * flip);
    paste.roll2 = lerp(paste.roll2, copy.roll2 * flip);
    paste.ease1 = lerp(paste.ease1, copy.ease1);
    paste.ease2 = lerp(paste.ease2, copy.ease2);
    for axis in 0..3 {
        paste.scale_in[axis] = lerp(paste.scale_in[axis], copy.scale_in[axis]);
        paste.scale_out[axis] = lerp(paste.scale_out[axis], copy.scale_out[axis]);
    }
}

#[derive(Clone, Debug)]
pub struct PoseBone {
    pub name: String,
    pub parent: Option<usize>,
    pub connected: bool,
    pub selected: bool,
    pub location: [f32; 3],
    pub quat: [f32; 4],
    pub euler: [f32; 3],
    pub axis_angle: [f32; 4],
    pub scale: [f32; 3],
    pub rot_mode_quat: bool,
    pub locked_location: [bool; 3],
    pub locked_rotation: [bool; 3],
    pub locked_rotation_w: bool,
    pub locked_scale: [bool; 3],
    pub bbone: BboneValues,
    pub custom_props: HashMap<String, IdProperty>,
    /// Rest-pose (edit) geometry.
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    /// Posed head/tail in armature space (visual transform stand-in).
    pub pose_head: [f32; 3],
    pub pose_tail: [f32; 3],
    /// Keyframed transform, for clear-user-transforms.
    pub keyframed: Option<([f32; 3], [f32; 4], [f32; 3])>,
    pub constraints: Vec<String>,
    pub has_motion_path: bool,
}
impl PoseBone {
    pub fn new(name: impl Into<String>, parent: Option<usize>) -> Self {
        Self { name: name.into(), parent, connected: false, selected: false,
               location: [0.0; 3], quat: [1.0, 0.0, 0.0, 0.0], euler: [0.0; 3],
               axis_angle: [0.0, 0.0, 1.0, 0.0], scale: [1.0; 3], rot_mode_quat: true,
               locked_location: [false; 3], locked_rotation: [false; 3],
               locked_rotation_w: false, locked_scale: [false; 3],
               bbone: BboneValues::default(), custom_props: HashMap::new(),
               head: [0.0; 3], tail: [0.0, 0.0, 1.0], roll: 0.0,
               pose_head: [0.0; 3], pose_tail: [0.0, 0.0, 1.0],
               keyframed: None, constraints: Vec::new(), has_motion_path: false }
    }
    pub fn length(&self) -> f32 {
        let d = [self.tail[0] - self.head[0], self.tail[1] - self.head[1],
                 self.tail[2] - self.head[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
    fn clear_transforms(&mut self) {
        self.location = [0.0; 3];
        self.quat = [1.0, 0.0, 0.0, 0.0];
        self.euler = [0.0; 3];
        self.axis_angle = [0.0, 0.0, 1.0, 0.0];
        self.scale = [1.0; 3];
        self.bbone = BboneValues::default();
    }
}

#[derive(Clone, Debug)]
pub struct PoseObject {
    pub name: String,
    pub in_pose_mode: bool,
    pub editable: bool,
    pub mirror_edit: bool,
    pub bones: Vec<PoseBone>,
    pub active_bone: Option<usize>,
}
impl PoseObject {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), in_pose_mode: true, editable: true,
               mirror_edit: false, bones: Vec::new(), active_bone: None }
    }
    pub fn bone_index(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }
    pub fn mirrored_index(&self, index: usize) -> Option<usize> {
        flip_side_name(&self.bones[index].name)
            .and_then(|name| self.bone_index(&name))
            .filter(|&i| i != index)
    }
}

pub fn flip_side_name(name: &str) -> Option<String> {
    for (l, r) in [(".L", ".R"), ("_L", "_R"), ("-L", "-R"), (".l", ".r"),
                   ("_l", "_r"), (".Left", ".Right"), ("_left", "_right")] {
        if let Some(stem) = name.strip_suffix(l) { return Some(format!("{stem}{r}")); }
        if let Some(stem) = name.strip_suffix(r) { return Some(format!("{stem}{l}")); }
    }
    None
}

/* Apply pose as rest pose. */

/// Fix connected children after a parent's tail moved: their head
/// follows the parent tail.
pub fn fix_bone_parents(object: &mut PoseObject) {
    for i in 0..object.bones.len() {
        if object.bones[i].connected {
            if let Some(parent) = object.bones[i].parent {
                let tail = object.bones[parent].tail;
                let delta = [tail[0] - object.bones[i].head[0],
                             tail[1] - object.bones[i].head[1],
                             tail[2] - object.bones[i].head[2]];
                object.bones[i].head = tail;
                for axis in 0..3 {
                    object.bones[i].tail[axis] += delta[axis];
                }
            }
        }
    }
}

fn reset_constraints(object: &mut PoseObject, actions: &mut Vec<Action>) {
    // Stretch-To style constraints get their rest length reset; here
    // every constraint reset is recorded.
    for bone in &object.bones {
        for constraint in &bone.constraints {
            actions.push(Action::ResetConstraint {
                bone: bone.name.clone(), constraint: constraint.clone() });
        }
    }
}

/// Apply the current pose as the new rest pose. With `selected_only`,
/// only selected bones (and their descendants, recursively) move.
pub fn armature_apply_exec(object: &mut PoseObject, selected_only: bool,
                           actions: &mut Vec<Action>) -> OpStatus {
    if !object.editable {
        actions.push(Action::ReportError("Cannot apply pose to linked armature".into()));
        return OpStatus::Cancelled;
    }
    let mut affected: Vec<bool> = object.bones.iter()
        .map(|b| !selected_only || b.selected).collect();
    if selected_only {
        // Descendants of selected bones follow recursively.
        loop {
            let mut changed = false;
            for i in 0..object.bones.len() {
                if !affected[i] && object.bones[i].parent.is_some_and(|p| affected[p]) {
                    affected[i] = true;
                    changed = true;
                }
            }
            if !changed { break; }
        }
    }
    for (i, bone) in object.bones.iter_mut().enumerate() {
        if affected[i] {
            bone.head = bone.pose_head;
            bone.tail = bone.pose_tail;
            bone.clear_transforms();
            bone.has_motion_path = false;
        }
    }
    fix_bone_parents(object);
    reset_constraints(object, actions);
    actions.push(Action::TagGeometry(object.name.clone()));
    actions.push(Action::NotifyPose(object.name.clone()));
    OpStatus::Finished
}

/* Visual transform apply: bake constrained pose into transforms.
   Two-phase (compute all, then apply) to avoid feedback loops. */
pub fn visual_transform_apply_exec(object: &mut PoseObject,
                                   visual: &HashMap<String, ([f32; 3], [f32; 4], [f32; 3])>,
                                   actions: &mut Vec<Action>) -> OpStatus {
    let mut pending: Vec<(usize, [f32; 3], [f32; 4], [f32; 3])> = Vec::new();
    for (i, bone) in object.bones.iter().enumerate() {
        if bone.selected {
            if let Some(&(loc, quat, scale)) = visual.get(&bone.name) {
                pending.push((i, loc, quat, scale));
            }
        }
    }
    if pending.is_empty() { return OpStatus::Cancelled; }
    for (i, loc, quat, scale) in pending {
        object.bones[i].location = loc;
        object.bones[i].quat = quat;
        object.bones[i].scale = scale;
    }
    actions.push(Action::TagGeometry(object.name.clone()));
    actions.push(Action::NotifyPose(object.name.clone()));
    OpStatus::Finished
}

/* Copy / paste pose. */

#[derive(Clone, Debug, Default)]
pub struct PoseClipboard {
    pub bones: Vec<PoseBone>,
}

pub fn pose_copy_exec(object: &PoseObject, temp_dir: &str,
                      actions: &mut Vec<Action>) -> Option<PoseClipboard> {
    let bones: Vec<PoseBone> = object.bones.iter().filter(|b| b.selected).cloned().collect();
    if bones.is_empty() {
        actions.push(Action::ReportWarning("No bones selected".into()));
        return None;
    }
    actions.push(Action::WriteCopyBuffer(copybuffer_filepath(temp_dir)));
    Some(PoseClipboard { bones })
}

pub fn quat_slerp(a: [f32; 4], mut b: [f32; 4], t: f32) -> [f32; 4] {
    let mut dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    if dot < 0.0 { dot = -dot; b = b.map(|q| -q); }
    if dot > 0.9995 {
        let out: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x + (y - x) * t).collect();
        let len = out.iter().map(|q| q * q).sum::<f32>().sqrt().max(1e-8);
        return [out[0] / len, out[1] / len, out[2] / len, out[3] / len];
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let wa = ((1.0 - t) * theta).sin() / theta.sin();
    let wb = (t * theta).sin() / theta.sin();
    [wa * a[0] + wb * b[0], wa * a[1] + wb * b[1],
     wa * a[2] + wb * b[2], wa * a[3] + wb * b[3]]
}

/// Blend one copied bone onto its paste target. Returns (pasted, found).
pub fn pose_bone_blend_to(object: &mut PoseObject, copy: &PoseBone, selected_only: bool,
                          flip: bool, factor: f32) -> (bool, bool) {
    let target_name = if flip {
        flip_side_name(&copy.name).unwrap_or_else(|| copy.name.clone())
    } else {
        copy.name.clone()
    };
    let Some(index) = object.bone_index(&target_name) else { return (false, false) };
    if selected_only && !object.bones[index].selected {
        return (false, true);
    }
    let flip_sign = if flip { -1.0 } else { 1.0 };
    let lerp = |a: f32, b: f32| a + (b - a) * factor;
    let paste = &mut object.bones[index];
    let mut target_loc = copy.location;
    target_loc[0] *= flip_sign;
    for axis in 0..3 {
        if !paste.locked_location[axis] {
            paste.location[axis] = lerp(paste.location[axis], target_loc[axis]);
        }
        if !paste.locked_scale[axis] {
            paste.scale[axis] = lerp(paste.scale[axis], copy.scale[axis]);
        }
        if !paste.locked_rotation[axis] {
            let mut euler = copy.euler;
            if flip { euler[1] *= -1.0; euler[2] *= -1.0; }
            paste.euler[axis] = lerp(paste.euler[axis], euler[axis]);
        }
    }
    let mut target_quat = copy.quat;
    if flip { target_quat[2] *= -1.0; target_quat[3] *= -1.0; }
    paste.quat = quat_slerp(paste.quat, target_quat, factor);
    let mut bbone = paste.bbone;
    blend_bbone_values(&copy.bbone, &mut bbone, factor, flip);
    paste.bbone = bbone;
    let mut props = paste.custom_props.clone();
    blend_properties(&copy.custom_props, &mut props, factor);
    paste.custom_props = props;
    (true, true)
}

pub fn pose_paste_exec(object: &mut PoseObject, clipboard: Option<&PoseClipboard>,
                       selected_only: bool, flip: bool, factor: f32, temp_dir: &str,
                       autokey: bool, actions: &mut Vec<Action>) -> OpStatus {
    let Some(clipboard) = clipboard.filter(|c| !c.bones.is_empty()) else {
        actions.push(Action::ReportError("No pose in copy buffer".into()));
        return OpStatus::Cancelled;
    };
    actions.push(Action::ReadCopyBuffer(copybuffer_filepath(temp_dir)));
    let mut pasted_any = false;
    for copy in &clipboard.bones {
        let (pasted, _found) = pose_bone_blend_to(object, copy, selected_only, flip, factor);
        if pasted {
            pasted_any = true;
            if autokey {
                actions.push(Action::InsertKeyframe {
                    bone: copy.name.clone(), channels: "loc/rot/scale" });
            }
        }
    }
    if !pasted_any {
        actions.push(Action::ReportWarning("No matching bones to paste onto".into()));
        return OpStatus::Cancelled;
    }
    actions.push(Action::TagGeometry(object.name.clone()));
    actions.push(Action::NotifyPose(object.name.clone()));
    OpStatus::Finished
}

/* Clear transforms (with locks + mirror). */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearKind { Location, Rotation, Scale, All }

fn clear_bone(bone: &mut PoseBone, kind: ClearKind) {
    if matches!(kind, ClearKind::Location | ClearKind::All) {
        for axis in 0..3 {
            if !bone.locked_location[axis] { bone.location[axis] = 0.0; }
        }
    }
    if matches!(kind, ClearKind::Scale | ClearKind::All) {
        for axis in 0..3 {
            if !bone.locked_scale[axis] { bone.scale[axis] = 1.0; }
        }
    }
    if matches!(kind, ClearKind::Rotation | ClearKind::All) {
        for axis in 0..3 {
            if !bone.locked_rotation[axis] {
                bone.euler[axis] = 0.0;
                bone.quat[axis + 1] = 0.0;
            }
        }
        if !bone.locked_rotation_w {
            bone.quat[0] = 1.0;
        }
        // Renormalise after partial (locked-axis) clearing.
        let len = bone.quat.iter().map(|q| q * q).sum::<f32>().sqrt();
        if len > 1e-8 {
            bone.quat = bone.quat.map(|q| q / len);
        } else {
            bone.quat = [1.0, 0.0, 0.0, 0.0];
        }
        if kind == ClearKind::All {
            bone.axis_angle = [0.0, 0.0, 1.0, 0.0];
            bone.bbone = BboneValues::default();
        }
    }
}

pub fn clear_transforms_exec(object: &mut PoseObject, kind: ClearKind, autokey: bool,
                             actions: &mut Vec<Action>) -> OpStatus {
    let selected: Vec<usize> = object.bones.iter().enumerate()
        .filter(|(_, b)| b.selected).map(|(i, _)| i).collect();
    if selected.is_empty() { return OpStatus::Cancelled; }
    let mut targets = selected.clone();
    if object.mirror_edit {
        for &index in &selected {
            if let Some(mirrored) = object.mirrored_index(index) {
                if !targets.contains(&mirrored) { targets.push(mirrored); }
            }
        }
    }
    let channels = match kind {
        ClearKind::Location => "location", ClearKind::Rotation => "rotation",
        ClearKind::Scale => "scale", ClearKind::All => "loc/rot/scale",
    };
    for index in targets {
        clear_bone(&mut object.bones[index], kind);
        if autokey {
            actions.push(Action::InsertKeyframe {
                bone: object.bones[index].name.clone(), channels });
        }
    }
    actions.push(Action::TagGeometry(object.name.clone()));
    actions.push(Action::NotifyPose(object.name.clone()));
    OpStatus::Finished
}

/// Reset pose bones to their keyframed state (user transforms cleared).
pub fn clear_user_transforms_exec(object: &mut PoseObject,
                                  actions: &mut Vec<Action>) -> OpStatus {
    let mut changed = false;
    for bone in &mut object.bones {
        if bone.selected {
            if let Some((loc, quat, scale)) = bone.keyframed {
                bone.location = loc;
                bone.quat = quat;
                bone.scale = scale;
                changed = true;
            }
        }
    }
    if changed {
        actions.push(Action::TagGeometry(object.name.clone()));
        actions.push(Action::NotifyPose(object.name.clone()));
    }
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
    OperatorDef { idname: "POSE_OT_armature_apply", name: "Apply Pose as Rest Pose", description: "Apply the current pose as the new rest pose", flags: REG_UNDO, properties: &["selected:bool"] },
    OperatorDef { idname: "POSE_OT_visual_transform_apply", name: "Apply Visual Transform to Pose", description: "Apply final constrained position of pose bones to their transform", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_copy", name: "Copy Pose", description: "Copy the current pose of the selected bones to the internal clipboard", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_paste", name: "Paste Pose", description: "Paste the stored pose on to the current pose", flags: REG_UNDO, properties: &["flipped:bool", "selected_only:bool", "blend_factor:float"] },
    OperatorDef { idname: "POSE_OT_scale_clear", name: "Clear Pose Scale", description: "Reset scaling of selected bones to their default values", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_rot_clear", name: "Clear Pose Rotation", description: "Reset rotations of selected bones to their default values", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_loc_clear", name: "Clear Pose Location", description: "Reset locations of selected bones to their default values", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_transforms_clear", name: "Clear Pose Transforms", description: "Reset location, rotation, and scaling of selected bones to their default values", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_user_transforms_clear", name: "Clear User Transforms", description: "Reset pose bone transforms to keyframed state", flags: REG_UNDO, properties: &[] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PoseObject {
        let mut object = PoseObject::new("Rig");
        let mut arm_l = PoseBone::new("arm.L", None);
        arm_l.selected = true;
        arm_l.location = [1.0, 2.0, 3.0];
        arm_l.pose_head = [1.0, 0.0, 0.0];
        arm_l.pose_tail = [2.0, 0.0, 0.0];
        let mut arm_r = PoseBone::new("arm.R", None);
        arm_r.selected = true;
        object.bones = vec![arm_l, arm_r];
        object
    }

    #[test]
    fn copy_paste_flipped() {
        let mut object = fixture();
        let mut actions = Vec::new();
        let clipboard = pose_copy_exec(&object, "/tmp", &mut actions).unwrap();
        object.bones[0].location = [0.0; 3];
        object.bones[1].location = [0.0; 3];
        assert_eq!(pose_paste_exec(&mut object, Some(&clipboard), false, true, 1.0,
                                   "/tmp", false, &mut actions), OpStatus::Finished);
        // arm.L copy lands flipped on arm.R; arm.R copy on arm.L.
        assert_eq!(object.bones[1].location, [-1.0, 2.0, 3.0]);
        assert_eq!(copybuffer_filepath("/tmp/"), "/tmp/copybuffer_pose.blend");
    }

    #[test]
    fn clear_respects_locks_and_mirror() {
        let mut object = fixture();
        object.mirror_edit = true;
        object.bones[0].locked_location[0] = true;
        object.bones[1].selected = false;
        object.bones[1].location = [9.0, 9.0, 9.0];
        let mut actions = Vec::new();
        clear_transforms_exec(&mut object, ClearKind::Location, false, &mut actions);
        assert_eq!(object.bones[0].location, [1.0, 0.0, 0.0]);
        assert_eq!(object.bones[1].location, [0.0; 3]); // mirrored clear
    }

    #[test]
    fn apply_as_rest_and_user_transforms() {
        let mut object = fixture();
        let mut actions = Vec::new();
        assert_eq!(armature_apply_exec(&mut object, true, &mut actions), OpStatus::Finished);
        assert_eq!(object.bones[0].head, [1.0, 0.0, 0.0]);
        assert_eq!(object.bones[0].location, [0.0; 3]);
        object.bones[0].keyframed = Some(([5.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0; 3]));
        object.bones[0].location = [7.0, 0.0, 0.0];
        clear_user_transforms_exec(&mut object, &mut actions);
        assert_eq!(object.bones[0].location, [5.0, 0.0, 0.0]);
    }

    #[test]
    fn id_property_blending() {
        let mut prop = IdProperty::Float(0.0);
        blend_id_property(&mut prop, &IdProperty::Float(10.0), 0.5);
        assert_eq!(prop, IdProperty::Float(5.0));
        let mut flag = IdProperty::Bool(false);
        blend_id_property(&mut flag, &IdProperty::Bool(true), 0.4);
        assert_eq!(flag, IdProperty::Bool(false));
        blend_id_property(&mut flag, &IdProperty::Bool(true), 0.6);
        assert_eq!(flag, IdProperty::Bool(true));
    }
}
