//! Pose sliding: push / relax / breakdown / blend-to-neighbour /
//! blend-with-rest slider operators over keyframed bone channels, plus
//! pose propagation to other keyframes. F-Curves are stand-in keyframe
//! lists evaluated linearly; slider UI, RNA, auto-keying and notifiers
//! are recorded as actions.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_slide.cc";
pub const ORIGINAL_LINES: u32 = 1781;
pub const STATUS: &str = "written-partial: F-Curve evaluation reduced to linear keyframe interpolation (no Bezier/NLA remapping), slider UI/RNA/auto-keyframe execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagGeometry(String),
    NotifyPose(String),
    NotifyKeyframe,
    InsertKeyframe { bone: String, frame: f32 },
    SliderCreate,
    SliderDestroy,
    HeaderText(String),
    ReportError(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideMode { Push, Relax, Breakdown, Blend, BlendRest }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels { All, Location, Rotation, Scale, BendyBone, CustomProps }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropagateMode {
    NextKey, LastKey, BeforeFrame, BeforeEnd, SelectedKeys, SelectedMarkers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxisMutable(pub u8);
impl AxisMutable {
    pub const ALL: Self = Self(0b111);
    pub const X: Self = Self(0b001);
    pub const Y: Self = Self(0b010);
    pub const Z: Self = Self(0b100);
    pub fn allows(self, axis: usize) -> bool { self.0 & (1 << axis) != 0 }
    pub fn toggled(self, axis: usize) -> Self { Self(self.0 ^ (1 << axis)) }
}

#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub data_path: String,
    pub array_index: usize,
    /// (frame, value, selected)
    pub keys: Vec<(f32, f32, bool)>,
}
impl FCurve {
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        let mut keys = self.keys.clone();
        keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if frame <= keys[0].0 { return keys[0].1; }
        if frame >= keys[keys.len() - 1].0 { return keys[keys.len() - 1].1; }
        for pair in keys.windows(2) {
            let (f0, v0, _) = pair[0];
            let (f1, v1, _) = pair[1];
            if frame >= f0 && frame <= f1 {
                let t = if (f1 - f0).abs() < 1e-6 { 0.0 } else { (frame - f0) / (f1 - f0) };
                return v0 + (v1 - v0) * t;
            }
        }
        keys[keys.len() - 1].1
    }
    pub fn key_frames(&self) -> Vec<f32> { self.keys.iter().map(|k| k.0).collect() }
    pub fn set_key(&mut self, frame: f32, value: f32) {
        if let Some(key) = self.keys.iter_mut().find(|k| (k.0 - frame).abs() < 1e-4) {
            key.1 = value;
        } else {
            self.keys.push((frame, value, false));
            self.keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
}

pub fn fcurves_filtered_by_path<'a>(fcurves: &'a [FCurve], path: &str) -> Vec<&'a FCurve> {
    fcurves.iter().filter(|f| f.data_path == path).collect()
}

#[derive(Clone, Debug)]
pub struct SlideBone {
    pub name: String,
    pub selected: bool,
    pub location: [f32; 3],
    pub quat: [f32; 4],
    pub euler: [f32; 3],
    pub scale: [f32; 3],
    pub bbone: [f32; 4], // ease in/out, roll in/out stand-ins
    pub custom_props: HashMap<String, f32>,
    pub fcurves: Vec<FCurve>,
    pub locked_location: [bool; 3],
    pub locked_rotation: [bool; 3],
    pub locked_scale: [bool; 3],
}
impl SlideBone {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), selected: true, location: [0.0; 3],
               quat: [1.0, 0.0, 0.0, 0.0], euler: [0.0; 3], scale: [1.0; 3],
               bbone: [0.0; 4], custom_props: HashMap::new(), fcurves: Vec::new(),
               locked_location: [false; 3], locked_rotation: [false; 3],
               locked_scale: [false; 3] }
    }
    fn path(&self, property: &str) -> String {
        format!("pose.bones[\"{}\"].{property}", self.name)
    }
    /// Values of a property at a frame: F-Curve values where animated,
    /// current values elsewhere.
    pub fn property_at(&self, property: &str, frame: f32, current: &[f32]) -> Vec<f32> {
        let mut values = current.to_vec();
        for fcurve in fcurves_filtered_by_path(&self.fcurves, &self.path(property)) {
            if fcurve.array_index < values.len() {
                values[fcurve.array_index] = fcurve.evaluate(frame);
            }
        }
        values
    }
}

#[derive(Clone, Debug)]
pub struct SlideObject {
    pub name: String,
    pub in_pose_mode: bool,
    pub bones: Vec<SlideBone>,
}

#[derive(Clone, Debug)]
pub struct ObjectFrameRange {
    pub object_name: String,
    pub prev_frame: f32,
    pub next_frame: f32,
}

#[derive(Clone, Debug)]
pub struct PoseSlideOp {
    pub mode: SlideMode,
    pub channels: Channels,
    pub axis_mutability: AxisMutable,
    pub factor: f32,
    pub current_frame: f32,
    pub prev_frame: f32,
    pub next_frame: f32,
    pub ranges: Vec<ObjectFrameRange>,
    /// Snapshot of bone state at invoke, for reset/cancel.
    pub initial: Vec<Vec<SlideBone>>,
    pub autokey: bool,
}

pub fn pose_slide_poll(objects: &[SlideObject], in_object_mode: bool) -> bool {
    !in_object_mode && objects.iter().any(|o| o.in_pose_mode
        && o.bones.iter().any(|b| b.selected && !b.fcurves.is_empty()))
}

/// Previous/next keyframe around `current` across selected bones.
pub fn frame_range(objects: &[SlideObject], current: f32) -> (f32, f32) {
    let mut prev = f32::NEG_INFINITY;
    let mut next = f32::INFINITY;
    for bone in objects.iter().flat_map(|o| &o.bones).filter(|b| b.selected) {
        for fcurve in &bone.fcurves {
            for frame in fcurve.key_frames() {
                if frame < current - 1e-4 { prev = prev.max(frame); }
                if frame > current + 1e-4 { next = next.min(frame); }
            }
        }
    }
    (if prev.is_finite() { prev } else { current },
     if next.is_finite() { next } else { current })
}

impl PoseSlideOp {
    pub fn init(mode: SlideMode, channels: Channels, axis: AxisMutable, factor: f32,
                current_frame: f32, objects: &[SlideObject], autokey: bool) -> Self {
        let (prev_frame, next_frame) = frame_range(objects, current_frame);
        Self {
            mode, channels, axis_mutability: axis, factor, current_frame,
            prev_frame, next_frame,
            ranges: objects.iter().map(|o| ObjectFrameRange {
                object_name: o.name.clone(), prev_frame, next_frame }).collect(),
            initial: objects.iter().map(|o| o.bones.clone()).collect(),
            autokey,
        }
    }
    pub fn frame_range_for(&self, object_name: &str) -> Option<(f32, f32)> {
        self.ranges.iter().find(|r| r.object_name == object_name)
            .map(|r| (r.prev_frame, r.next_frame))
    }
    fn current_frame_factor(&self) -> f32 {
        let span = self.next_frame - self.prev_frame;
        if span.abs() < 1e-6 { 0.5 } else { (self.current_frame - self.prev_frame) / span }
    }
    pub fn reset(&self, objects: &mut [SlideObject]) {
        for (object, initial) in objects.iter_mut().zip(&self.initial) {
            object.bones = initial.clone();
        }
    }
    pub fn status_text(&self) -> String {
        let mode = match self.mode {
            SlideMode::Push => "Push", SlideMode::Relax => "Relax",
            SlideMode::Breakdown => "Breakdown", SlideMode::Blend => "Blend to Neighbor",
            SlideMode::BlendRest => "Blend with Rest",
        };
        let channels = match self.channels {
            Channels::All => "All", Channels::Location => "Location",
            Channels::Rotation => "Rotation", Channels::Scale => "Scale",
            Channels::BendyBone => "Bendy Bone", Channels::CustomProps => "Custom Properties",
        };
        format!("{mode}: {:.0}%  [{channels}]  (G/R/S/B/C channels, X/Y/Z axis lock)",
                self.factor * 100.0)
    }
    pub fn toggle_channels(&mut self, channels: Channels) {
        self.channels = if self.channels == channels { Channels::All } else { channels };
    }
    pub fn toggle_axis(&mut self, axis: usize) {
        self.axis_mutability = self.axis_mutability.toggled(axis);
        if self.axis_mutability.0 == 0 {
            self.axis_mutability = AxisMutable::ALL;
        }
    }
}

fn interpolated(prev: &[f32], next: &[f32], factor: f32) -> Vec<f32> {
    prev.iter().zip(next).map(|(a, b)| a + (b - a) * factor).collect()
}

/// Core slide math for one linear property, per mode. `base` is the
/// invoke-time value; prev/next are keyframe values.
pub fn slide_values(mode: SlideMode, factor: f32, current_frame_factor: f32,
                    base: &[f32], prev: &[f32], next: &[f32]) -> Vec<f32> {
    match mode {
        SlideMode::Push | SlideMode::Relax => {
            let breakdown = interpolated(prev, next, current_frame_factor);
            let sign = if mode == SlideMode::Relax { 1.0 } else { -1.0 };
            interpolated(base, &breakdown, factor * sign)
        }
        SlideMode::Breakdown => interpolated(prev, next, factor),
        SlideMode::Blend => {
            let blend_factor = ((factor - 0.5) * 2.0).abs();
            if factor < 0.5 {
                interpolated(base, prev, blend_factor)
            } else {
                interpolated(base, next, blend_factor)
            }
        }
        SlideMode::BlendRest => base.to_vec(),
    }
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

fn apply_linear(op: &PoseSlideOp, bone: &mut SlideBone, initial: &SlideBone,
                property: &str, get: fn(&SlideBone) -> Vec<f32>,
                set: fn(&mut SlideBone, &[f32]), locked: [bool; 3]) {
    let base = get(initial);
    let prev = initial.property_at(property, op.prev_frame, &base);
    let next = initial.property_at(property, op.next_frame, &base);
    let values = slide_values(op.mode, op.factor, op.current_frame_factor(), &base, &prev, &next);
    let mut current = get(bone);
    for axis in 0..current.len().min(values.len()) {
        if op.axis_mutability.allows(axis) && !locked.get(axis).copied().unwrap_or(false) {
            current[axis] = values[axis];
        }
    }
    set(bone, &current);
}

fn apply_quat(op: &PoseSlideOp, bone: &mut SlideBone, initial: &SlideBone) {
    let prev = initial.property_at("rotation_quaternion", op.prev_frame, &initial.quat);
    let next = initial.property_at("rotation_quaternion", op.next_frame, &initial.quat);
    let to_quat = |v: &[f32]| [v[0], v[1], v[2], v[3]];
    bone.quat = match op.mode {
        SlideMode::Push | SlideMode::Relax => {
            let breakdown = quat_slerp(to_quat(&prev), to_quat(&next), op.current_frame_factor());
            let sign = if op.mode == SlideMode::Relax { 1.0 } else { -1.0 };
            quat_slerp(initial.quat, breakdown, op.factor * sign)
        }
        SlideMode::Breakdown => quat_slerp(to_quat(&prev), to_quat(&next), op.factor),
        SlideMode::Blend => {
            let blend_factor = ((op.factor - 0.5) * 2.0).abs();
            let target = if op.factor < 0.5 { to_quat(&prev) } else { to_quat(&next) };
            quat_slerp(initial.quat, target, blend_factor)
        }
        SlideMode::BlendRest => quat_slerp(initial.quat, [1.0, 0.0, 0.0, 0.0], op.factor),
    };
}

fn apply_rest(op: &PoseSlideOp, bone: &mut SlideBone, initial: &SlideBone) {
    let blend = |current: [f32; 3], rest: [f32; 3], locked: [bool; 3]| {
        let mut out = current;
        for axis in 0..3 {
            if op.axis_mutability.allows(axis) && !locked[axis] {
                out[axis] = current[axis] + (rest[axis] - current[axis]) * op.factor;
            }
        }
        out
    };
    if matches!(op.channels, Channels::All | Channels::Location) {
        bone.location = blend(initial.location, [0.0; 3], bone.locked_location);
    }
    if matches!(op.channels, Channels::All | Channels::Scale) {
        bone.scale = blend(initial.scale, [1.0; 3], bone.locked_scale);
    }
    if matches!(op.channels, Channels::All | Channels::Rotation) {
        bone.quat = quat_slerp(initial.quat, [1.0, 0.0, 0.0, 0.0], op.factor);
        bone.euler = blend(initial.euler, [0.0; 3], bone.locked_rotation);
    }
    if matches!(op.channels, Channels::All | Channels::BendyBone) {
        bone.bbone = initial.bbone.map(|v| v * (1.0 - op.factor));
    }
    if matches!(op.channels, Channels::All | Channels::CustomProps) {
        for (name, value) in &mut bone.custom_props {
            if let Some(&initial_value) = initial.custom_props.get(name) {
                *value = initial_value * (1.0 - op.factor);
            }
        }
    }
}

/// Apply the slide at the operator's current factor to all objects.
pub fn slide_apply(op: &PoseSlideOp, objects: &mut [SlideObject], actions: &mut Vec<Action>) {
    for (oi, object) in objects.iter_mut().enumerate() {
        for (bi, bone) in object.bones.iter_mut().enumerate() {
            if !bone.selected { continue; }
            let Some(initial) = op.initial.get(oi).and_then(|b| b.get(bi)) else { continue };
            let initial = initial.clone();
            if op.mode == SlideMode::BlendRest {
                apply_rest(op, bone, &initial);
                continue;
            }
            if matches!(op.channels, Channels::All | Channels::Location) {
                let locked = bone.locked_location;
                apply_linear(op, bone, &initial, "location",
                             |b| b.location.to_vec(),
                             |b, v| b.location = [v[0], v[1], v[2]], locked);
            }
            if matches!(op.channels, Channels::All | Channels::Rotation) {
                apply_quat(op, bone, &initial);
                let locked = bone.locked_rotation;
                apply_linear(op, bone, &initial, "rotation_euler",
                             |b| b.euler.to_vec(),
                             |b, v| b.euler = [v[0], v[1], v[2]], locked);
            }
            if matches!(op.channels, Channels::All | Channels::Scale) {
                let locked = bone.locked_scale;
                apply_linear(op, bone, &initial, "scale",
                             |b| b.scale.to_vec(),
                             |b, v| b.scale = [v[0], v[1], v[2]], locked);
            }
            if matches!(op.channels, Channels::All | Channels::BendyBone) {
                apply_linear(op, bone, &initial, "bbone_easein",
                             |b| b.bbone.to_vec(),
                             |b, v| b.bbone = [v[0], v[1], v[2], v[3]], [false; 3]);
            }
            if matches!(op.channels, Channels::All | Channels::CustomProps) {
                for (name, value) in &mut bone.custom_props {
                    let base = initial.custom_props.get(name).copied().unwrap_or(*value);
                    let path = format!("pose.bones[\"{}\"][\"{name}\"]", bone.name);
                    let prev = initial.fcurves.iter().find(|f| f.data_path == path)
                        .map_or(base, |f| f.evaluate(op.prev_frame));
                    let next = initial.fcurves.iter().find(|f| f.data_path == path)
                        .map_or(base, |f| f.evaluate(op.next_frame));
                    *value = slide_values(op.mode, op.factor, op.current_frame_factor(),
                                          &[base], &[prev], &[next])[0];
                }
            }
        }
        actions.push(Action::TagGeometry(object.name.clone()));
        actions.push(Action::NotifyPose(object.name.clone()));
    }
}

pub fn auto_keyframe(op: &PoseSlideOp, objects: &[SlideObject], actions: &mut Vec<Action>) {
    if !op.autokey { return; }
    for bone in objects.iter().flat_map(|o| &o.bones).filter(|b| b.selected) {
        actions.push(Action::InsertKeyframe { bone: bone.name.clone(), frame: op.current_frame });
    }
    actions.push(Action::NotifyKeyframe);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideEvent {
    MouseMove, Confirm, Cancel, ToggleLocation, ToggleRotation, ToggleScale,
    ToggleBendy, ToggleCustom, ToggleAxisX, ToggleAxisY, ToggleAxisZ, Reset,
}

pub fn slide_modal(op: &mut PoseSlideOp, objects: &mut [SlideObject], event: SlideEvent,
                   slider_factor: f32, actions: &mut Vec<Action>) -> OpStatus {
    match event {
        SlideEvent::MouseMove => op.factor = slider_factor,
        SlideEvent::ToggleLocation => op.toggle_channels(Channels::Location),
        SlideEvent::ToggleRotation => op.toggle_channels(Channels::Rotation),
        SlideEvent::ToggleScale => op.toggle_channels(Channels::Scale),
        SlideEvent::ToggleBendy => op.toggle_channels(Channels::BendyBone),
        SlideEvent::ToggleCustom => op.toggle_channels(Channels::CustomProps),
        SlideEvent::ToggleAxisX => op.toggle_axis(0),
        SlideEvent::ToggleAxisY => op.toggle_axis(1),
        SlideEvent::ToggleAxisZ => op.toggle_axis(2),
        SlideEvent::Reset => op.factor = 0.0,
        SlideEvent::Confirm => {
            op.factor = slider_factor;
            slide_apply(op, objects, actions);
            auto_keyframe(op, objects, actions);
            actions.push(Action::SliderDestroy);
            return OpStatus::Finished;
        }
        SlideEvent::Cancel => {
            op.reset(objects);
            actions.push(Action::SliderDestroy);
            return OpStatus::Cancelled;
        }
    }
    slide_apply(op, objects, actions);
    actions.push(Action::HeaderText(op.status_text()));
    OpStatus::RunningModal
}

pub fn slide_exec(mode: SlideMode, channels: Channels, axis: AxisMutable, factor: f32,
                  current_frame: f32, objects: &mut [SlideObject], autokey: bool,
                  actions: &mut Vec<Action>) -> OpStatus {
    if !pose_slide_poll(objects, false) && mode != SlideMode::BlendRest {
        return OpStatus::Cancelled;
    }
    let op = PoseSlideOp::init(mode, channels, axis, factor, current_frame, objects, autokey);
    slide_apply(&op, objects, actions);
    auto_keyframe(&op, objects, actions);
    OpStatus::Finished
}

/* Propagate pose to other keyframes. */

pub fn find_next_key(frames: &[f32], current: f32) -> Option<f32> {
    frames.iter().copied().filter(|f| *f > current + 1e-4)
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
}
pub fn find_last_key(frames: &[f32], current: f32) -> Option<f32> {
    frames.iter().copied().filter(|f| *f < current - 1e-4)
        .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
}

pub fn propagate_frames(mode: PropagateMode, key_frames: &[f32], current: f32,
                        selected_keys: &[f32], selected_markers: &[f32],
                        scene_end: f32) -> Vec<f32> {
    let mut frames: Vec<f32> = match mode {
        PropagateMode::NextKey => find_next_key(key_frames, current).into_iter().collect(),
        PropagateMode::LastKey => find_last_key(key_frames, current).into_iter().collect(),
        PropagateMode::BeforeFrame => key_frames.iter().copied()
            .filter(|f| *f < current - 1e-4).collect(),
        PropagateMode::BeforeEnd => key_frames.iter().copied()
            .filter(|f| *f > current + 1e-4 && *f <= scene_end).collect(),
        PropagateMode::SelectedKeys => selected_keys.to_vec(),
        PropagateMode::SelectedMarkers => selected_markers.to_vec(),
    };
    frames.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    frames.dedup();
    frames
}

/// Copy current values of selected bones' animated channels onto the
/// target keyframes.
pub fn propagate_exec(mode: PropagateMode, current_frame: f32, scene_end: f32,
                      selected_markers: &[f32], objects: &mut [SlideObject],
                      actions: &mut Vec<Action>) -> OpStatus {
    let mut changed = false;
    for object in objects.iter_mut() {
        for bone in &mut object.bones {
            if !bone.selected { continue; }
            let current_values: Vec<(String, usize, f32)> = bone.fcurves.iter()
                .map(|f| (f.data_path.clone(), f.array_index, f.evaluate(current_frame)))
                .collect();
            let all_frames: Vec<f32> = bone.fcurves.iter()
                .flat_map(|f| f.key_frames()).collect();
            let selected_keys: Vec<f32> = bone.fcurves.iter()
                .flat_map(|f| f.keys.iter().filter(|k| k.2).map(|k| k.0)).collect();
            let targets = propagate_frames(mode, &all_frames, current_frame,
                                           &selected_keys, selected_markers, scene_end);
            for fcurve in &mut bone.fcurves {
                let Some((_, _, value)) = current_values.iter()
                    .find(|(p, i, _)| *p == fcurve.data_path && *i == fcurve.array_index)
                else { continue };
                for &frame in &targets {
                    fcurve.set_key(frame, *value);
                    changed = true;
                }
            }
        }
        actions.push(Action::NotifyPose(object.name.clone()));
    }
    if changed { actions.push(Action::NotifyKeyframe); }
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
const SLIDE_FLAGS: &[&str] = &["REGISTER", "UNDO", "BLOCKING", "GRAB_CURSOR_X"];
const SLIDE_PROPS: &[&str] = &[
    "factor:float", "channels:enum(ALL,LOC,ROT,SIZE,BBONE,CUSTOM)",
    "axis_lock:enum(ALL,X,Y,Z)", "release_confirm:bool(hidden,skip_save)",
];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "POSE_OT_push", name: "Push Pose from Breakdown", description: "Exaggerate the current pose in regards to the breakdown pose", flags: SLIDE_FLAGS, properties: SLIDE_PROPS },
    OperatorDef { idname: "POSE_OT_relax", name: "Relax Pose to Breakdown", description: "Make the current pose more similar to its breakdown pose", flags: SLIDE_FLAGS, properties: SLIDE_PROPS },
    OperatorDef { idname: "POSE_OT_blend_with_rest", name: "Blend Pose with Rest Pose", description: "Make the current pose more similar to, or further away from, the rest pose", flags: SLIDE_FLAGS, properties: SLIDE_PROPS },
    OperatorDef { idname: "POSE_OT_breakdown", name: "Pose Breakdowner", description: "Create a suitable breakdown pose on the current frame", flags: SLIDE_FLAGS, properties: SLIDE_PROPS },
    OperatorDef { idname: "POSE_OT_blend_to_neighbor", name: "Blend to Neighbor", description: "Blend from current position to previous or next keyframe", flags: SLIDE_FLAGS, properties: SLIDE_PROPS },
    OperatorDef { idname: "POSE_OT_propagate", name: "Propagate Pose", description: "Copy selected aspects of the current pose to subsequent poses already keyframed", flags: &["REGISTER", "UNDO"], properties: &["mode:enum(NEXT_KEY,LAST_KEY,BEFORE_FRAME,BEFORE_END,SELECTED_KEYS,SELECTED_MARKERS)"] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<SlideObject> {
        let mut bone = SlideBone::new("arm");
        bone.location = [5.0, 0.0, 0.0];
        bone.fcurves.push(FCurve {
            data_path: "pose.bones[\"arm\"].location".into(), array_index: 0,
            keys: vec![(1.0, 0.0, false), (11.0, 10.0, false), (21.0, 20.0, true)],
        });
        vec![SlideObject { name: "Rig".into(), in_pose_mode: true, bones: vec![bone] }]
    }

    #[test]
    fn breakdown_and_blend() {
        let mut objects = fixture();
        let mut actions = Vec::new();
        // Breakdown at factor 0.25 between keys 1 and 11 -> 2.5.
        assert_eq!(slide_exec(SlideMode::Breakdown, Channels::Location, AxisMutable::ALL,
                              0.25, 6.0, &mut objects, false, &mut actions), OpStatus::Finished);
        assert_eq!(objects[0].bones[0].location[0], 2.5);
        // Blend fully to next neighbour (factor 1) -> 10.
        objects[0].bones[0].location[0] = 5.0;
        slide_exec(SlideMode::Blend, Channels::Location, AxisMutable::ALL,
                   1.0, 6.0, &mut objects, false, &mut actions);
        assert_eq!(objects[0].bones[0].location[0], 10.0);
    }

    #[test]
    fn relax_push_and_rest() {
        // Breakdown at frame 6 is 5; base 8, relax 1 -> 5, push 1 -> 11.
        assert_eq!(slide_values(SlideMode::Relax, 1.0, 0.5, &[8.0], &[0.0], &[10.0]), [5.0]);
        assert_eq!(slide_values(SlideMode::Push, 1.0, 0.5, &[8.0], &[0.0], &[10.0]), [11.0]);
        let mut objects = fixture();
        objects[0].bones[0].scale = [2.0, 2.0, 2.0];
        let mut actions = Vec::new();
        slide_exec(SlideMode::BlendRest, Channels::All, AxisMutable::ALL,
                   1.0, 6.0, &mut objects, false, &mut actions);
        assert_eq!(objects[0].bones[0].location, [0.0; 3]);
        assert_eq!(objects[0].bones[0].scale, [1.0; 3]);
    }

    #[test]
    fn modal_cancel_restores() {
        let mut objects = fixture();
        let mut op = PoseSlideOp::init(SlideMode::Breakdown, Channels::Location,
                                       AxisMutable::ALL, 0.0, 6.0, &objects, false);
        let mut actions = Vec::new();
        slide_modal(&mut op, &mut objects, SlideEvent::MouseMove, 1.0, &mut actions);
        assert_eq!(objects[0].bones[0].location[0], 10.0);
        assert_eq!(slide_modal(&mut op, &mut objects, SlideEvent::Cancel, 1.0, &mut actions),
                   OpStatus::Cancelled);
        assert_eq!(objects[0].bones[0].location[0], 5.0);
    }

    #[test]
    fn propagate_to_next_and_selected() {
        let mut objects = fixture();
        let mut actions = Vec::new();
        propagate_exec(PropagateMode::NextKey, 6.0, 250.0, &[], &mut objects, &mut actions);
        // Value at frame 6 is 5, copied to key at 11.
        assert_eq!(objects[0].bones[0].fcurves[0].evaluate(11.0), 5.0);
        assert_eq!(propagate_frames(PropagateMode::SelectedKeys, &[1.0, 11.0, 21.0], 6.0,
                                     &[21.0], &[], 250.0), [21.0]);
    }
}
