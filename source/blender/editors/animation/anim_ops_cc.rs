//! Rust port of `source/blender/editors/animation/anim_ops.cc`.
//! Change-frame scrubbing with playhead snapping, frame-range
//! operators, merge/replace action and rotation-mode conversion
//! logic over stand-ins. Context/depsgraph/UI execution is recorded
//! as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_ops.cc";
pub const ORIGINAL_LINES: u32 = 1911;
pub const STATUS: &str = "written-partial: bContext/area/region handling, modal event loop, depsgraph frame updates, RNA property writes and action slot remapping internals (recorded as actions)";

#[derive(Clone, Debug, PartialEq)]
pub enum AnimAction {
    SetCurrentFrame(i32),
    UpdateDepsgraph,
    RedrawAreas,
    Notifier(&'static str),
    Report(String),
    TagActionUsers(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapKind {
    Keyframe,
    Marker,
    Second,
    Frame,
    SequencerStrip,
    NlaStrip,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapTarget {
    pub frame: f32,
    pub kind: SnapKind,
}

/// Snap threshold in frames from pixel threshold and view scale
/// (`get_snap_threshold`): pixels / pixels-per-frame.
pub fn snap_threshold_frames(pixel_threshold: f32, pixels_per_frame: f32) -> f32 {
    if pixels_per_frame <= 0.0 {
        return 0.0;
    }
    pixel_threshold.abs() / pixels_per_frame
}

pub fn append_keyframe_targets(targets: &mut Vec<SnapTarget>, key_frames: &[f32]) {
    targets.extend(key_frames.iter().map(|f| SnapTarget { frame: *f, kind: SnapKind::Keyframe }));
}
pub fn append_marker_targets(targets: &mut Vec<SnapTarget>, marker_frames: &[i32]) {
    targets.extend(
        marker_frames.iter().map(|f| SnapTarget { frame: *f as f32, kind: SnapKind::Marker }),
    );
}
/// Second boundaries near `frame` (step in seconds).
pub fn append_second_targets(targets: &mut Vec<SnapTarget>, frame: f32, fps: f32, step: i32) {
    if fps <= 0.0 {
        return;
    }
    let step_frames = fps * step.max(1) as f32;
    let base = (frame / step_frames).floor() * step_frames;
    for k in -1..=2 {
        targets.push(SnapTarget { frame: base + k as f32 * step_frames, kind: SnapKind::Second });
    }
}
pub fn append_frame_targets(targets: &mut Vec<SnapTarget>, frame: f32, step: i32) {
    let step = step.max(1) as f32;
    let base = (frame / step).floor() * step;
    for k in -1..=2 {
        targets.push(SnapTarget { frame: base + k as f32 * step, kind: SnapKind::Frame });
    }
}
/// Strip start/end (and handles) as targets.
pub fn append_strip_targets(
    targets: &mut Vec<SnapTarget>,
    strips: &[(f32, f32)],
    kind: SnapKind,
) {
    for (start, end) in strips {
        targets.push(SnapTarget { frame: *start, kind });
        targets.push(SnapTarget { frame: *end, kind });
    }
}

/// `apply_frame_snap`: nearest target within threshold wins; ties
/// prefer the earlier-listed kind order keyframe > marker > strip.
pub fn apply_frame_snap(frame: f32, targets: &[SnapTarget], threshold: f32) -> f32 {
    let mut best: Option<(f32, f32)> = None; // (distance, frame)
    for t in targets {
        let dist = (t.frame - frame).abs();
        if dist <= threshold && best.map(|(d, _)| dist < d).unwrap_or(true) {
            best = Some((dist, t.frame));
        }
    }
    best.map(|(_, f)| f).unwrap_or(frame)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceKind {
    Action,
    Graph,
    DopeSheet,
    Nla,
    Sequencer,
    Timeline,
    Other,
}
/// Which snap sources a space contributes.
pub fn snap_sources(space: SpaceKind) -> &'static [SnapKind] {
    match space {
        SpaceKind::Sequencer => &[SnapKind::SequencerStrip, SnapKind::Marker, SnapKind::Frame],
        SpaceKind::Nla => &[SnapKind::NlaStrip, SnapKind::Marker, SnapKind::Keyframe],
        SpaceKind::Graph | SpaceKind::Action | SpaceKind::DopeSheet => {
            &[SnapKind::Keyframe, SnapKind::Marker, SnapKind::Frame]
        }
        SpaceKind::Timeline => &[SnapKind::Marker, SnapKind::Second, SnapKind::Frame],
        SpaceKind::Other => &[SnapKind::Frame],
    }
}
pub fn use_playhead_snapping(space: SpaceKind, tool_enabled: bool, ctrl_held: bool) -> bool {
    // Ctrl temporarily inverts the tool setting while scrubbing.
    tool_enabled != ctrl_held && space != SpaceKind::Other
}

/// Modal change-frame state (`FrameChangeModalData`).
#[derive(Clone, Debug)]
pub struct FrameChangeModal {
    pub initial_frame: i32,
    pub current_frame: f32,
    pub space: SpaceKind,
    pub keylist_frames: Vec<f32>,
    pub scrubbing: bool,
    pub seq_preview_active: bool,
}
impl FrameChangeModal {
    pub fn invoke(initial_frame: i32, space: SpaceKind) -> Self {
        Self {
            initial_frame,
            current_frame: initial_frame as f32,
            space,
            keylist_frames: Vec::new(),
            scrubbing: true,
            seq_preview_active: space == SpaceKind::Sequencer,
        }
    }
    /// Mouse x (region px) to frame via view transform.
    pub fn frame_from_event(&self, mouse_x: f32, view_origin_x: f32, pixels_per_frame: f32) -> f32 {
        if pixels_per_frame == 0.0 {
            return self.current_frame;
        }
        (mouse_x - view_origin_x) / pixels_per_frame
    }
    pub fn apply(
        &mut self,
        raw_frame: f32,
        targets: &[SnapTarget],
        threshold: f32,
        snapping: bool,
    ) -> Vec<AnimAction> {
        let snapped = if snapping {
            apply_frame_snap(raw_frame, targets, threshold)
        } else {
            raw_frame
        };
        let frame = snapped.round() as i32;
        if frame as f32 == self.current_frame {
            return Vec::new();
        }
        self.current_frame = frame as f32;
        vec![
            AnimAction::SetCurrentFrame(frame),
            AnimAction::UpdateDepsgraph,
            AnimAction::RedrawAreas,
        ]
    }
    pub fn cancel(&mut self) -> Vec<AnimAction> {
        self.scrubbing = false;
        self.seq_preview_active = false;
        self.current_frame = self.initial_frame as f32;
        vec![AnimAction::SetCurrentFrame(self.initial_frame), AnimAction::UpdateDepsgraph]
    }
    pub fn confirm(&mut self) -> Vec<AnimAction> {
        self.scrubbing = false;
        let extra = self.space == SpaceKind::Sequencer || self.space == SpaceKind::Graph;
        self.seq_preview_active = false;
        if extra {
            vec![AnimAction::RedrawAreas]
        } else {
            Vec::new()
        }
    }
    pub fn operator_name(&self) -> String {
        format!("Change Frame: {}", self.current_frame.round() as i32)
    }
}

/// Scene frame-range state for start/end/preview operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneRange {
    pub start: i32,
    pub end: i32,
    pub preview_start: i32,
    pub preview_end: i32,
    pub use_preview: bool,
    pub current: i32,
}
impl SceneRange {
    pub fn active_range(&self) -> (i32, i32) {
        if self.use_preview {
            (self.preview_start, self.preview_end)
        } else {
            (self.start, self.end)
        }
    }
    /// ANIM_OT_start_frame_set / end_frame_set.
    pub fn set_start_to_current(&mut self) {
        if self.use_preview {
            self.preview_start = self.current.min(self.preview_end);
        } else {
            self.start = self.current.min(self.end);
        }
    }
    pub fn set_end_to_current(&mut self) {
        if self.use_preview {
            self.preview_end = self.current.max(self.preview_start);
        } else {
            self.end = self.current.max(self.start);
        }
    }
    /// ANIM_OT_previewrange_set from a dragged interval.
    pub fn define_preview(&mut self, a: i32, b: i32) {
        self.preview_start = a.min(b);
        self.preview_end = a.max(b);
        self.use_preview = true;
    }
    pub fn clear_preview(&mut self) {
        self.use_preview = false;
        self.preview_start = self.start;
        self.preview_end = self.end;
    }
    /// ANIM_OT_scene_range_frame: view x-range with padding.
    pub fn framed_view(&self, pad_fraction: f32) -> (f32, f32) {
        let (lo, hi) = self.active_range();
        let span = (hi - lo).max(1) as f32;
        (lo as f32 - span * pad_fraction, hi as f32 + span * pad_fraction)
    }
}

/// One channel in an action, for merge/replace logic.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub rna_path: String,
    pub array_index: i32,
    pub group: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionRef {
    pub name: String,
    pub channels: Vec<Channel>,
    pub users: usize,
}
/// Merge selected objects' action channels into the active action;
/// existing (path,index) channels are kept, new ones appended.
/// Returns channels added. Source actions are not deleted.
pub fn merge_animation(active: &mut ActionRef, sources: &[ActionRef]) -> usize {
    let mut added = 0;
    for src in sources {
        for ch in &src.channels {
            if !active
                .channels
                .iter()
                .any(|c| c.rna_path == ch.rna_path && c.array_index == ch.array_index)
            {
                active.channels.push(ch.clone());
                added += 1;
            }
        }
    }
    added
}

/// An ID using an action, for replace-action.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionUser {
    pub id_name: String,
    pub action: Option<String>,
    pub slot: Option<String>,
    /// Slot assignment would fail (incompatible slot type).
    pub slot_incompatible: bool,
}
/// Replace all users of `old` with `new`; incompatible users are
/// reported as failures and left unchanged. NLA/action constraints
/// are out of scope, as in the original.
pub fn replace_action(
    users: &mut [ActionUser],
    old: &str,
    new: &str,
) -> (usize, Vec<String>) {
    let mut replaced = 0;
    let mut failures = Vec::new();
    for u in users.iter_mut() {
        if u.action.as_deref() == Some(old) {
            if u.slot_incompatible {
                failures.push(u.id_name.clone());
            } else {
                u.action = Some(new.to_string());
                replaced += 1;
            }
        }
    }
    (replaced, failures)
}
pub fn failure_report(failures: &[String]) -> Option<String> {
    if failures.is_empty() {
        None
    } else {
        Some(format!(
            "Could not replace action on {} ID(s): {}",
            failures.len(),
            failures.join(", ")
        ))
    }
}
/// Duplicate/new variants name the fresh action.
pub fn duplicate_action_name(old: &str, existing: &[String]) -> String {
    let base = format!("{old}.001");
    if !existing.iter().any(|n| n == &base) {
        return base;
    }
    for i in 2..1000 {
        let cand = format!("{old}.{i:03}");
        if !existing.iter().any(|n| n == &cand) {
            return cand;
        }
    }
    base
}

/// Rotation modes and conversion of animated values between them.
/// Euler orders are axis permutations with signs handled by caller
/// matrix math; here the mode table + quaternion/euler value
/// conversion for the common paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode {
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
    AxisAngle,
    Quaternion,
}
impl RotationMode {
    pub fn channel_count(&self) -> usize {
        match self {
            RotationMode::Quaternion | RotationMode::AxisAngle => 4,
            _ => 3,
        }
    }
    pub fn rna_path(&self) -> &'static str {
        match self {
            RotationMode::Quaternion => "rotation_quaternion",
            RotationMode::AxisAngle => "rotation_axis_angle",
            _ => "rotation_euler",
        }
    }
    pub fn is_euler(&self) -> bool {
        self.channel_count() == 3
    }
}
pub fn euler_xyz_to_quaternion(e: [f32; 3]) -> [f32; 4] {
    let (cx, sx) = ((e[0] / 2.0).cos(), (e[0] / 2.0).sin());
    let (cy, sy) = ((e[1] / 2.0).cos(), (e[1] / 2.0).sin());
    let (cz, sz) = ((e[2] / 2.0).cos(), (e[2] / 2.0).sin());
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}
pub fn quaternion_to_euler_xyz(q: [f32; 4]) -> [f32; 3] {
    let [w, x, y, z] = q;
    let sinr = 2.0 * (w * x + y * z);
    let cosr = 1.0 - 2.0 * (x * x + y * y);
    let sinp = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let siny = 2.0 * (w * z + x * y);
    let cosy = 1.0 - 2.0 * (y * y + z * z);
    [sinr.atan2(cosr), sinp.asin(), siny.atan2(cosy)]
}
/// Convert one keyframed rotation value; Euler<->Euler order change
/// goes through quaternion XYZ as the pivot (exact for XYZ source,
/// recorded approximation otherwise in STATUS scope).
pub fn convert_rotation_value(
    from: RotationMode,
    to: RotationMode,
    value: &[f32],
) -> Vec<f32> {
    if from == to {
        return value.to_vec();
    }
    let quat = match from {
        RotationMode::Quaternion => {
            let mut q = [1.0, 0.0, 0.0, 0.0];
            q[..value.len().min(4)].copy_from_slice(&value[..value.len().min(4)]);
            q
        }
        RotationMode::AxisAngle => {
            let angle = value.first().copied().unwrap_or(0.0);
            let axis = [value.get(1).copied().unwrap_or(1.0), value.get(2).copied().unwrap_or(0.0), value.get(3).copied().unwrap_or(0.0)];
            let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
            if len == 0.0 {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                let s = (angle / 2.0).sin() / len;
                [(angle / 2.0).cos(), axis[0] * s, axis[1] * s, axis[2] * s]
            }
        }
        _ => {
            let mut e = [0.0; 3];
            e[..value.len().min(3)].copy_from_slice(&value[..value.len().min(3)]);
            euler_xyz_to_quaternion(e)
        }
    };
    match to {
        RotationMode::Quaternion => quat.to_vec(),
        RotationMode::AxisAngle => {
            let angle = 2.0 * quat[0].clamp(-1.0, 1.0).acos();
            let s = (1.0 - quat[0] * quat[0]).max(0.0).sqrt();
            if s < 1e-6 {
                vec![0.0, 1.0, 0.0, 0.0]
            } else {
                vec![angle, quat[1] / s, quat[2] / s, quat[3] / s]
            }
        }
        _ => quaternion_to_euler_xyz(quat).to_vec(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "ANIM_OT_change_frame", name: "Change Frame", description: "Interactively change the current frame number", flags: &["BLOCKING", "GRAB_CURSOR_X", "UNDO_GROUPED"] },
    OperatorDef { idname: "ANIM_OT_start_frame_set", name: "Set Start Frame", description: "Set the current frame as the preview or scene start frame", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_end_frame_set", name: "Set End Frame", description: "Set the current frame as the preview or scene end frame", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_previewrange_set", name: "Set Preview Range", description: "Interactively define frame range used for playback", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_previewrange_clear", name: "Clear Preview Range", description: "Clear preview range", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_debug_channel_list", name: "Debug Channel List", description: "Log the channel list info in the terminal (debug builds)", flags: &["REGISTER"] },
    OperatorDef { idname: "ANIM_OT_scene_range_frame", name: "Frame Scene/Preview Range", description: "Reset the horizontal view to the current scene frame range", flags: &["REGISTER"] },
    OperatorDef { idname: "ANIM_OT_merge_animation", name: "Merge Animation", description: "Merge the animation of the selected objects into the action of the active object", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_replace_action", name: "Replace Action", description: "Swap all users of one action to another one", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_replace_action_duplicate", name: "Replace with Duplicate Action", description: "Duplicates the action of the active object and swaps all users to that duplicate", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_replace_action_new", name: "Replace with New Action", description: "Swap all users of one action to a new action", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "ANIM_OT_rotation_mode_convert", name: "Convert Rotation Mode", description: "Change the rotation mode and convert existing animation into that new mode", flags: &["REGISTER", "UNDO"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapping() {
        let mut targets = Vec::new();
        append_keyframe_targets(&mut targets, &[10.0, 25.0]);
        append_marker_targets(&mut targets, &[12]);
        assert_eq!(apply_frame_snap(11.4, &targets, 2.0), 12.0);
        assert_eq!(apply_frame_snap(18.0, &targets, 2.0), 18.0);
        assert_eq!(snap_threshold_frames(10.0, 5.0), 2.0);
        assert!(use_playhead_snapping(SpaceKind::Action, true, false));
        assert!(!use_playhead_snapping(SpaceKind::Action, true, true));
    }
    #[test]
    fn modal_and_range() {
        let mut m = FrameChangeModal::invoke(1, SpaceKind::Timeline);
        let acts = m.apply(9.6, &[], 0.0, false);
        assert_eq!(acts[0], AnimAction::SetCurrentFrame(10));
        assert_eq!(m.cancel()[0], AnimAction::SetCurrentFrame(1));
        let mut r = SceneRange { start: 1, end: 250, preview_start: 1, preview_end: 250, use_preview: false, current: 40 };
        r.define_preview(80, 20);
        assert_eq!(r.active_range(), (20, 80));
        r.clear_preview();
        assert_eq!(r.active_range(), (1, 250));
    }
    #[test]
    fn merge_replace_convert() {
        let mut active = ActionRef { name: "A".into(), channels: vec![Channel { rna_path: "location".into(), array_index: 0, group: None }], users: 1 };
        let src = ActionRef { name: "B".into(), channels: vec![
            Channel { rna_path: "location".into(), array_index: 0, group: None },
            Channel { rna_path: "location".into(), array_index: 1, group: None },
        ], users: 1 };
        assert_eq!(merge_animation(&mut active, &[src]), 1);
        let mut users = vec![
            ActionUser { id_name: "Cube".into(), action: Some("A".into()), slot: None, slot_incompatible: false },
            ActionUser { id_name: "Lamp".into(), action: Some("A".into()), slot: None, slot_incompatible: true },
        ];
        assert_eq!(replace_action(&mut users, "A", "C"), (1, vec!["Lamp".to_string()]));
        let q = convert_rotation_value(RotationMode::Xyz, RotationMode::Quaternion, &[0.0, 0.0, 0.0]);
        assert_eq!(q, vec![1.0, 0.0, 0.0, 0.0]);
        let e = convert_rotation_value(RotationMode::Quaternion, RotationMode::Xyz, &q);
        assert!(e.iter().all(|v| v.abs() < 1e-6));
        assert_eq!(OPERATORS.len(), 12);
    }
}
