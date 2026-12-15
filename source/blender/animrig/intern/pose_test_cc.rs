// Rust equivalent of upstream `pose_test.cc` scenarios: best-slot choice,
// applying pose actions (single/multiple slots and objects), blending,
// selection, and differing rotation modes.
// Stand-in: armatures with BoneA/BoneB pose channels, linear keys.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/pose_test.cc";
pub const ORIGINAL_LINES: u32 = 562;
pub const STATUS: &str = "written-partial: rotation conversion assumes XYZ euler order";

pub const POSE_SELECTED: i16 = 1 << 6;
pub const ROT_MODE_QUAT: i16 = 0;
pub const ROT_MODE_EUL: i16 = 1;
pub const ROT_MODE_AXISANGLE: i16 = -1;

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
    pub runtime_skip: bool,
}
impl FCurve {
    fn bone_name(&self) -> Option<&str> {
        let rest = self.rna_path.strip_prefix("pose.bones[\"")?;
        Some(&rest[..rest.find('"')?])
    }
    fn property(&self) -> &str {
        self.rna_path.rsplit('.').next().unwrap_or(&self.rna_path)
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: i32,
    pub identifier: String,
    pub idtype: String,
    /// ID name this slot was created for, if any.
    pub for_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Action {
    pub slots: Vec<Slot>,
    pub fcurves_by_slot: HashMap<i32, Vec<FCurve>>,
}
impl Action {
    fn slot_add(&mut self) -> i32 {
        let handle = self.slots.len() as i32 + 1;
        self.slots.push(Slot {
            handle, identifier: "XXSlot".into(), idtype: String::new(), for_id: None,
        });
        handle
    }
    fn slot_add_for_id(&mut self, object: &Object) -> i32 {
        let handle = self.slots.len() as i32 + 1;
        self.slots.push(Slot {
            handle,
            // ID names carry the 2-char type prefix, e.g. "OBobj_empty";
            // upstream slot_add_for_id uses the full ID name as identifier.
            identifier: format!("{}{}", object.idtype, object.name),
            idtype: object.idtype.clone(),
            for_id: Some(object.name.clone()),
        });
        handle
    }
    fn keyframe_insert(&mut self, slot: i32, path: &str, index: i32, value: f32) {
        self.fcurves_by_slot.entry(slot).or_default().push(FCurve {
            rna_path: path.into(), array_index: index, value, runtime_skip: false,
        });
    }
}

#[derive(Clone, Debug)]
pub struct PoseChannel {
    pub name: String,
    pub flag: i16,
    pub loc: [f32; 3],
    pub rot_euler: [f32; 3],
    pub rot_quat: [f32; 4],
    pub rot_axis_angle: [f32; 4],
    pub rotmode: i16,
}
impl PoseChannel {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(), flag: 0, loc: [0.0; 3], rot_euler: [0.0; 3],
            rot_quat: [1.0, 0.0, 0.0, 0.0], rot_axis_angle: [0.0, 1.0, 0.0, 0.0],
            rotmode: ROT_MODE_QUAT,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub idtype: String,
    pub loc: [f32; 3],
    pub channels: Vec<PoseChannel>,
}
impl Object {
    fn empty(name: &str) -> Self {
        Self { name: name.into(), idtype: "OB".into(), loc: [0.0; 3], channels: Vec::new() }
    }
    fn armature(name: &str) -> Self {
        Self {
            name: name.into(), idtype: "OB".into(), loc: [0.0; 3],
            channels: vec![PoseChannel::new("BoneA"), PoseChannel::new("BoneB")],
        }
    }
    fn bone(&self, name: &str) -> &PoseChannel {
        self.channels.iter().find(|c| c.name == name).unwrap()
    }
    fn bone_mut(&mut self, name: &str) -> &mut PoseChannel {
        self.channels.iter_mut().find(|c| c.name == name).unwrap()
    }
}

pub fn get_best_pose_slot_for_id<'a>(object: &Object, action: &'a Action) -> &'a Slot {
    // Upstream pose.cc: generic_slot_for_autoassign(id, action, ""), falling
    // back to slot 0. With no last-used identifier that means: exact match
    // on the ID name (2-char type prefix + name) if suitable, else a lone
    // untyped slot, else nothing (hence slot 0). It does NOT pick a slot
    // merely for sharing the object's ID type -- that would hand another
    // object's slot (here obj_empty's) to obj_armature_a.
    let id_name = format!("{}{}", object.idtype, object.name);
    if let Some(slot) = action.slots.iter().find(|s| {
        s.identifier == id_name && (s.idtype.is_empty() || s.idtype == object.idtype)
    }) {
        return slot;
    }
    if action.slots.len() == 1 && action.slots[0].idtype.is_empty() {
        return &action.slots[0];
    }
    &action.slots[0]
}

fn normalize_quat(mut q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len > 0.0 { for v in &mut q { *v /= len; } }
    q
}
fn euler_to_quat(e: [f32; 3]) -> [f32; 4] {
    let (sx, cx) = ((e[0] / 2.0).sin(), (e[0] / 2.0).cos());
    let (sy, cy) = ((e[1] / 2.0).sin(), (e[1] / 2.0).cos());
    let (sz, cz) = ((e[2] / 2.0).sin(), (e[2] / 2.0).cos());
    normalize_quat([
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ])
}
fn quat_to_euler(q: [f32; 4]) -> [f32; 3] {
    let [w, x, y, z] = normalize_quat(q);
    let ey = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0).asin();
    [
        (2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y)),
        ey,
        (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)),
    ]
}
fn axis_angle_to_quat(aa: [f32; 4]) -> [f32; 4] {
    let len = (aa[1] * aa[1] + aa[2] * aa[2] + aa[3] * aa[3]).sqrt();
    if len == 0.0 { return [1.0, 0.0, 0.0, 0.0]; }
    let s = (aa[0] / 2.0).sin() / len;
    normalize_quat([(aa[0] / 2.0).cos(), aa[1] * s, aa[2] * s, aa[3] * s])
}
fn quat_to_axis_angle(q: [f32; 4]) -> [f32; 4] {
    let [w, x, y, z] = normalize_quat(q);
    let angle = 2.0 * w.clamp(-1.0, 1.0).acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-6 { [angle, 1.0, 0.0, 0.0] } else { [angle, x / s, y / s, z / s] }
}
fn channel_quat(channel: &PoseChannel) -> [f32; 4] {
    match channel.rotmode {
        ROT_MODE_QUAT => normalize_quat(channel.rot_quat),
        ROT_MODE_AXISANGLE => axis_angle_to_quat(channel.rot_axis_angle),
        _ => euler_to_quat(channel.rot_euler),
    }
}
fn set_channel_quat(channel: &mut PoseChannel, quat: [f32; 4]) {
    channel.rot_quat = quat;
    match channel.rotmode {
        ROT_MODE_AXISANGLE => channel.rot_axis_angle = quat_to_axis_angle(quat),
        mode if mode >= ROT_MODE_EUL => channel.rot_euler = quat_to_euler(quat),
        _ => {}
    }
}

fn apply_fcurves(object: &mut Object, fcurves: &[FCurve], blend_factor: f32) {
    // Rotation curves grouped by path.
    let mut rotation_paths: Vec<String> = Vec::new();
    for fcu in fcurves {
        if fcu.property().starts_with("rotation") && !rotation_paths.contains(&fcu.rna_path) {
            rotation_paths.push(fcu.rna_path.clone());
        }
    }
    for path in &rotation_paths {
        let group: Vec<&FCurve> = fcurves.iter()
            .filter(|f| &f.rna_path == path && !f.runtime_skip).collect();
        if group.is_empty() { continue; }
        let Some(bone_name) = group[0].bone_name().map(|n| n.to_string()) else { continue };
        let property = group[0].property().to_string();
        let fcurve_mode = match property.as_str() {
            "rotation_quaternion" => ROT_MODE_QUAT,
            "rotation_axis_angle" => ROT_MODE_AXISANGLE,
            _ => ROT_MODE_EUL,
        };
        let channel = object.bone_mut(&bone_name);
        let same_mode = fcurve_mode == channel.rotmode
            || (fcurve_mode >= ROT_MODE_EUL && channel.rotmode >= ROT_MODE_EUL);
        if same_mode && fcurve_mode != ROT_MODE_QUAT {
            for fcu in &group {
                let target: &mut [f32] = match property.as_str() {
                    "rotation_euler" => &mut channel.rot_euler[..],
                    _ => &mut channel.rot_axis_angle[..],
                };
                let i = fcu.array_index as usize;
                if i < target.len() {
                    target[i] += blend_factor * (fcu.value - target[i]);
                }
            }
        } else {
            let mut values = [0.0f32; 4];
            if fcurve_mode == ROT_MODE_QUAT { values[0] = 1.0; }
            for fcu in &group {
                if (0..4).contains(&fcu.array_index) {
                    values[fcu.array_index as usize] = fcu.value;
                }
            }
            let goal = match fcurve_mode {
                ROT_MODE_QUAT => normalize_quat(values),
                ROT_MODE_AXISANGLE => axis_angle_to_quat(values),
                _ => euler_to_quat([values[0], values[1], values[2]]),
            };
            let current = channel_quat(channel);
            let dot: f32 = current.iter().zip(goal.iter()).map(|(a, b)| a * b).sum();
            let sign = if dot < 0.0 { -1.0 } else { 1.0 };
            let mut blended = [0.0; 4];
            for i in 0..4 {
                blended[i] = current[i] + blend_factor * (sign * goal[i] - current[i]);
            }
            set_channel_quat(channel, normalize_quat(blended));
        }
    }
    for fcu in fcurves {
        if fcu.runtime_skip || rotation_paths.contains(&fcu.rna_path) {
            continue;
        }
        match fcu.bone_name() {
            Some(bone) => {
                let bone = bone.to_string();
                let channel = object.bone_mut(&bone);
                if fcu.property() == "location" {
                    let i = fcu.array_index as usize;
                    channel.loc[i] += blend_factor * (fcu.value - channel.loc[i]);
                }
            }
            None => {
                if fcu.property() == "location" {
                    let i = fcu.array_index as usize;
                    object.loc[i] += blend_factor * (fcu.value - object.loc[i]);
                }
            }
        }
    }
}

pub fn pose_apply_action_all_bones(object: &mut Object, action: &Action, slot: i32) {
    let fcurves = action.fcurves_by_slot.get(&slot).cloned().unwrap_or_default();
    apply_fcurves(object, &fcurves, 1.0);
}
pub fn pose_apply_action_blend_all_bones(
    object: &mut Object, action: &Action, slot: i32, blend_factor: f32,
) {
    let fcurves = action.fcurves_by_slot.get(&slot).cloned().unwrap_or_default();
    apply_fcurves(object, &fcurves, blend_factor);
}
pub fn pose_apply_action_blend(
    object: &mut Object, action: &mut Action, slot: i32, blend_factor: f32,
) {
    let selected: Vec<String> = object.channels.iter()
        .filter(|c| c.flag & POSE_SELECTED != 0).map(|c| c.name.clone()).collect();
    let mut modified = Vec::new();
    if let Some(fcurves) = action.fcurves_by_slot.get_mut(&slot) {
        for (i, fcu) in fcurves.iter_mut().enumerate() {
            if let Some(bone) = fcu.bone_name() {
                if !selected.iter().any(|n| n == bone) && !fcu.runtime_skip {
                    fcu.runtime_skip = true;
                    modified.push(i);
                }
            }
        }
    }
    pose_apply_action_blend_all_bones(object, action, slot, blend_factor);
    if let Some(fcurves) = action.fcurves_by_slot.get_mut(&slot) {
        for i in modified {
            fcurves[i].runtime_skip = false;
        }
    }
}
pub fn pose_apply_action(objects: &mut [Object], action: &mut Action, blend_factor: f32) {
    let any_selected = objects.iter().any(|o| {
        o.channels.iter().any(|c| c.flag & POSE_SELECTED != 0)
    });
    for object in objects.iter_mut() {
        let slot = get_best_pose_slot_for_id(object, action).handle;
        if any_selected {
            pose_apply_action_blend(object, action, slot, blend_factor);
        } else {
            pose_apply_action_blend_all_bones(object, action, slot, blend_factor);
        }
    }
}

pub struct Fixture {
    pub action: Action,
    pub obj_empty: Object,
    pub obj_armature_a: Object,
    pub obj_armature_b: Object,
}
impl Fixture {
    fn new() -> Self {
        Self {
            action: Action::default(),
            obj_empty: Object::empty("obj_empty"),
            obj_armature_a: Object::armature("obj_armature_a"),
            obj_armature_b: Object::armature("obj_armature_b"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNEXPECTED: &str =
        "Properties not stored in the pose are expected to not be modified.";

    #[test]
    fn get_best_slot() {
        let mut f = Fixture::new();
        let first = f.action.slot_add();
        let second = f.action.slot_add_for_id(&f.obj_empty.clone());
        assert_eq!(get_best_pose_slot_for_id(&f.obj_empty, &f.action).handle, second);
        assert_eq!(get_best_pose_slot_for_id(&f.obj_armature_a, &f.action).handle, first);
    }

    #[test]
    fn apply_action_object() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        assert_eq!(f.obj_empty.loc[0], 0.0);
        f.action.keyframe_insert(slot, "location", 0, 10.0);
        pose_apply_action_all_bones(&mut f.obj_empty, &f.action, slot);
        assert_eq!(f.obj_empty.loc[0], 10.0);
    }

    #[test]
    fn apply_action_all_bones_single_slot() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        f.action.keyframe_insert(slot, "pose.bones[\"BoneA\"].location", 0, 10.0);
        f.action.keyframe_insert(slot, "pose.bones[\"BoneB\"].location", 1, 5.0);
        f.obj_armature_a.bone_mut("BoneA").loc[1] = 1.0;
        f.obj_armature_a.bone_mut("BoneA").loc[2] = 2.0;
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[0], 10.0);
        assert_eq!(f.obj_armature_a.bone("BoneB").loc[1], 5.0);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[1], 1.0, "{UNEXPECTED}");
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[2], 2.0);
    }

    #[test]
    fn apply_action_all_bones_multiple_slots() {
        let mut f = Fixture::new();
        let slot_a = f.action.slot_add_for_id(&f.obj_armature_a.clone());
        let slot_b = f.action.slot_add_for_id(&f.obj_armature_b.clone());
        f.action.keyframe_insert(slot_a, "pose.bones[\"BoneA\"].location", 0, 5.0);
        f.action.keyframe_insert(slot_a, "pose.bones[\"BoneB\"].location", 0, 5.0);
        f.action.keyframe_insert(slot_b, "pose.bones[\"BoneA\"].location", 1, 10.0);
        f.action.keyframe_insert(slot_b, "pose.bones[\"BoneB\"].location", 1, 10.0);
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot_a);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc, [5.0, 0.0, 0.0]);
        assert_eq!(f.obj_armature_b.bone("BoneA").loc[1], 0.0,
                   "other armature should not be affected yet");
        pose_apply_action_all_bones(&mut f.obj_armature_b, &f.action, slot_b);
        assert_eq!(f.obj_armature_b.bone("BoneB").loc, [0.0, 10.0, 0.0]);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[0], 5.0);
        // Any slot can be applied to any object.
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot_b);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[1],
                   f.obj_armature_b.bone("BoneA").loc[1]);
    }

    #[test]
    fn apply_action_blend_single_slot() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        f.action.keyframe_insert(slot, "pose.bones[\"BoneA\"].location", 0, 10.0);
        f.action.keyframe_insert(slot, "pose.bones[\"BoneB\"].location", 1, 5.0);
        pose_apply_action_blend_all_bones(&mut f.obj_armature_a, &f.action, slot, 1.0);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[0], 10.0);
        assert_eq!(f.obj_armature_a.bone("BoneB").loc[1], 5.0);
        f.obj_armature_a.bone_mut("BoneA").loc[0] = 0.0;
        f.obj_armature_a.bone_mut("BoneB").loc[1] = 0.0;
        pose_apply_action_blend_all_bones(&mut f.obj_armature_a, &f.action, slot, 0.5);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[0], 5.0);
        assert_eq!(f.obj_armature_a.bone("BoneB").loc[1], 2.5);
        f.obj_armature_a.bone_mut("BoneA").loc[0] = 0.0;
        f.obj_armature_a.bone_mut("BoneB").loc[1] = 0.0;
        f.obj_armature_a.bone_mut("BoneA").flag |= POSE_SELECTED;
        pose_apply_action_blend(&mut f.obj_armature_a, &mut f.action, slot, 0.5);
        assert_eq!(f.obj_armature_a.bone("BoneA").loc[0], 5.0);
        assert_eq!(f.obj_armature_a.bone("BoneB").loc[1], 0.0);
    }

    #[test]
    fn apply_action_multiple_objects() {
        let mut f = Fixture::new();
        let slot_a = f.action.slot_add_for_id(&f.obj_armature_a.clone());
        let slot_b = f.action.slot_add_for_id(&f.obj_armature_b.clone());
        f.action.keyframe_insert(slot_a, "pose.bones[\"BoneA\"].location", 0, 5.0);
        f.action.keyframe_insert(slot_b, "pose.bones[\"BoneA\"].location", 0, 10.0);
        let mut objects = vec![f.obj_armature_a.clone(), f.obj_armature_b.clone()];
        pose_apply_action(&mut objects, &mut f.action, 1.0);
        assert_eq!(objects[0].bone("BoneA").loc[0], 5.0);
        assert_eq!(objects[1].bone("BoneA").loc[0], 10.0);
    }

    #[test]
    fn apply_action_multiple_objects_single_slot() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        f.action.keyframe_insert(slot, "pose.bones[\"BoneA\"].location", 0, 7.0);
        let mut objects = vec![f.obj_armature_a.clone(), f.obj_armature_b.clone()];
        pose_apply_action(&mut objects, &mut f.action, 1.0);
        assert_eq!(objects[0].bone("BoneA").loc[0], 7.0);
        assert_eq!(objects[1].bone("BoneA").loc[0], 7.0);
    }

    #[test]
    fn differing_rotation_mode_from_euler() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        // 90 degrees around Z as euler, applied to quaternion channel.
        f.action.keyframe_insert(
            slot, "pose.bones[\"BoneA\"].rotation_euler", 2,
            std::f32::consts::FRAC_PI_2);
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot);
        let quat = f.obj_armature_a.bone("BoneA").rot_quat;
        let expected = (std::f32::consts::FRAC_PI_4).cos();
        assert!((quat[0] - expected).abs() < 1e-5);
        assert!((quat[3] - expected).abs() < 1e-5);
    }

    #[test]
    fn differing_rotation_mode_from_quaternion() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        f.obj_armature_a.bone_mut("BoneA").rotmode = ROT_MODE_EUL;
        let half = (std::f32::consts::FRAC_PI_4).cos();
        f.action.keyframe_insert(slot, "pose.bones[\"BoneA\"].rotation_quaternion", 0, half);
        f.action.keyframe_insert(slot, "pose.bones[\"BoneA\"].rotation_quaternion", 3, half);
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot);
        let euler = f.obj_armature_a.bone("BoneA").rot_euler;
        assert!((euler[2] - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    }

    #[test]
    fn differing_rotation_mode_from_axisangle() {
        let mut f = Fixture::new();
        let slot = f.action.slot_add();
        f.obj_armature_a.bone_mut("BoneA").rotmode = ROT_MODE_EUL;
        f.action.keyframe_insert(
            slot, "pose.bones[\"BoneA\"].rotation_axis_angle", 0,
            std::f32::consts::FRAC_PI_2);
        f.action.keyframe_insert(
            slot, "pose.bones[\"BoneA\"].rotation_axis_angle", 3, 1.0);
        pose_apply_action_all_bones(&mut f.obj_armature_a, &f.action, slot);
        let euler = f.obj_armature_a.bone("BoneA").rot_euler;
        assert!((euler[2] - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    }
}
