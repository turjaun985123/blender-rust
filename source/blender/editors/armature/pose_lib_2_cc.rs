//! Pose-library asset application: apply a pose Action outright or
//! blend it interactively (slider modal, Ctrl toggles flipped, Tab
//! toggles original/blended, release-confirm for drag invocation).
//! Asset temp-loading, slider UI, RNA and depsgraph are actions; the
//! blend math over bone transforms is implemented directly.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_lib_2.cc";
pub const ORIGINAL_LINES: u32 = 740;
pub const STATUS: &str = "written-partial: asset temp-loading, slider UI, RNA property registration and depsgraph/notifier execution recorded as actions; pose Action reduced to per-bone transform channels";

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagGeometry(String),
    NotifyPose(String),
    NotifyKeyframeAdded,
    ReportError(String),
    TempLoadAction(String),
    TempLoadExit,
    SliderCreate,
    SliderDestroy,
    HeaderText(String),
    CursorEwScroll,
    CursorRestore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneTransform {
    pub location: [f32; 3],
    pub quat: [f32; 4],
    pub euler: [f32; 3],
    pub scale: [f32; 3],
    pub bbone_ease_in: f32,
    pub bbone_ease_out: f32,
}
impl Default for BoneTransform {
    fn default() -> Self {
        Self { location: [0.0; 3], quat: [1.0, 0.0, 0.0, 0.0], euler: [0.0; 3],
               scale: [1.0; 3], bbone_ease_in: 0.0, bbone_ease_out: 0.0 }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
/// Shortest-path quaternion slerp, extrapolating for factors outside
/// [0, 1] the way pose blending allows.
pub fn quat_slerp(a: [f32; 4], mut b: [f32; 4], t: f32) -> [f32; 4] {
    let mut dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    if dot < 0.0 {
        dot = -dot;
        b = b.map(|q| -q);
    }
    if dot > 0.9995 {
        let out: Vec<f32> = a.iter().zip(&b).map(|(x, y)| lerp(*x, *y, t)).collect();
        let len = out.iter().map(|q| q * q).sum::<f32>().sqrt().max(1e-8);
        return [out[0] / len, out[1] / len, out[2] / len, out[3] / len];
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [wa * a[0] + wb * b[0], wa * a[1] + wb * b[1],
     wa * a[2] + wb * b[2], wa * a[3] + wb * b[3]]
}

impl BoneTransform {
    pub fn blended(&self, target: &Self, factor: f32) -> Self {
        Self {
            location: lerp3(self.location, target.location, factor),
            quat: quat_slerp(self.quat, target.quat, factor),
            euler: lerp3(self.euler, target.euler, factor),
            scale: lerp3(self.scale, target.scale, factor),
            bbone_ease_in: lerp(self.bbone_ease_in, target.bbone_ease_in, factor),
            bbone_ease_out: lerp(self.bbone_ease_out, target.bbone_ease_out, factor),
        }
    }
    /// Mirror across X: negate x location/euler y,z and quat y,z.
    pub fn flipped(&self) -> Self {
        let mut out = *self;
        out.location[0] = -out.location[0];
        out.euler[1] = -out.euler[1];
        out.euler[2] = -out.euler[2];
        out.quat[2] = -out.quat[2];
        out.quat[3] = -out.quat[3];
        out
    }
}

pub fn flip_bone_name(name: &str) -> String {
    for (l, r) in [(".L", ".R"), ("_L", "_R"), (".l", ".r"), ("_l", "_r"),
                   (".Left", ".Right"), ("_left", "_right")] {
        if let Some(stem) = name.strip_suffix(l) { return format!("{stem}{r}"); }
        if let Some(stem) = name.strip_suffix(r) { return format!("{stem}{l}"); }
    }
    name.to_string()
}

/// A pose asset: per-bone transforms keyed by bone name.
#[derive(Clone, Debug, Default)]
pub struct PoseAction {
    pub name: String,
    pub bones: HashMap<String, BoneTransform>,
    pub slot_count: usize,
}
impl PoseAction {
    pub fn flipped_copy(&self) -> Self {
        Self {
            name: format!("{} (flipped)", self.name),
            bones: self.bones.iter()
                .map(|(name, t)| (flip_bone_name(name), t.flipped())).collect(),
            slot_count: self.slot_count,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PoseBone {
    pub name: String,
    pub selected: bool,
    pub transform: BoneTransform,
    pub has_keyframes: bool,
}
#[derive(Clone, Debug)]
pub struct PoseObject {
    pub name: String,
    pub in_pose_mode: bool,
    pub action_editable: bool,
    pub bones: Vec<PoseBone>,
}

/// Backup of the bones a pose action touches (selected ones when the
/// backup is selection-relevant), for restore during blending.
#[derive(Clone, Debug, Default)]
pub struct PoseBackup {
    pub selection_relevant: bool,
    pub entries: Vec<(usize, String, BoneTransform)>, // object, bone, transform
}
impl PoseBackup {
    pub fn create(objects: &[PoseObject], action: &PoseAction) -> Self {
        let any_selected = objects.iter().flat_map(|o| &o.bones).any(|b| b.selected);
        let mut entries = Vec::new();
        for (oi, object) in objects.iter().enumerate() {
            for bone in &object.bones {
                if action.bones.contains_key(&bone.name) && (!any_selected || bone.selected) {
                    entries.push((oi, bone.name.clone(), bone.transform));
                }
            }
        }
        Self { selection_relevant: any_selected, entries }
    }
    pub fn restore(&self, objects: &mut [PoseObject]) {
        for (oi, name, transform) in &self.entries {
            if let Some(bone) = objects.get_mut(*oi)
                .and_then(|o| o.bones.iter_mut().find(|b| &b.name == name)) {
                bone.transform = *transform;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendState { Init, Blending, Original, Confirm, Cancel }

#[derive(Clone, Debug)]
pub struct PoseBlendData {
    pub state: BlendState,
    pub needs_redraw: bool,
    pub use_release_confirm: bool,
    pub init_event_type: EventType,
    pub blend_factor: f32,
    pub is_flipped: bool,
    pub backup: Option<PoseBackup>,
    pub action: Option<PoseAction>,
    pub action_flipped: Option<PoseAction>,
    pub header: String,
}
impl Default for PoseBlendData {
    fn default() -> Self {
        Self { state: BlendState::Init, needs_redraw: false, use_release_confirm: false,
               init_event_type: EventType::LeftMouse, blend_factor: 1.0, is_flipped: false,
               backup: None, action: None, action_flipped: None, header: String::new() }
    }
}
impl PoseBlendData {
    pub fn action_to_blend(&self) -> Option<&PoseAction> {
        if self.is_flipped { self.action_flipped.as_ref() } else { self.action.as_ref() }
    }
    pub fn backup_posecopy(&mut self, objects: &[PoseObject]) {
        if let Some(action) = self.action_to_blend() {
            self.backup = Some(PoseBackup::create(objects, action));
        }
        if self.state == BlendState::Init {
            self.state = BlendState::Blending;
        }
    }
    pub fn set_factor(&mut self, factor: f32) {
        self.blend_factor = factor;
        self.needs_redraw = true;
    }
    pub fn toggle_flipped(&mut self, objects: &mut [PoseObject]) {
        if let Some(backup) = &self.backup {
            backup.restore(objects);
        }
        self.backup = None;
        self.is_flipped = !self.is_flipped;
        self.needs_redraw = true;
        self.backup_posecopy(objects);
    }
    /// Restore backup, then (when blending) apply the pose action at
    /// the current factor. No-op unless a redraw was requested.
    pub fn blend_apply(&mut self, objects: &mut [PoseObject], actions: &mut Vec<Action>) {
        if !self.needs_redraw { return; }
        self.needs_redraw = false;
        if let Some(backup) = &self.backup {
            backup.restore(objects);
        }
        for object in objects.iter() {
            actions.push(Action::TagGeometry(object.name.clone()));
            actions.push(Action::NotifyPose(object.name.clone()));
        }
        if self.state != BlendState::Blending { return; }
        let Some(action) = self.action_to_blend().cloned() else { return };
        if action.slot_count == 0 { return; }
        let selection_relevant = self.backup.as_ref().is_some_and(|b| b.selection_relevant);
        for object in objects.iter_mut() {
            for bone in &mut object.bones {
                if selection_relevant && !bone.selected { continue; }
                if let Some(target) = action.bones.get(&bone.name) {
                    bone.transform = bone.transform.blended(target, self.blend_factor);
                }
            }
        }
    }
    pub fn header_text(&self) -> String {
        format!("Blend Pose: {:.0}%{}  (Ctrl: flip, Tab: original)",
                self.blend_factor * 100.0,
                if self.is_flipped { " flipped" } else { "" })
    }
}

/// Auto-key bones touched by the pose action (whole-character style:
/// location, rotation-mode path, scale, custom properties).
pub fn keytag_pose(data: &PoseBlendData, objects: &[PoseObject],
                   autokey_enabled: bool, actions: &mut Vec<Action>) -> Vec<String> {
    let mut keyed = Vec::new();
    if !autokey_enabled { return keyed; }
    let Some(action) = data.action_to_blend() else { return keyed };
    for object in objects {
        if !object.action_editable { return Vec::new(); }
        for bone in &object.bones {
            if !action.bones.contains_key(&bone.name) { continue; }
            if data.backup.as_ref().is_some_and(|b| b.selection_relevant) && !bone.selected {
                continue;
            }
            keyed.push(format!("{}:{}", object.name, bone.name));
        }
    }
    if !keyed.is_empty() {
        actions.push(Action::NotifyKeyframeAdded);
    }
    keyed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventType {
    MouseMove, LeftMouse, RightMouse, Esc, Return, PadEnter, Space, Tab,
    LeftCtrl, RightCtrl, Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventValue { Press, Release, Nothing }
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub event_type: EventType,
    pub value: EventValue,
    /// Slider factor after this event (mouse position mapped).
    pub slider_factor: f32,
}

pub fn blend_handle_event(data: &mut PoseBlendData, objects: &mut [PoseObject],
                          event: Event) -> OpStatus {
    data.set_factor(event.slider_factor);
    if event.event_type == EventType::MouseMove {
        return OpStatus::RunningModal;
    }
    if data.use_release_confirm
        && event.event_type == data.init_event_type
        && event.value == EventValue::Release {
        data.state = BlendState::Confirm;
        return OpStatus::RunningModal;
    }
    if matches!(event.value, EventValue::Press | EventValue::Release)
        && matches!(event.event_type, EventType::LeftCtrl | EventType::RightCtrl) {
        data.toggle_flipped(objects);
    }
    if !matches!(event.value, EventValue::Press | EventValue::Nothing) {
        return OpStatus::RunningModal;
    }
    match event.event_type {
        EventType::Esc | EventType::RightMouse => data.state = BlendState::Cancel,
        EventType::LeftMouse | EventType::Return | EventType::PadEnter | EventType::Space => {
            data.state = BlendState::Confirm;
        }
        EventType::Tab => {
            data.state = if data.state == BlendState::Blending {
                BlendState::Original
            } else {
                BlendState::Blending
            };
            data.needs_redraw = true;
        }
        _ => {}
    }
    OpStatus::RunningModal
}

/// Objects the operators work on: pose-mode armatures only.
pub fn poselib_objects(objects: &[PoseObject]) -> Vec<usize> {
    objects.iter().enumerate()
        .filter(|(_, o)| o.in_pose_mode)
        .map(|(i, _)| i).collect()
}

pub fn blend_poll(objects: &[PoseObject]) -> bool {
    !poselib_objects(objects).is_empty()
}

/// Initialise blend data from an asset action; builds the flipped copy
/// and the pose backup. Errors when there is no usable action.
pub fn blend_init_data(action: Option<PoseAction>, flipped: bool, factor: f32,
                       objects: &[PoseObject], actions: &mut Vec<Action>)
                       -> Result<PoseBlendData, String> {
    let Some(action) = action else {
        actions.push(Action::ReportError("No pose asset selected".into()));
        return Err("No pose asset selected".into());
    };
    actions.push(Action::TempLoadAction(action.name.clone()));
    let mut data = PoseBlendData {
        blend_factor: factor,
        is_flipped: flipped,
        action_flipped: Some(action.flipped_copy()),
        action: Some(action),
        ..Default::default()
    };
    data.backup_posecopy(objects);
    data.needs_redraw = true;
    Ok(data)
}

pub fn blend_cleanup(data: &mut PoseBlendData, objects: &mut [PoseObject],
                     actions: &mut Vec<Action>) {
    // Confirm keeps the blended pose; cancel/original restore backup.
    if data.state != BlendState::Confirm {
        if let Some(backup) = &data.backup {
            backup.restore(objects);
        }
    }
    data.backup = None;
    data.action = None;
    data.action_flipped = None;
    actions.push(Action::TempLoadExit);
    actions.push(Action::SliderDestroy);
    actions.push(Action::CursorRestore);
}

pub fn blend_modal(data: &mut PoseBlendData, objects: &mut [PoseObject], event: Event,
                   autokey_enabled: bool, actions: &mut Vec<Action>) -> OpStatus {
    blend_handle_event(data, objects, event);
    data.header = data.header_text();
    actions.push(Action::HeaderText(data.header.clone()));
    match data.state {
        BlendState::Confirm => {
            data.state = BlendState::Blending;
            data.needs_redraw = true;
            data.blend_apply(objects, actions);
            keytag_pose(data, objects, autokey_enabled, actions);
            data.state = BlendState::Confirm;
            blend_cleanup(data, objects, actions);
            OpStatus::Finished
        }
        BlendState::Cancel => {
            blend_cleanup(data, objects, actions);
            OpStatus::Cancelled
        }
        _ => {
            data.blend_apply(objects, actions);
            OpStatus::RunningModal
        }
    }
}

/// Non-modal apply/blend execution (redo panel / scripting path).
pub fn apply_exec(action: Option<PoseAction>, factor: f32, flipped: bool,
                  objects: &mut [PoseObject], autokey_enabled: bool,
                  actions: &mut Vec<Action>) -> OpStatus {
    if !blend_poll(objects) { return OpStatus::Cancelled; }
    let Ok(mut data) = blend_init_data(action, flipped, factor, objects, actions) else {
        return OpStatus::Cancelled;
    };
    data.blend_apply(objects, actions);
    keytag_pose(&data, objects, autokey_enabled, actions);
    data.state = BlendState::Confirm;
    blend_cleanup(&mut data, objects, actions);
    OpStatus::Finished
}

pub fn blend_invoke(action: Option<PoseAction>, factor: f32, flipped: bool,
                    release_confirm: bool, objects: &[PoseObject],
                    actions: &mut Vec<Action>) -> Result<PoseBlendData, OpStatus> {
    if !blend_poll(objects) { return Err(OpStatus::Cancelled); }
    let mut data = blend_init_data(action, flipped, factor, objects, actions)
        .map_err(|_| OpStatus::Cancelled)?;
    data.use_release_confirm = release_confirm;
    actions.push(Action::SliderCreate);
    actions.push(Action::CursorEwScroll);
    Ok(data)
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "POSELIB_OT_apply_pose_asset", name: "Apply Pose Asset",
        description: "Apply the given Pose Action to the rig",
        flags: &["REGISTER", "UNDO"],
        properties: &["blend_factor:float(default=1,soft=-1..1)", "flipped:bool(skip_save)"] },
    OperatorDef { idname: "POSELIB_OT_blend_pose_asset", name: "Blend Pose Asset",
        description: "Blend the given Pose Action to the rig",
        flags: &["REGISTER", "UNDO", "BLOCKING", "GRAB_CURSOR_X"],
        properties: &["blend_factor:float(soft=-1..1)", "flipped:bool(skip_save)",
                      "release_confirm:bool(hidden,skip_save)"] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Vec<PoseObject>, PoseAction) {
        let bone = |name: &str| PoseBone { name: name.into(), selected: true,
            transform: BoneTransform::default(), has_keyframes: false };
        let objects = vec![PoseObject { name: "Rig".into(), in_pose_mode: true,
            action_editable: true, bones: vec![bone("arm.L"), bone("arm.R")] }];
        let mut target = BoneTransform::default();
        target.location = [2.0, 0.0, 0.0];
        let action = PoseAction { name: "Wave".into(), slot_count: 1,
            bones: HashMap::from([("arm.L".to_string(), target)]) };
        (objects, action)
    }

    #[test]
    fn apply_half_blend_and_flip() {
        let (mut objects, action) = fixture();
        let mut actions = Vec::new();
        assert_eq!(apply_exec(Some(action.clone()), 0.5, false, &mut objects, false, &mut actions),
                   OpStatus::Finished);
        assert_eq!(objects[0].bones[0].transform.location[0], 1.0);
        // Flipped applies to arm.R with mirrored x.
        assert_eq!(apply_exec(Some(action), 1.0, true, &mut objects, false, &mut actions),
                   OpStatus::Finished);
        assert_eq!(objects[0].bones[1].transform.location[0], -2.0);
    }

    #[test]
    fn modal_cancel_restores_and_tab_toggles() {
        let (mut objects, action) = fixture();
        let mut actions = Vec::new();
        let mut data = blend_invoke(Some(action), 1.0, false, false, &objects, &mut actions).unwrap();
        let event = |t, v, f| Event { event_type: t, value: v, slider_factor: f };
        assert_eq!(blend_modal(&mut data, &mut objects,
                     event(EventType::MouseMove, EventValue::Nothing, 1.0), false, &mut actions),
                   OpStatus::RunningModal);
        assert_eq!(objects[0].bones[0].transform.location[0], 2.0);
        blend_modal(&mut data, &mut objects,
                    event(EventType::Tab, EventValue::Press, 1.0), false, &mut actions);
        assert_eq!(data.state, BlendState::Original);
        assert_eq!(objects[0].bones[0].transform.location[0], 0.0);
        assert_eq!(blend_modal(&mut data, &mut objects,
                     event(EventType::Esc, EventValue::Press, 1.0), false, &mut actions),
                   OpStatus::Cancelled);
        assert_eq!(objects[0].bones[0].transform.location[0], 0.0);
    }

    #[test]
    fn release_confirm_and_ctrl_flip() {
        let (mut objects, action) = fixture();
        let mut actions = Vec::new();
        let mut data = blend_invoke(Some(action), 0.0, false, true, &objects, &mut actions).unwrap();
        let event = |t, v, f| Event { event_type: t, value: v, slider_factor: f };
        blend_handle_event(&mut data, &mut objects,
                           event(EventType::LeftCtrl, EventValue::Press, 0.0));
        assert!(data.is_flipped);
        blend_handle_event(&mut data, &mut objects,
                           event(EventType::LeftMouse, EventValue::Release, 0.0));
        assert_eq!(data.state, BlendState::Confirm);
    }
}
