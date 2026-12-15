//! Rust equivalent of upstream `pose.cc`: applying pose actions to objects
//! with blending. Stand-ins: pose channels/object transforms are plain
//! data; FCurve paths use the `pose.bones["Name"].prop` form; rotation
//! conversion goes through quaternions with XYZ euler order.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/pose.cc";
pub const ORIGINAL_LINES: u32 = 487;
pub const STATUS: &str = "written-partial: RNA path resolution is a local pose.bones[] parser; euler conversion assumes XYZ order; FCurve evaluation is linear";

// Verified against DNA headers.
pub const POSE_SELECTED: i16 = 1 << 6;
pub const FCURVE_MUTED: i16 = 1 << 4;
pub const AGRP_MUTED: i16 = 1 << 4;
pub const ROT_MODE_QUAT: i16 = 0;
pub const ROT_MODE_EUL: i16 = 1;
pub const ROT_MODE_XYZ: i16 = 1;
pub const ROT_MODE_AXISANGLE: i16 = -1;

use std::collections::{HashMap, HashSet};

pub type SlotHandle = i32;

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i16,
    pub group_muted: bool,
    pub runtime_skip: bool,
    pub keys: Vec<(f32, f32)>,
}
impl FCurve {
    pub fn new(rna_path: &str, array_index: i32, value: f32) -> Self {
        Self {
            rna_path: rna_path.into(), array_index, flag: 0,
            group_muted: false, runtime_skip: false, keys: vec![(1.0, value)],
        }
    }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].0 { return self.keys[0].1; }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].0 {
                let t = (frame - pair[0].0) / (pair[1].0 - pair[0].0);
                return pair[0].1 + t * (pair[1].1 - pair[0].1);
            }
        }
        self.keys[self.keys.len() - 1].1
    }
    /// Bone name from `pose.bones["Name"]...`, if this is a pose-bone curve.
    pub fn bone_name(&self) -> Option<&str> {
        let rest = self.rna_path.strip_prefix("pose.bones[\"")?;
        let end = rest.find('"')?;
        Some(&rest[..end])
    }
    pub fn property_name(&self) -> &str {
        match self.rna_path.rfind('.') {
            Some(pos) => &self.rna_path[pos + 1..],
            None => &self.rna_path,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: SlotHandle,
    pub identifier: String,
    pub idtype: String,
}
#[derive(Clone, Debug, Default)]
pub struct Action {
    pub name: String,
    pub slots: Vec<Slot>,
    pub fcurves_by_slot: HashMap<SlotHandle, Vec<FCurve>>,
}
impl Action {
    pub fn fcurves_for_slot(&self, handle: SlotHandle) -> &[FCurve] {
        self.fcurves_by_slot.get(&handle).map(|v| v.as_slice()).unwrap_or(&[])
    }
    fn fcurves_for_slot_mut(&mut self, handle: SlotHandle) -> &mut [FCurve] {
        self.fcurves_by_slot.get_mut(&handle).map(|v| v.as_mut_slice()).unwrap_or(&mut [])
    }
}

#[derive(Clone, Debug)]
pub struct PoseChannel {
    pub name: String,
    pub flag: i16,
    pub loc: [f32; 3],
    pub scale: [f32; 3],
    pub rot_euler: [f32; 3],
    pub rot_quat: [f32; 4],
    /// [angle, x, y, z]
    pub rot_axis_angle: [f32; 4],
    pub rotmode: i16,
    pub custom: HashMap<String, f32>,
}
impl PoseChannel {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), flag: 0, loc: [0.0; 3], scale: [1.0; 3],
            rot_euler: [0.0; 3], rot_quat: [1.0, 0.0, 0.0, 0.0],
            rot_axis_angle: [0.0, 1.0, 0.0, 0.0], rotmode: ROT_MODE_QUAT,
            custom: HashMap::new(),
        }
    }
    pub fn is_selected(&self) -> bool { self.flag & POSE_SELECTED != 0 }
}

#[derive(Clone, Debug, Default)]
pub struct Pose {
    pub channels: Vec<PoseChannel>,
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub idtype: String,
    pub pose: Option<Pose>,
    pub loc: [f32; 3],
    pub scale: [f32; 3],
    pub rot_euler: [f32; 3],
    pub rot_quat: [f32; 4],
    pub rot_axis_angle: [f32; 4],
    pub rotmode: i16,
    pub custom: HashMap<String, f32>,
}
impl Object {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), idtype: "OB".into(), pose: Some(Pose::default()),
            loc: [0.0; 3], scale: [1.0; 3], rot_euler: [0.0; 3],
            rot_quat: [1.0, 0.0, 0.0, 0.0], rot_axis_angle: [0.0, 1.0, 0.0, 0.0],
            rotmode: ROT_MODE_XYZ, custom: HashMap::new(),
        }
    }
    fn channel_mut(&mut self, name: &str) -> Option<&mut PoseChannel> {
        self.pose.as_mut()?.channels.iter_mut().find(|c| c.name == name)
    }
    fn channel(&self, name: &str) -> Option<&PoseChannel> {
        self.pose.as_ref()?.channels.iter().find(|c| c.name == name)
    }
}

fn is_fcurve_evaluatable(fcu: &FCurve) -> bool {
    fcu.flag & FCURVE_MUTED == 0 && !fcu.runtime_skip && !fcu.group_muted
        && !fcu.keys.is_empty()
}

/// Disable (skip) FCurves of unselected bones; returns indices modified.
pub fn pose_apply_disable_fcurves_for_unselected_bones(
    action: &mut Action, slot_handle: SlotHandle, selected_bone_names: &HashSet<String>,
) -> Vec<usize> {
    let mut modified = Vec::new();
    for (i, fcu) in action.fcurves_for_slot_mut(slot_handle).iter_mut().enumerate() {
        if let Some(bone) = fcu.bone_name() {
            if !selected_bone_names.contains(bone) {
                if !fcu.runtime_skip {
                    modified.push(i);
                }
                fcu.runtime_skip = true;
            }
        }
    }
    modified
}

pub fn pose_apply_restore_fcurves(
    action: &mut Action, slot_handle: SlotHandle, modified: &[usize],
) {
    for &i in modified {
        if let Some(fcu) = action.fcurves_for_slot_mut(slot_handle).get_mut(i) {
            fcu.runtime_skip = false;
        }
    }
}

// ---- Rotation math stand-ins ----
fn normalize_quat(mut q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len > 0.0 {
        for v in &mut q { *v /= len; }
    }
    q
}
fn euler_xyz_to_quat(euler: [f32; 3]) -> [f32; 4] {
    let (sx, cx) = ((euler[0] / 2.0).sin(), (euler[0] / 2.0).cos());
    let (sy, cy) = ((euler[1] / 2.0).sin(), (euler[1] / 2.0).cos());
    let (sz, cz) = ((euler[2] / 2.0).sin(), (euler[2] / 2.0).cos());
    // XYZ intrinsic order.
    normalize_quat([
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ])
}
fn quat_to_euler_xyz(q: [f32; 4]) -> [f32; 3] {
    let [w, x, y, z] = normalize_quat(q);
    let sin_y = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let ey = sin_y.asin();
    let (ex, ez) = if ey.cos().abs() > 1e-6 {
        ((2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y)),
         (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)))
    } else {
        ((2.0 * (w * x - y * z)).atan2(1.0 - 2.0 * (x * x + z * z)), 0.0)
    };
    [ex, ey, ez]
}
fn axis_angle_to_quat(axis_angle: [f32; 4]) -> [f32; 4] {
    let [angle, x, y, z] = axis_angle;
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let s = (angle / 2.0).sin() / len;
    normalize_quat([(angle / 2.0).cos(), x * s, y * s, z * s])
}
fn quat_to_axis_angle(q: [f32; 4]) -> [f32; 4] {
    let [w, x, y, z] = normalize_quat(q);
    let angle = 2.0 * w.clamp(-1.0, 1.0).acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-6 {
        [angle, 1.0, 0.0, 0.0]
    } else {
        [angle, x / s, y / s, z / s]
    }
}
fn interp_quat(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    // Nlerp with hemisphere correction (upstream slerp stand-in).
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = a[i] + t * (sign * b[i] - a[i]);
    }
    normalize_quat(out)
}

fn rotation_mode_is_euler(mode: i16) -> bool { mode >= ROT_MODE_EUL }

fn rotation_mode_from_path(path: &str) -> Option<i16> {
    if path.ends_with("rotation_quaternion") {
        Some(ROT_MODE_QUAT)
    } else if path.ends_with("rotation_axis_angle") {
        Some(ROT_MODE_AXISANGLE)
    } else if path.ends_with("rotation_euler") {
        Some(ROT_MODE_EUL)
    } else {
        None
    }
}
fn is_rotation_path(path: &str) -> bool {
    rotation_mode_from_path(path).is_some()
}

/// A transform target: either a pose channel or the object itself.
enum Target<'a> {
    Channel(&'a mut PoseChannel),
    Object(&'a mut Object),
}
impl Target<'_> {
    fn rotmode(&self) -> i16 {
        match self {
            Target::Channel(c) => c.rotmode,
            Target::Object(o) => o.rotmode,
        }
    }
    fn current_quat(&self) -> [f32; 4] {
        let (mode, euler, quat, axis_angle) = match self {
            Target::Channel(c) => (c.rotmode, c.rot_euler, c.rot_quat, c.rot_axis_angle),
            Target::Object(o) => (o.rotmode, o.rot_euler, o.rot_quat, o.rot_axis_angle),
        };
        match mode {
            ROT_MODE_QUAT => normalize_quat(quat),
            ROT_MODE_AXISANGLE => axis_angle_to_quat(axis_angle),
            _ => euler_xyz_to_quat(euler),
        }
    }
    fn set_quat(&mut self, quat: [f32; 4]) {
        let mode = self.rotmode();
        match self {
            Target::Channel(c) => {
                c.rot_quat = quat;
                if mode == ROT_MODE_AXISANGLE {
                    c.rot_axis_angle = quat_to_axis_angle(quat);
                } else if rotation_mode_is_euler(mode) {
                    c.rot_euler = quat_to_euler_xyz(quat);
                }
            }
            Target::Object(o) => {
                o.rot_quat = quat;
                if mode == ROT_MODE_AXISANGLE {
                    o.rot_axis_angle = quat_to_axis_angle(quat);
                } else if rotation_mode_is_euler(mode) {
                    o.rot_euler = quat_to_euler_xyz(quat);
                }
            }
        }
    }
    fn read_component(&self, property: &str, index: i32) -> Option<f32> {
        let i = index as usize;
        let (loc, scale, euler, quat, axis_angle, custom) = match self {
            Target::Channel(c) => (c.loc, c.scale, c.rot_euler, c.rot_quat,
                                   c.rot_axis_angle, &c.custom),
            Target::Object(o) => (o.loc, o.scale, o.rot_euler, o.rot_quat,
                                  o.rot_axis_angle, &o.custom),
        };
        match property {
            "location" => loc.get(i).copied(),
            "scale" => scale.get(i).copied(),
            "rotation_euler" => euler.get(i).copied(),
            "rotation_quaternion" => quat.get(i).copied(),
            "rotation_axis_angle" => axis_angle.get(i).copied(),
            other => {
                let key = other.trim_matches(|c| c == '[' || c == ']' || c == '"');
                custom.get(key).copied()
            }
        }
    }
    fn write_component(&mut self, property: &str, index: i32, value: f32) {
        let i = index as usize;
        let (loc, scale, euler, quat, axis_angle, custom) = match self {
            Target::Channel(c) => (&mut c.loc, &mut c.scale, &mut c.rot_euler,
                                   &mut c.rot_quat, &mut c.rot_axis_angle, &mut c.custom),
            Target::Object(o) => (&mut o.loc, &mut o.scale, &mut o.rot_euler,
                                  &mut o.rot_quat, &mut o.rot_axis_angle, &mut o.custom),
        };
        match property {
            "location" => { if i < 3 { loc[i] = value; } }
            "scale" => { if i < 3 { scale[i] = value; } }
            "rotation_euler" => { if i < 3 { euler[i] = value; } }
            "rotation_quaternion" => { if i < 4 { quat[i] = value; } }
            "rotation_axis_angle" => { if i < 4 { axis_angle[i] = value; } }
            other => {
                let key = other.trim_matches(|c| c == '[' || c == ']' || c == '"');
                custom.insert(key.to_string(), value);
            }
        }
    }
}

fn target_for<'a>(object: &'a mut Object, fcu: &FCurve) -> Option<Target<'a>> {
    match fcu.bone_name() {
        Some(bone) => {
            let bone = bone.to_string();
            object.channel_mut(&bone).map(Target::Channel)
        }
        None => Some(Target::Object(object)),
    }
}

fn blend_value(current: f32, fcurve_value: f32, blend_factor: f32, discrete: bool) -> f32 {
    let value = (1.0 - blend_factor) * current + blend_factor * fcurve_value;
    if discrete { value.round() } else { value }
}

fn quaternion_from_fcurves(fcurves: &[&FCurve], eval_time: f32) -> [f32; 4] {
    let mut quat = [1.0, 0.0, 0.0, 0.0];
    for fcu in fcurves {
        if (0..4).contains(&fcu.array_index) {
            quat[fcu.array_index as usize] = fcu.evaluate(eval_time);
        }
    }
    if fcurves.len() < 4 {
        quat = normalize_quat(quat);
    }
    quat
}

fn blend_rotation_with_conversion(
    target: &mut Target, rotation_fcurves: &[&FCurve],
    fcurve_rotation_mode: i16, eval_time: f32, blend_factor: f32,
) {
    let mut values = [0.0f32; 4];
    if fcurve_rotation_mode == ROT_MODE_QUAT {
        values[0] = 1.0;
    }
    for fcu in rotation_fcurves {
        if (0..4).contains(&fcu.array_index) {
            values[fcu.array_index as usize] = fcu.evaluate(eval_time);
        }
    }
    let fcurve_quat = match fcurve_rotation_mode {
        ROT_MODE_QUAT => normalize_quat(values),
        ROT_MODE_AXISANGLE => axis_angle_to_quat(values),
        _ => euler_xyz_to_quat([values[0], values[1], values[2]]),
    };
    let blended = interp_quat(target.current_quat(), fcurve_quat, blend_factor);
    target.set_quat(blended);
}

fn blend_in_fcurves(
    object: &mut Object, fcurves: &[FCurve], eval_time: f32, blend_factor: f32,
) {
    // Group rotation curves by path first.
    let mut rotation_groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, fcu) in fcurves.iter().enumerate() {
        if !is_fcurve_evaluatable(fcu) || !is_rotation_path(&fcu.rna_path) {
            continue;
        }
        match rotation_groups.iter_mut().find(|(path, _)| path == &fcu.rna_path) {
            Some((_, indices)) => indices.push(i),
            None => rotation_groups.push((fcu.rna_path.clone(), vec![i])),
        }
    }
    let rotation_paths: HashSet<String> =
        rotation_groups.iter().map(|(path, _)| path.clone()).collect();
    for (path, indices) in &rotation_groups {
        let group: Vec<&FCurve> = indices.iter().map(|&i| &fcurves[i]).collect();
        let fcurve_mode = rotation_mode_from_path(path).unwrap();
        let Some(mut target) = target_for(object, group[0]) else { continue };
        let target_mode = target.rotmode();
        if fcurve_mode == target_mode
            || (rotation_mode_is_euler(fcurve_mode) && rotation_mode_is_euler(target_mode)) {
            if fcurve_mode == ROT_MODE_QUAT {
                let current = target.current_quat();
                let goal = quaternion_from_fcurves(&group, eval_time);
                target.set_quat(interp_quat(current, goal, blend_factor));
            } else {
                let property = group[0].property_name().to_string();
                for fcu in &group {
                    if let Some(current) = target.read_component(&property, fcu.array_index) {
                        let value = blend_value(
                            current, fcu.evaluate(eval_time), blend_factor, false);
                        target.write_component(&property, fcu.array_index, value);
                    }
                }
            }
        } else {
            blend_rotation_with_conversion(
                &mut target, &group, fcurve_mode, eval_time, blend_factor);
        }
    }
    for fcu in fcurves {
        if !is_fcurve_evaluatable(fcu) || rotation_paths.contains(&fcu.rna_path) {
            continue;
        }
        let property = fcu.property_name().to_string();
        let Some(mut target) = target_for(object, fcu) else { continue };
        let discrete = property.starts_with('[');
        match target.read_component(&property, fcu.array_index) {
            Some(current) => {
                let value = blend_value(
                    current, fcu.evaluate(eval_time), blend_factor, discrete);
                target.write_component(&property, fcu.array_index, value);
            }
            None => {
                target.write_component(&property, fcu.array_index, fcu.evaluate(eval_time));
            }
        }
    }
}

fn blend_in_action(
    object: &mut Object, action: &Action, slot_handle: SlotHandle,
    eval_time: f32, blend_factor: f32,
) {
    let fcurves = action.fcurves_for_slot(slot_handle).to_vec();
    blend_in_fcurves(object, &fcurves, eval_time, blend_factor);
}

/// Apply to selected bones only (unselected bones' curves are skipped).
fn pose_apply_selected(
    object: &mut Object, action: &mut Action, slot_handle: SlotHandle,
    eval_time: f32, blend_factor: f32,
) {
    if object.pose.is_none() || action.slots.is_empty() {
        return;
    }
    let selected: HashSet<String> = object.pose.as_ref().unwrap().channels.iter()
        .filter(|c| c.is_selected()).map(|c| c.name.clone()).collect();
    let modified = pose_apply_disable_fcurves_for_unselected_bones(
        action, slot_handle, &selected);
    blend_in_action(object, action, slot_handle, eval_time, blend_factor);
    pose_apply_restore_fcurves(action, slot_handle, &modified);
}

pub fn pose_apply_action_all_bones(
    object: &mut Object, action: &Action, slot_handle: SlotHandle, eval_time: f32,
) {
    blend_in_action(object, action, slot_handle, eval_time, 1.0);
}

pub fn pose_apply_action_blend(
    object: &mut Object, action: &mut Action, slot_handle: SlotHandle,
    eval_time: f32, blend_factor: f32,
) {
    pose_apply_selected(object, action, slot_handle, eval_time, blend_factor);
}

pub fn pose_apply_action_blend_all_bones(
    object: &mut Object, action: &Action, slot_handle: SlotHandle,
    eval_time: f32, blend_factor: f32,
) {
    blend_in_action(object, action, slot_handle, eval_time, blend_factor);
}

pub fn any_bone_selected(objects: &[Object]) -> bool {
    objects.iter().any(|object| {
        object.pose.as_ref().map(|pose| {
            pose.channels.iter().any(|c| c.is_selected())
        }).unwrap_or(false)
    })
}

/// Best slot for an ID: suitable by type/identifier prefix, else the first.
pub fn get_best_pose_slot_for_id<'a>(object: &Object, action: &'a Action) -> &'a Slot {
    debug_assert!(!action.slots.is_empty());
    action.slots.iter()
        .find(|s| s.idtype == object.idtype
            || s.identifier.starts_with(&object.idtype))
        .unwrap_or(&action.slots[0])
}

pub fn pose_apply_action(
    objects: &mut [Object], action: &mut Action, eval_time: f32, blend_factor: f32,
) {
    if action.slots.is_empty() {
        return;
    }
    let selected_mode = any_bone_selected(objects);
    for object in objects.iter_mut() {
        let slot_handle = get_best_pose_slot_for_id(object, action).handle;
        if selected_mode {
            pose_apply_action_blend(object, action, slot_handle, eval_time, blend_factor);
        } else {
            pose_apply_action_blend_all_bones(
                object, action, slot_handle, eval_time, blend_factor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig(selected: bool) -> Object {
        let mut object = Object::new("OBRig");
        let mut hand = PoseChannel::new("Hand");
        if selected { hand.flag |= POSE_SELECTED; }
        let foot = PoseChannel::new("Foot");
        object.pose = Some(Pose { channels: vec![hand, foot] });
        object
    }
    fn action() -> Action {
        let mut action = Action {
            name: "Pose".into(),
            slots: vec![Slot { handle: 1, identifier: "OBSlot".into(), idtype: "OB".into() }],
            ..Action::default()
        };
        action.fcurves_by_slot.insert(1, vec![
            FCurve::new("pose.bones[\"Hand\"].location", 0, 2.0),
            FCurve::new("pose.bones[\"Foot\"].location", 0, 4.0),
        ]);
        action
    }

    #[test]
    fn apply_all_bones_and_blend() {
        let mut object = rig(false);
        let action = action();
        pose_apply_action_blend_all_bones(&mut object, &action, 1, 1.0, 0.5);
        assert_eq!(object.channel("Hand").unwrap().loc[0], 1.0);
        assert_eq!(object.channel("Foot").unwrap().loc[0], 2.0);
        pose_apply_action_all_bones(&mut object, &action, 1, 1.0);
        assert_eq!(object.channel("Hand").unwrap().loc[0], 2.0);
    }

    #[test]
    fn selected_only_when_any_selected() {
        let mut objects = vec![rig(true)];
        let mut action = action();
        pose_apply_action(&mut objects, &mut action, 1.0, 1.0);
        assert_eq!(objects[0].channel("Hand").unwrap().loc[0], 2.0);
        assert_eq!(objects[0].channel("Foot").unwrap().loc[0], 0.0);
        // Skip flags are restored after applying.
        assert!(action.fcurves_for_slot(1).iter().all(|f| !f.runtime_skip));
    }

    #[test]
    fn rotation_mode_conversion() {
        // Euler Z 90° curve applied to a quaternion-mode channel.
        let mut object = rig(false);
        let mut action = action();
        action.fcurves_by_slot.insert(1, vec![
            FCurve::new("pose.bones[\"Hand\"].rotation_euler", 2,
                        std::f32::consts::FRAC_PI_2),
        ]);
        pose_apply_action_blend_all_bones(&mut object, &action, 1, 1.0, 1.0);
        let quat = object.channel("Hand").unwrap().rot_quat;
        let expected = (std::f32::consts::FRAC_PI_4).cos();
        assert!((quat[0] - expected).abs() < 1e-5);
        assert!((quat[3] - expected).abs() < 1e-5);
    }

    #[test]
    fn best_slot_fallback() {
        let object = rig(false);
        let mut action = action();
        action.slots = vec![
            Slot { handle: 1, identifier: "MASlot".into(), idtype: "MA".into() },
            Slot { handle: 2, identifier: "OBSlot".into(), idtype: "OB".into() },
        ];
        assert_eq!(get_best_pose_slot_for_id(&object, &action).handle, 2);
        action.slots.truncate(1);
        assert_eq!(get_best_pose_slot_for_id(&object, &action).handle, 1);
    }

    #[test]
    fn muted_and_group_muted_skipped() {
        let mut object = rig(false);
        let mut action = action();
        action.fcurves_by_slot.get_mut(&1).unwrap()[0].flag = FCURVE_MUTED;
        action.fcurves_by_slot.get_mut(&1).unwrap()[1].group_muted = true;
        pose_apply_action_all_bones(&mut object, &action, 1, 1.0);
        assert_eq!(object.channel("Hand").unwrap().loc[0], 0.0);
        assert_eq!(object.channel("Foot").unwrap().loc[0], 0.0);
    }
}
