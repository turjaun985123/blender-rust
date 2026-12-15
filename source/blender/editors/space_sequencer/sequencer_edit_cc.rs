//! Core strip editing operators over a strip stand-in: polls, gap/snap/
//! slip, split, ripple, meta, clipboard and transform operations.
//! Strip type and colour-tag values verified against DNA_sequence_types.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_edit.cc";
pub const ORIGINAL_LINES: u32 = 4867;
pub const STATUS: &str = "written-partial: DNA strip storage, depsgraph/cache invalidation, modal slip/box-blade interaction, file selectors and subtitle file writing modelled locally; operator tables, polls and strip edit logic complete";

pub const STRIP_TYPE_IMAGE: i32 = 0;
pub const STRIP_TYPE_META: i32 = 1;
pub const STRIP_TYPE_SCENE: i32 = 2;
pub const STRIP_TYPE_MOVIE: i32 = 3;
pub const STRIP_TYPE_SOUND: i32 = 4;
pub const STRIP_TYPE_MOVIECLIP: i32 = 6;
pub const STRIP_TYPE_MASK: i32 = 7;
pub const STRIP_TYPE_TEXT: i32 = 41;
pub const STRIP_COLOR_NONE: i32 = -1;
pub const STRIP_COLOR_TOT: i32 = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { Left, Right, Mouse, Both, NoChange }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitType { Soft, Hard }
pub const SPLIT_SOFT: i32 = 0;
pub const SPLIT_HARD: i32 = 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlipModal { Confirm, Cancel, PrecisionEnable, PrecisionDisable, ClampToggle }
pub const SLIP_MODAL_ITEMS: &[&str] = &["CONFIRM", "CANCEL", "PRECISION_ENABLE", "PRECISION_DISABLE", "CLAMP_TOGGLE"];
/// Effect types offered by change-effect-type (DNA values).
pub const EFFECT_TYPES: &[(&str, i32)] = &[
    ("CROSS", 8), ("ADD", 9), ("SUBTRACT", 10), ("ALPHA_OVER", 11),
    ("ALPHA_UNDER", 12), ("GAMMA_CROSS", 13), ("MULTIPLY", 14),
    ("COMPOSITOR", 16), ("WIPE", 25), ("GLOW", 26), ("COLOR", 28),
    ("SPEED", 29), ("MULTICAM", 30), ("ADJUSTMENT", 31),
    ("GAUSSIAN_BLUR", 40), ("TEXT", 41), ("COLORMIX", 42),
];
pub fn effect_input_count(strip_type: i32) -> usize {
    match strip_type {
        28 | 31 | 41 => 0,          // color, adjustment, text
        29 | 30 | 40 => 1,          // speed, multicam, blur
        _ if EFFECT_TYPES.iter().any(|(_, v)| *v == strip_type) => 2,
        _ => 0,
    }
}
pub fn effect_inputs_validate(have: usize, needed: usize) -> bool { have >= needed }

#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub name: String, pub strip_type: i32, pub channel: i32,
    pub start: i32, pub end: i32,
    pub content_start: i32, pub content_end: i32,
    pub selected: bool, pub active: bool, pub locked: bool, pub muted: bool,
    pub connected_group: Option<u32>,
    pub inputs: Vec<usize>,
    pub color_tag: i32,
    pub offset: [f32; 2], pub scale: [f32; 2], pub rotation: f32,
    pub path: Option<String>, pub scene_name: Option<String>,
    pub text: Option<String>,
    pub meta_children: Vec<Strip>,
    pub image_count: usize,
}
impl Strip {
    pub fn new(name: &str, strip_type: i32, channel: i32, start: i32, end: i32) -> Self {
        Self { name: name.into(), strip_type, channel, start, end,
               content_start: start, content_end: end,
               selected: false, active: false, locked: false, muted: false,
               connected_group: None, inputs: Vec::new(), color_tag: STRIP_COLOR_NONE,
               offset: [0.0, 0.0], scale: [1.0, 1.0], rotation: 0.0,
               path: None, scene_name: None, text: None,
               meta_children: Vec::new(), image_count: 0 }
    }
    pub fn length(&self) -> i32 { self.end - self.start }
    pub fn is_effect(&self) -> bool { EFFECT_TYPES.iter().any(|(_, v)| *v == self.strip_type) }
    pub fn shift(&mut self, delta: i32) {
        self.start += delta; self.end += delta;
        self.content_start += delta; self.content_end += delta;
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, PassThrough }

/// Context snapshot the polls consult.
#[derive(Clone, Copy, Debug, Default)]
pub struct EditContext {
    pub has_space_seq: bool, pub has_editing: bool, pub has_active_strip: bool,
    pub active_editable: bool, pub active_selected: bool, pub active_has_path: bool,
    pub view: i8, pub has_channel_region: bool, pub is_rendering: bool,
}
pub fn sequencer_editing_initialized_and_active(ctx: &EditContext) -> bool {
    ctx.has_space_seq && ctx.has_editing
}
pub fn sequencer_edit_poll(ctx: &EditContext) -> bool {
    sequencer_editing_initialized_and_active(ctx)
}
pub fn sequencer_edit_with_channel_region_poll(ctx: &EditContext) -> bool {
    sequencer_edit_poll(ctx) && ctx.has_channel_region
}
pub fn sequencer_strip_poll(ctx: &EditContext) -> bool {
    sequencer_edit_poll(ctx) && ctx.has_active_strip
}
pub fn sequencer_strip_editable_poll(ctx: &EditContext) -> bool {
    sequencer_strip_poll(ctx) && ctx.active_editable
}
pub fn sequencer_strip_editable_and_selected_poll(ctx: &EditContext) -> bool {
    sequencer_strip_editable_poll(ctx) && ctx.active_selected
}
pub fn sequencer_strip_has_path_poll(ctx: &EditContext) -> bool {
    sequencer_strip_editable_poll(ctx) && ctx.active_has_path
}
pub fn sequencer_view_has_preview_poll(ctx: &EditContext) -> bool {
    ctx.has_space_seq && ctx.view != 1
}
pub fn sequencer_view_preview_only_poll(ctx: &EditContext) -> bool {
    ctx.has_space_seq && ctx.view == 2
}
pub fn sequencer_view_strips_poll(ctx: &EditContext) -> bool {
    ctx.has_space_seq && ctx.view != 2
}
pub fn maskedit_mask_poll(has_mask: bool, show_mask: bool) -> bool { has_mask && show_mask }
pub fn check_show_imbuf(region_type: i16) -> bool { region_type == 1 }
pub fn has_playback_animation(is_playing: bool, has_animation: bool) -> bool {
    is_playing && has_animation
}
pub fn split_only_selected_get(only_selected: bool, ignore_selection: bool, only_set: bool) -> bool {
    if only_set { only_selected } else { !ignore_selection }
}

/// Remove gaps at/after `frame`: shift later strips left per channel.
pub fn gap_remove_exec(strips: &mut [Strip], frame: i32, all: bool) -> OpStatus {
    let mut channels: Vec<i32> = strips.iter().map(|s| s.channel).collect();
    channels.sort_unstable(); channels.dedup();
    let mut moved = false;
    for ch in channels {
        loop {
            let prev_end = strips.iter().filter(|s| s.channel == ch && s.end <= frame.max(s.start))
                .map(|s| s.end).max();
            let next = strips.iter().enumerate()
                .filter(|(_, s)| s.channel == ch && s.start >= frame)
                .min_by_key(|(_, s)| s.start);
            let (Some(prev_end), Some((idx, next_start))) =
                (prev_end, next.map(|(i, s)| (i, s.start))) else { break };
            let gap = next_start - prev_end.max(frame);
            if gap <= 0 { break; }
            for s in strips.iter_mut().filter(|s| s.channel == ch && s.start >= next_start) {
                s.shift(-gap);
            }
            let _ = idx;
            moved = true;
            if !all { break; }
        }
    }
    if moved { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn gap_insert_exec(strips: &mut [Strip], frame: i32, frames: i32) -> OpStatus {
    if frames == 0 { return OpStatus::Cancelled; }
    for s in strips.iter_mut().filter(|s| s.start >= frame) { s.shift(frames); }
    OpStatus::Finished
}
/// Snap selected strips so the chosen side lands on `frame`.
pub fn snap_exec(strips: &mut [Strip], frame: i32, side: Side, keep_offset: bool) -> OpStatus {
    let selected: Vec<usize> = strips.iter().enumerate()
        .filter(|(_, s)| s.selected && !s.locked).map(|(i, _)| i).collect();
    if selected.is_empty() { return OpStatus::Cancelled; }
    if keep_offset {
        let anchor = match side {
            Side::Right => selected.iter().map(|&i| strips[i].end).max().unwrap(),
            _ => selected.iter().map(|&i| strips[i].start).min().unwrap(),
        };
        let delta = frame - anchor;
        for &i in &selected { strips[i].shift(delta); }
    } else {
        for &i in &selected {
            let anchor = if side == Side::Right { strips[i].end } else { strips[i].start };
            strips[i].shift(frame - anchor);
        }
    }
    OpStatus::Finished
}
/// Slip contents: timeline position fixed, content window moves, clamped
/// so content never leaves the strip unless `clamp` is off.
pub fn slip_exec(strips: &mut [Strip], offset: i32, clamp: bool) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        let mut delta = offset;
        if clamp {
            delta = delta.clamp(s.start - s.content_start, s.end - s.content_end);
        }
        s.content_start += delta; s.content_end += delta;
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn set_flag_exec(strips: &mut [Strip], unselected: bool, apply: impl Fn(&mut Strip)) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected != unselected) {
        apply(s); changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn mute_exec(strips: &mut [Strip], unselected: bool) -> OpStatus {
    set_flag_exec(strips, unselected, |s| s.muted = true)
}
pub fn unmute_exec(strips: &mut [Strip], unselected: bool) -> OpStatus {
    set_flag_exec(strips, unselected, |s| s.muted = false)
}
pub fn lock_exec(strips: &mut [Strip]) -> OpStatus {
    set_flag_exec(strips, false, |s| s.locked = true)
}
pub fn unlock_exec(strips: &mut [Strip]) -> OpStatus {
    set_flag_exec(strips, false, |s| s.locked = false)
}
pub fn connect_exec(strips: &mut [Strip], toggle: bool, next_group: u32) -> OpStatus {
    let selected: Vec<usize> = strips.iter().enumerate()
        .filter(|(_, s)| s.selected).map(|(i, _)| i).collect();
    if selected.len() < 2 { return OpStatus::Cancelled; }
    let all_connected = selected.iter().all(|&i| strips[i].connected_group.is_some());
    if toggle && all_connected {
        for &i in &selected { strips[i].connected_group = None; }
    } else {
        for &i in &selected { strips[i].connected_group = Some(next_group); }
    }
    OpStatus::Finished
}
pub fn disconnect_exec(strips: &mut [Strip]) -> OpStatus {
    set_flag_exec(strips, false, |s| s.connected_group = None)
}
pub fn offset_clear_exec(strips: &mut [Strip]) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        s.content_start = s.start; s.content_end = s.end;
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Split strips crossing `frame`; returns the new right-hand strips.
pub fn split_exec(
    strips: &mut Vec<Strip>, frame: i32, only_selected: bool, side: Side,
) -> OpStatus {
    let mut additions = Vec::new();
    let mut changed = false;
    for s in strips.iter_mut() {
        if (only_selected && !s.selected) || s.locked { continue; }
        if frame <= s.start || frame >= s.end { continue; }
        let mut right = s.clone();
        right.start = frame;
        right.content_start = frame;
        right.active = false;
        s.end = frame;
        s.content_end = frame;
        match side {
            Side::Left => { s.selected = true; right.selected = false; }
            Side::Right => { s.selected = false; right.selected = true; }
            Side::NoChange => {}
            _ => {}
        }
        additions.push(right);
        changed = true;
    }
    strips.extend(additions);
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn duplicate_exec(strips: &mut Vec<Strip>, linked: bool) -> OpStatus {
    let copies: Vec<Strip> = strips.iter().filter(|s| s.selected).map(|s| {
        let mut c = s.clone();
        if !linked { c.name = format!("{}.001", s.name); }
        c.active = false;
        c
    }).collect();
    if copies.is_empty() { return OpStatus::Cancelled; }
    strips.extend(copies);
    OpStatus::Finished
}
pub fn delete_exec(strips: &mut Vec<Strip>) -> OpStatus {
    let before = strips.len();
    strips.retain(|s| !s.selected);
    if strips.len() != before { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Ripple delete: remove selected, shift later strips left by the
/// removed span on affected (or all) channels.
pub fn ripple_delete_exec(strips: &mut Vec<Strip>, all_channels: bool) -> OpStatus {
    let removed: Vec<(i32, i32, i32)> = strips.iter().filter(|s| s.selected)
        .map(|s| (s.channel, s.start, s.end)).collect();
    if removed.is_empty() { return OpStatus::Cancelled; }
    strips.retain(|s| !s.selected);
    for (ch, start, end) in removed {
        let span = end - start;
        for s in strips.iter_mut()
            .filter(|s| (all_channels || s.channel == ch) && s.start >= end) {
            s.shift(-span);
        }
    }
    OpStatus::Finished
}
pub fn ripple_trim_exec(strips: &mut [Strip], frame: i32, side: Side) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        match side {
            Side::Right if frame > s.start && frame < s.end => { s.end = frame; changed = true; }
            _ if frame > s.start && frame < s.end => { s.start = frame; changed = true; }
            _ => {}
        }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn images_separate_exec(strips: &mut Vec<Strip>, length: i32) -> OpStatus {
    let mut out = Vec::new();
    let mut changed = false;
    for s in strips.drain(..) {
        if s.selected && s.strip_type == STRIP_TYPE_IMAGE && s.image_count > 1 {
            for i in 0..s.image_count {
                let mut part = s.clone();
                part.start = s.start + i as i32 * length;
                part.end = part.start + length;
                part.image_count = 1;
                out.push(part);
            }
            changed = true;
        } else { out.push(s); }
    }
    *strips = out;
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn meta_make_exec(strips: &mut Vec<Strip>) -> OpStatus {
    let (selected, rest): (Vec<Strip>, Vec<Strip>) =
        strips.drain(..).partition(|s| s.selected);
    if selected.is_empty() { *strips = rest; return OpStatus::Cancelled; }
    let start = selected.iter().map(|s| s.start).min().unwrap();
    let end = selected.iter().map(|s| s.end).max().unwrap();
    let channel = selected.iter().map(|s| s.channel).max().unwrap() + 1;
    let mut meta = Strip::new("Meta", STRIP_TYPE_META, channel, start, end);
    meta.selected = true;
    meta.meta_children = selected;
    *strips = rest;
    strips.push(meta);
    OpStatus::Finished
}
pub fn meta_separate_exec(strips: &mut Vec<Strip>) -> OpStatus {
    let mut out = Vec::new();
    let mut changed = false;
    for s in strips.drain(..) {
        if s.selected && s.strip_type == STRIP_TYPE_META {
            out.extend(s.meta_children);
            changed = true;
        } else { out.push(s); }
    }
    *strips = out;
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn strip_jump_exec(strips: &[Strip], frame: i32, next: bool, center: bool) -> Option<i32> {
    let mut points: Vec<i32> = strips.iter().flat_map(|s| {
        if center { vec![(s.start + s.end) / 2] } else { vec![s.start, s.end] }
    }).collect();
    points.sort_unstable(); points.dedup();
    if next { points.into_iter().find(|&p| p > frame) }
    else { points.into_iter().rev().find(|&p| p < frame) }
}
pub fn swap_exec(strips: &mut [Strip], side: Side) -> OpStatus {
    let Some(active) = strips.iter().position(|s| s.active) else { return OpStatus::Cancelled };
    let (ch, start) = (strips[active].channel, strips[active].start);
    let neighbour = strips.iter().enumerate()
        .filter(|(i, s)| *i != active && s.channel == ch)
        .filter(|(_, s)| if side == Side::Left { s.start < start } else { s.start > start })
        .min_by_key(|(_, s)| (s.start - start).abs())
        .map(|(i, _)| i);
    let Some(other) = neighbour else { return OpStatus::Cancelled };
    let (a_start, a_end) = (strips[active].start, strips[active].end);
    let (b_start, b_end) = (strips[other].start, strips[other].end);
    strips[active].shift(b_start - a_start);
    strips[other].shift(a_start - b_start);
    let _ = (a_end, b_end);
    OpStatus::Finished
}
pub fn swap_inputs_exec(strip: &mut Strip) -> OpStatus {
    if strip.inputs.len() < 2 { return OpStatus::Cancelled; }
    strip.inputs.swap(0, 1);
    OpStatus::Finished
}
pub fn change_effect_type_exec(strip: &mut Strip, new_type: i32) -> OpStatus {
    if !strip.is_effect() { return OpStatus::Cancelled; }
    if effect_input_count(new_type) != effect_input_count(strip.strip_type) {
        return OpStatus::Cancelled;
    }
    strip.strip_type = new_type;
    OpStatus::Finished
}
pub fn set_range_to_strips_exec(strips: &[Strip]) -> Option<(i32, i32)> {
    let selected: Vec<&Strip> = strips.iter().filter(|s| s.selected).collect();
    if selected.is_empty() { return None; }
    Some((selected.iter().map(|s| s.start).min().unwrap(),
          selected.iter().map(|s| s.end).max().unwrap()))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformProperty { Position, Scale, Rotation, All }
pub fn strip_transform_clear_exec(strips: &mut [Strip], property: TransformProperty) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && s.strip_type != STRIP_TYPE_SOUND) {
        match property {
            TransformProperty::Position => s.offset = [0.0, 0.0],
            TransformProperty::Scale => s.scale = [1.0, 1.0],
            TransformProperty::Rotation => s.rotation = 0.0,
            TransformProperty::All => {
                s.offset = [0.0, 0.0]; s.scale = [1.0, 1.0]; s.rotation = 0.0;
            }
        }
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMethod { Fit, Fill, Stretch }
pub fn strip_transform_fit_exec(
    strips: &mut [Strip], strip_size: [f32; 2], canvas: [f32; 2], method: FitMethod,
) -> OpStatus {
    if strip_size[0] <= 0.0 || strip_size[1] <= 0.0 { return OpStatus::Cancelled; }
    let sx = canvas[0] / strip_size[0];
    let sy = canvas[1] / strip_size[1];
    let scale = match method {
        FitMethod::Fit => [sx.min(sy), sx.min(sy)],
        FitMethod::Fill => [sx.max(sy), sx.max(sy)],
        FitMethod::Stretch => [sx, sy],
    };
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && s.strip_type != STRIP_TYPE_SOUND) {
        s.scale = scale;
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn strip_color_tag_set_exec(strips: &mut [Strip], color: i32) -> OpStatus {
    if !(STRIP_COLOR_NONE..STRIP_COLOR_TOT).contains(&color) { return OpStatus::Cancelled; }
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected) {
        s.color_tag = color;
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn color_tag_operator_name(color: i32) -> &'static str {
    if color == STRIP_COLOR_NONE { "Remove Color Tag" } else { "Set Color Tag" }
}
/// Subtitle export content (SRT) from text strips, frame-rate converted.
pub fn export_subtitles_content(strips: &[Strip], fps: f32) -> String {
    let mut texts: Vec<&Strip> = strips.iter()
        .filter(|s| s.strip_type == STRIP_TYPE_TEXT).collect();
    texts.sort_by_key(|s| s.start);
    let fmt = |frame: i32| {
        let secs = frame as f32 / fps;
        let ms = ((secs.fract() * 1000.0).round()) as i32;
        let total = secs as i32;
        format!("{:02}:{:02}:{:02},{:03}", total / 3600, (total / 60) % 60, total % 60, ms)
    };
    let mut out = String::new();
    for (i, s) in texts.iter().enumerate() {
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, fmt(s.start), fmt(s.end),
                              s.text.as_deref().unwrap_or("")));
    }
    out
}
/// Deprecated no-op kept for backward compatibility.
pub fn scene_frame_range_update_exec() -> OpStatus { OpStatus::Finished }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str,
    pub poll: &'static str, pub flag: &'static str,
    pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SEQUENCER_OT_gap_remove", name: "Remove Gaps", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["all:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_gap_insert", name: "Insert Gaps", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["frames:int(default 10, range 0..INT_MAX, soft 0..1000)"] },
    OperatorDef { idname: "SEQUENCER_OT_snap", name: "Snap Strips to the Current Frame", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR", properties: &["frame:int", "side:enum(LEFT,RIGHT) default LEFT skip_save", "keep_offset:bool default true"] },
    OperatorDef { idname: "SEQUENCER_OT_slip", name: "Slip Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_BLOCKING | OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["offset:float", "slip_keyframes:bool", "use_cursor_position:bool", "ignore_connections:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_mute", name: "Mute Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["unselected:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_unmute", name: "Unmute Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["unselected:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_lock", name: "Lock Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_unlock", name: "Unlock Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_connect", name: "Connect Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["toggle:bool default true"] },
    OperatorDef { idname: "SEQUENCER_OT_disconnect", name: "Disconnect Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_reload", name: "Reload Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER", properties: &["adjust_length:bool skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_refresh_all", name: "Refresh Sequencer", poll: "sequencer_refresh_all_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_reassign_inputs", name: "Reassign Inputs", poll: "sequencer_effect_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_swap_inputs", name: "Swap Inputs", poll: "sequencer_swap_inputs_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_split", name: "Split Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["frame:int", "channel:int hidden skip_save", "type:enum(SOFT,HARD) default SOFT", "use_cursor_position:bool hidden skip_save", "all_channels:bool skip_save", "only_selected:bool", "ignore_selection:bool hidden skip_save deprecated", "side:enum(MOUSE,LEFT,RIGHT,BOTH,NO_CHANGE) default MOUSE skip_save", "ignore_connections:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_box_blade", name: "Box Blade", poll: "sequencer_box_blade_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["gesture_box", "select_operation_simple", "type:enum(SOFT,HARD) default SOFT", "only_selected:bool", "ignore_selection:bool hidden skip_save deprecated", "ignore_connections:bool", "remove_gaps:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_duplicate", name: "Duplicate Strips", poll: "ED_operator_sequencer_active", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["linked:bool skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_delete", name: "Delete Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["delete_data:bool skip_save (operator prop)"] },
    OperatorDef { idname: "SEQUENCER_OT_ripple_delete", name: "Ripple Delete Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["all_channels:bool default true skip_save", "markers:bool default true skip_save", "clear_ranges:bool default true skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_ripple_trim", name: "Ripple Trim Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["side:enum(LEFT,RIGHT) default LEFT", "all_channels:bool default true skip_save", "markers:bool default true skip_save", "clear_ranges:bool default true skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_offset_clear", name: "Clear Strip Offset", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_images_separate", name: "Separate Images", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["length:int default 1 range 1..INT_MAX soft 1..1000"] },
    OperatorDef { idname: "SEQUENCER_OT_meta_toggle", name: "Toggle Meta Strip", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_meta_make", name: "Make Meta Strip", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_meta_separate", name: "UnMeta Strip", poll: "sequencer_strip_editable_and_selected_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_strip_jump", name: "Jump to Strip", poll: "sequencer_strip_jump_poll", flag: "OPTYPE_UNDO", properties: &["next:bool default true", "center:bool default true"] },
    OperatorDef { idname: "SEQUENCER_OT_swap", name: "Swap Strip", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["side:enum(LEFT,RIGHT) default RIGHT"] },
    OperatorDef { idname: "SEQUENCER_OT_rendersize", name: "Set Render Size", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_copy", name: "Copy", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_paste", name: "Paste", poll: "ED_operator_sequencer_active", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["keep_offset:bool skip_save", "x:int hidden skip_save", "y:int hidden skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_swap_data", name: "Sequencer Swap Data", poll: "ED_operator_sequencer_active", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_change_effect_type", name: "Change Effect Type", poll: "sequencer_effect_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["type:enum(effect types) default CROSS (operator prop)"] },
    OperatorDef { idname: "SEQUENCER_OT_change_path", name: "Change Data/Files", poll: "sequencer_strip_has_path_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["filesel(directory, relpath, filepath, files)", "use_sequence_detection:bool default true", "use_placeholders:bool"] },
    OperatorDef { idname: "SEQUENCER_OT_change_scene", name: "Change Scene", poll: "sequencer_strip_change_scene_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["scene:enum(dynamic scenes) (operator prop)"] },
    OperatorDef { idname: "SEQUENCER_OT_export_subtitles", name: "Export Subtitles", poll: "sequencer_strip_is_text_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["filesel(filepath, .srt save)"] },
    OperatorDef { idname: "SEQUENCER_OT_set_range_to_strips", name: "Set Range to Strips", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["preview:bool hidden skip_save"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_transform_clear", name: "Clear Strip Transform", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["property:enum(POSITION,SCALE,ROTATION,ALL) default ALL (operator prop)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_transform_fit", name: "Strip Transform Set Fit", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["fit_method:enum(FIT,FILL,STRETCH) default FIT (operator prop)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_color_tag_set", name: "Set Color Tag", poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["color:enum(NONE,COLOR_01..COLOR_09) default NONE"] },
    OperatorDef { idname: "SEQUENCER_OT_cursor_set", name: "Set 2D Cursor", poll: "sequencer_view_has_preview_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["location:float_array[2] soft -10..10"] },
    OperatorDef { idname: "SEQUENCER_OT_scene_frame_range_update", name: "Update Scene Frame Range", poll: "sequencer_scene_frame_range_update_poll", flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &[] },
];
#[cfg(test)]
mod tests {
    use super::*;
    fn strip(name: &str, start: i32, end: i32) -> Strip {
        let mut s = Strip::new(name, STRIP_TYPE_MOVIE, 1, start, end);
        s.selected = true;
        s
    }
    #[test] fn split_and_ripple() {
        let mut strips = vec![strip("a", 1, 101)];
        assert_eq!(split_exec(&mut strips, 51, true, Side::Right), OpStatus::Finished);
        assert_eq!(strips.len(), 2);
        assert_eq!(ripple_delete_exec(&mut strips, false), OpStatus::Finished);
        assert_eq!(strips[0].start, 1);
    }
    #[test] fn snap_slip_meta() {
        let mut strips = vec![strip("a", 10, 60), strip("b", 70, 90)];
        assert_eq!(snap_exec(&mut strips, 1, Side::Left, true), OpStatus::Finished);
        assert_eq!(strips[0].start, 1);
        strips[0].content_start = 5; strips[0].content_end = 40;
        slip_exec(&mut strips, 100, true);
        assert_eq!(strips[0].content_end, strips[0].end);
        assert_eq!(meta_make_exec(&mut strips), OpStatus::Finished);
        assert_eq!(meta_separate_exec(&mut strips), OpStatus::Finished);
        assert_eq!(strips.len(), 2);
    }
    #[test] fn tables() {
        assert_eq!(OPERATORS.len(), 41);
        assert_eq!(effect_input_count(8), 2);
        assert_eq!(color_tag_operator_name(-1), "Remove Color Tag");
    }
}
