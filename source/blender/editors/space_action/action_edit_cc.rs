//! Keyframe editing operators for the Action editor.
//! Original: `source/blender/editors/space_action/action_edit.cc` (2426 lines).
//! STATUS: written-partial — operator table + exec/poll logic over keyframe
//! stand-ins; omitted: live F-Curve/Grease-Pencil/mask data, NLA time remap,
//! clipboard serialisation, notifier/undo integration.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_edit.cc";
pub const ORIGINAL_LINES: u32 = 2426;
pub const STATUS: &str = "written-partial";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const REG_UNDO: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpResult { Finished, Cancelled, PassThrough }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorSpec {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32,
    pub poll: &'static str, pub invoke: Option<&'static str>,
}
const fn spec(idname:&'static str,name:&'static str,description:&'static str,
              flag:u32,poll:&'static str,invoke:Option<&'static str>) -> OperatorSpec {
    OperatorSpec { idname, name, description, flag, poll, invoke }
}
pub const OPERATORS: &[OperatorSpec] = &[
    spec("ACTION_OT_markers_make_local","Convert to Pose Markers",
        "Move selected scene markers to the active action as pose markers",REG_UNDO,
        "act_markers_make_local_poll",None),
    spec("ACTION_OT_previewrange_set","Set Preview Range to Selected",
        "Set Preview Range based on extents of selected Keyframes",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_view_all","Frame All",
        "Reset viewable area to show full keyframe range",0,
        "ED_operator_region_action_active",None),
    spec("ACTION_OT_view_selected","Frame Selected",
        "Reset viewable area to show selected keyframes range",0,
        "ED_operator_region_action_active",None),
    spec("ACTION_OT_view_frame","Go to Current Frame",
        "Move the view to the current frame",0,"ED_operator_action_active",None),
    spec("ACTION_OT_copy","Copy Keyframes",
        "Copy selected keyframes to the internal clipboard",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_paste","Paste Keyframes",
        "Paste keyframes from the internal clipboard",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_keyframe_insert","Insert Keyframes",
        "Insert keyframes for the specified channels",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_duplicate","Duplicate Keyframes",
        "Make a copy of all selected keyframes",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_delete","Delete Keyframes","Remove all selected keyframes",REG_UNDO,
        "ED_operator_action_active",Some("actkeys_delete_invoke")),
    spec("ACTION_OT_clean","Clean Keyframes",
        "Simplify F-Curves by removing closely spaced keyframes",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_bake_keys","Bake Keyframes",
        "Add keyframes on every frame between the selected keyframes",REG_UNDO,
        "ED_operator_action_active",None),
    spec("ACTION_OT_extrapolation_type","Set F-Curve Extrapolation",
        "Set extrapolation mode for selected F-Curves",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_interpolation_type","Set Keyframe Interpolation",
        "Set interpolation mode for selected keyframes",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_easing_type","Set Keyframe Easing Type",
        "Set easing type for selected keyframes",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_handle_type","Set Keyframe Handle Type",
        "Set type of handle for selected keyframes",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_keyframe_type","Set Keyframe Type",
        "Set type of keyframe for the selected keyframes",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_frame_jump","Jump to Keyframes",
        "Set the current frame to the average frame value of selected keyframes",REG_UNDO,
        "actkeys_framejump_poll",None),
    spec("ACTION_OT_snap","Snap Keys","Snap selected keyframes to the times specified",
        REG_UNDO,"ED_operator_action_active",Some("WM_menu_invoke")),
    spec("ACTION_OT_mirror","Mirror Keys",
        "Flip selected keyframes over the selected mirror line",REG_UNDO,
        "ED_operator_action_active",Some("WM_menu_invoke")),
];
pub fn operator_spec(idname: &str) -> Option<&'static OperatorSpec> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Linear, Bezier }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Aligned, Vector, Auto, AutoClamped }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType { Keyframe, Breakdown, MovingHold, Extreme, Jitter, Generated }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extrapolation { Constant, Linear }

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub frame: f32, pub value: f32, pub selected: bool,
    pub interpolation: Interpolation, pub handle: HandleType,
    pub key_type: KeyType, pub easing: &'static str,
}
impl Key {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { frame, value, selected: false, interpolation: Interpolation::Bezier,
               handle: HandleType::AutoClamped, key_type: KeyType::Keyframe,
               easing: "AUTO" }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Channel {
    pub name: String, pub keys: Vec<Key>, pub extrapolation: Option<Extrapolation>,
    pub editable: bool,
}
impl Channel {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), keys: Vec::new(), extrapolation: None, editable: true }
    }
    pub fn sort_keys(&mut self) {
        self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
    }
    pub fn selected_count(&self) -> usize { self.keys.iter().filter(|k| k.selected).count() }
}

#[derive(Clone, Debug, Default)]
pub struct ActionContext {
    pub channels: Vec<Channel>, pub current_frame: f32, pub fps: f32,
    pub markers: Vec<(String, f32, bool)>, // name, frame, selected
    pub pose_markers: Vec<(String, f32)>,
    pub preview_range: Option<(i32, i32)>, pub view: Option<(f32, f32)>,
    pub has_action: bool, pub in_region: bool,
}
impl ActionContext {
    pub fn poll_action_active(&self) -> bool { self.has_action }
    pub fn poll_region_action_active(&self) -> bool { self.has_action && self.in_region }
    pub fn selected_keys(&self) -> usize {
        self.channels.iter().map(|c| c.selected_count()).sum()
    }
}

/// get_keyframe_extents (selected_only toggles the filter).
pub fn keyframe_extents(ctx: &ActionContext, selected_only: bool) -> Option<(f32, f32)> {
    let mut frames = ctx.channels.iter().flat_map(|c| c.keys.iter())
        .filter(|k| !selected_only || k.selected).map(|k| k.frame);
    let first = frames.next()?;
    Some(frames.fold((first, first), |(lo, hi), f| (lo.min(f), hi.max(f))))
}

/// act_markers_make_local poll/exec.
pub fn markers_make_local_poll(ctx: &ActionContext) -> bool {
    ctx.has_action && ctx.markers.iter().any(|m| m.2)
}
pub fn markers_make_local_exec(ctx: &mut ActionContext) -> OpResult {
    if !markers_make_local_poll(ctx) { return OpResult::Cancelled; }
    let (moved, kept): (Vec<_>, Vec<_>) =
        ctx.markers.drain(..).partition(|m| m.2);
    ctx.markers = kept;
    for (name, frame, _) in moved { ctx.pose_markers.push((name, frame)); }
    OpResult::Finished
}

/// actkeys_previewrange_exec.
pub fn previewrange_set_exec(ctx: &mut ActionContext) -> OpResult {
    match keyframe_extents(ctx, true) {
        Some((lo, hi)) => {
            ctx.preview_range = Some((lo.floor() as i32, hi.ceil() as i32));
            OpResult::Finished
        }
        None => OpResult::Cancelled,
    }
}
/// actkeys_viewall / viewsel / view_frame (padding mirrors view2d framing).
pub fn view_all_exec(ctx: &mut ActionContext) -> OpResult {
    match keyframe_extents(ctx, false) {
        Some((lo, hi)) => { ctx.view = Some((lo - 2.0, hi + 2.0)); OpResult::Finished }
        None => OpResult::Cancelled,
    }
}
pub fn view_selected_exec(ctx: &mut ActionContext) -> OpResult {
    match keyframe_extents(ctx, true) {
        Some((lo, hi)) => { ctx.view = Some((lo - 2.0, hi + 2.0)); OpResult::Finished }
        None => OpResult::Cancelled,
    }
}
pub fn view_frame_exec(ctx: &mut ActionContext) -> OpResult {
    let span = ctx.view.map(|(lo, hi)| hi - lo).unwrap_or(50.0);
    ctx.view = Some((ctx.current_frame - span / 2.0, ctx.current_frame + span / 2.0));
    OpResult::Finished
}

/// Clipboard: copied keys per channel name, frames relative to copy origin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyClipboard { pub channels: Vec<(String, Vec<Key>)>, pub origin: f32 }
impl KeyClipboard {
    pub fn is_empty(&self) -> bool { self.channels.iter().all(|(_, k)| k.is_empty()) }
}
pub fn copy_exec(ctx: &ActionContext) -> (OpResult, KeyClipboard) {
    let origin = keyframe_extents(ctx, true).map(|(lo, _)| lo).unwrap_or(0.0);
    let channels = ctx.channels.iter().filter(|c| c.selected_count() > 0)
        .map(|c| (c.name.clone(),
                  c.keys.iter().filter(|k| k.selected).cloned().collect()))
        .collect();
    let clip = KeyClipboard { channels, origin };
    (if clip.is_empty() { OpResult::Cancelled } else { OpResult::Finished }, clip)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteOffset { CurrentFrameStart, NoOffset }
/// actkeys_paste_exec (merge by replacing keys at identical frames).
pub fn paste_exec(ctx: &mut ActionContext, clip: &KeyClipboard,
                  offset: PasteOffset) -> OpResult {
    if clip.is_empty() { return OpResult::Cancelled; }
    let shift = match offset {
        PasteOffset::CurrentFrameStart => ctx.current_frame - clip.origin,
        PasteOffset::NoOffset => 0.0,
    };
    let mut pasted = 0;
    for (name, keys) in &clip.channels {
        if let Some(chan) = ctx.channels.iter_mut().find(|c| &c.name == name && c.editable) {
            for k in keys {
                let mut nk = k.clone(); nk.frame += shift; nk.selected = true;
                chan.keys.retain(|e| (e.frame - nk.frame).abs() > f32::EPSILON);
                chan.keys.push(nk); pasted += 1;
            }
            chan.sort_keys();
        }
    }
    if pasted > 0 { OpResult::Finished } else { OpResult::Cancelled }
}

/// actkeys_insertkey_exec: insert at current frame on named channels.
pub fn keyframe_insert_exec(ctx: &mut ActionContext, channel_names: &[&str],
                            value: f32) -> OpResult {
    let mut inserted = 0;
    for chan in ctx.channels.iter_mut()
        .filter(|c| c.editable && channel_names.contains(&c.name.as_str()))
    {
        if chan.keys.iter().any(|k| (k.frame - ctx.current_frame).abs() < f32::EPSILON) {
            continue;
        }
        let mut k = Key::new(ctx.current_frame, value); k.selected = true;
        chan.keys.push(k); chan.sort_keys(); inserted += 1;
    }
    if inserted > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// duplicate_action_keys: copies stay selected, originals deselect.
pub fn duplicate_exec(ctx: &mut ActionContext) -> OpResult {
    let mut n = 0;
    for chan in ctx.channels.iter_mut().filter(|c| c.editable) {
        let copies: Vec<Key> = chan.keys.iter_mut().filter(|k| k.selected)
            .map(|k| { k.selected = false; let mut c = k.clone(); c.selected = true; c })
            .collect();
        n += copies.len();
        // Offset copies by one frame so they are distinguishable pre-transform.
        chan.keys.extend(copies.into_iter().map(|mut k| { k.frame += 1.0; k }));
        chan.sort_keys();
    }
    if n > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// delete_action_keys; invoke asks confirmation only when keys are selected.
pub fn delete_invoke(ctx: &ActionContext) -> bool { ctx.selected_keys() > 0 }
pub fn delete_exec(ctx: &mut ActionContext) -> OpResult {
    let before = ctx.selected_keys();
    for chan in ctx.channels.iter_mut().filter(|c| c.editable) {
        chan.keys.retain(|k| !k.selected);
    }
    if before > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// clean_action_keys: drop selected keys closer than threshold to previous kept.
pub fn clean_exec(ctx: &mut ActionContext, threshold: f32) -> OpResult {
    let mut removed = 0;
    for chan in ctx.channels.iter_mut().filter(|c| c.editable) {
        chan.sort_keys();
        let mut kept: Vec<Key> = Vec::new();
        for k in chan.keys.drain(..) {
            let too_close = k.selected && kept.last()
                .map(|p: &Key| (k.value - p.value).abs() < threshold
                     && (k.frame - p.frame).abs() <= 1.0).unwrap_or(false);
            if too_close { removed += 1; } else { kept.push(k); }
        }
        chan.keys = kept;
    }
    if removed > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// bake_action_keys: key on every integer frame between selected extents.
pub fn bake_exec(ctx: &mut ActionContext) -> OpResult {
    let mut added = 0;
    for chan in ctx.channels.iter_mut().filter(|c| c.editable) {
        let sel: Vec<f32> = chan.keys.iter().filter(|k| k.selected).map(|k| k.frame).collect();
        if sel.len() < 2 { continue; }
        let lo = sel.iter().cloned().fold(f32::INFINITY, f32::min).ceil() as i32;
        let hi = sel.iter().cloned().fold(f32::NEG_INFINITY, f32::max).floor() as i32;
        for f in lo..=hi {
            if !chan.keys.iter().any(|k| (k.frame - f as f32).abs() < f32::EPSILON) {
                chan.keys.push(Key::new(f as f32, 0.0)); added += 1;
            }
        }
        chan.sort_keys();
    }
    if added > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// setexpo / ipo / easing / handles / keytype over selected keys.
pub fn extrapolation_exec(ctx: &mut ActionContext, mode: Extrapolation) -> OpResult {
    let mut n = 0;
    for chan in ctx.channels.iter_mut().filter(|c| c.editable && c.selected_count() > 0) {
        chan.extrapolation = Some(mode); n += 1;
    }
    if n > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
pub fn interpolation_exec(ctx: &mut ActionContext, mode: Interpolation) -> OpResult {
    apply_to_selected(ctx, |k| k.interpolation = mode)
}
pub fn easing_exec(ctx: &mut ActionContext, easing: &'static str) -> OpResult {
    apply_to_selected(ctx, |k| k.easing = easing)
}
pub fn handle_type_exec(ctx: &mut ActionContext, mode: HandleType) -> OpResult {
    apply_to_selected(ctx, |k| k.handle = mode)
}
pub fn keyframe_type_exec(ctx: &mut ActionContext, mode: KeyType) -> OpResult {
    apply_to_selected(ctx, |k| k.key_type = mode)
}
fn apply_to_selected(ctx: &mut ActionContext, mut f: impl FnMut(&mut Key)) -> OpResult {
    let mut n = 0;
    for chan in ctx.channels.iter_mut().filter(|c| c.editable) {
        for k in chan.keys.iter_mut().filter(|k| k.selected) { f(k); n += 1; }
    }
    if n > 0 { OpResult::Finished } else { OpResult::Cancelled }
}
/// actkeys_framejump poll/exec: average selected frame.
pub fn frame_jump_poll(ctx: &ActionContext) -> bool {
    ctx.has_action && ctx.selected_keys() > 0
}
pub fn frame_jump_exec(ctx: &mut ActionContext) -> OpResult {
    if !frame_jump_poll(ctx) { return OpResult::Cancelled; }
    let (sum, n) = ctx.channels.iter().flat_map(|c| c.keys.iter())
        .filter(|k| k.selected).fold((0.0f32, 0usize), |(s, n), k| (s + k.frame, n + 1));
    ctx.current_frame = (sum / n as f32).round();
    OpResult::Finished
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode { CurrentFrame, NearestFrame, NearestSecond, NearestMarker }
pub fn snap_exec(ctx: &mut ActionContext, mode: SnapMode) -> OpResult {
    let markers: Vec<f32> = ctx.markers.iter().map(|m| m.1).collect();
    let (cfra, fps) = (ctx.current_frame, if ctx.fps > 0.0 { ctx.fps } else { 24.0 });
    apply_to_selected(ctx, |k| {
        k.frame = match mode {
            SnapMode::CurrentFrame => cfra,
            SnapMode::NearestFrame => k.frame.round(),
            SnapMode::NearestSecond => (k.frame / fps).round() * fps,
            SnapMode::NearestMarker => markers.iter().cloned()
                .min_by(|a, b| (a - k.frame).abs().partial_cmp(&(b - k.frame).abs()).unwrap())
                .unwrap_or(k.frame),
        };
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorMode { CurrentFrame, YAxis, XAxis, Marker }
pub fn mirror_exec(ctx: &mut ActionContext, mode: MirrorMode) -> OpResult {
    let centre = match mode {
        MirrorMode::CurrentFrame => Some(ctx.current_frame),
        MirrorMode::YAxis => Some(0.0),
        MirrorMode::XAxis => None, // flips values instead
        MirrorMode::Marker => ctx.markers.iter().find(|m| m.2).map(|m| m.1),
    };
    match centre {
        Some(c) => apply_to_selected(ctx, |k| k.frame = 2.0 * c - k.frame),
        None if mode == MirrorMode::XAxis => apply_to_selected(ctx, |k| k.value = -k.value),
        None => OpResult::Cancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> ActionContext {
        let mut c = Channel::new("loc_x");
        c.keys = vec![Key::new(1.0, 0.0), Key::new(10.0, 5.0), Key::new(20.0, 5.0)];
        c.keys[0].selected = true; c.keys[1].selected = true;
        ActionContext { channels: vec![c], current_frame: 5.0, fps: 24.0,
            has_action: true, in_region: true, ..Default::default() }
    }
    #[test] fn table_and_extents() {
        assert_eq!(OPERATORS.len(), 20);
        assert_eq!(operator_spec("ACTION_OT_snap").unwrap().invoke, Some("WM_menu_invoke"));
        let c = ctx();
        assert_eq!(keyframe_extents(&c, true), Some((1.0, 10.0)));
        assert_eq!(keyframe_extents(&c, false), Some((1.0, 20.0)));
    }
    #[test] fn copy_paste_delete() {
        let mut c = ctx();
        let (r, clip) = copy_exec(&c);
        assert_eq!(r, OpResult::Finished);
        c.current_frame = 30.0;
        assert_eq!(paste_exec(&mut c, &clip, PasteOffset::CurrentFrameStart), OpResult::Finished);
        assert!(c.channels[0].keys.iter().any(|k| k.frame == 30.0));
        assert_eq!(delete_exec(&mut c), OpResult::Finished);
    }
    #[test] fn snap_mirror_jump_bake() {
        let mut c = ctx();
        c.channels[0].keys[0].frame = 1.4;
        snap_exec(&mut c, SnapMode::NearestFrame);
        assert_eq!(c.channels[0].keys[0].frame, 1.0);
        frame_jump_exec(&mut c);
        assert_eq!(c.current_frame, 6.0); // avg(1,10)=5.5 rounds to 6
        mirror_exec(&mut c, MirrorMode::YAxis);
        assert!(c.channels[0].keys.iter().any(|k| k.frame == -1.0));
        let mut c2 = ctx();
        assert_eq!(bake_exec(&mut c2), OpResult::Finished);
        assert_eq!(c2.channels[0].keys.len(), 11); // frames 1..=10 + 20
    }
    #[test] fn markers_and_preview() {
        let mut c = ctx();
        c.markers = vec![("A".into(), 1.0, true), ("B".into(), 2.0, false)];
        assert!(markers_make_local_poll(&c));
        markers_make_local_exec(&mut c);
        assert_eq!(c.pose_markers.len(), 1);
        assert_eq!(c.markers.len(), 1);
        previewrange_set_exec(&mut c);
        assert_eq!(c.preview_range, Some((1, 10)));
    }
}
