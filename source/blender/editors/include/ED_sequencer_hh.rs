//! Video Sequencer editor interface: strip selection and handle
//! picking, mask-edit / preview polls, special-preview state, scene
//! strip time/range synchronisation, clamped view bounds, ripple
//! operator properties, and macro registration. Strip data is a
//! stand-in table; selection/picking/sync math is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_sequencer.hh";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: sequencer scene/strip execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StripHandle { None = 0, Left = 1, Right = 2 }

#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub channel: i32,
    pub start: f32,
    pub end: f32,
    pub selected: bool,
    pub handle_left_selected: bool,
    pub handle_right_selected: bool,
    pub locked: bool,
    pub is_scene_strip: bool,
    pub scene: Option<u64>,
}
impl Strip {
    pub fn length(&self) -> f32 { self.end - self.start }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.start && frame < self.end
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StripSelection {
    pub strip1: Option<u64>,
    pub strip2: Option<u64>,
    pub handle: StripHandle,
}
impl Default for StripHandle { fn default() -> Self { Self::None } }

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerAction {
    RegisterMacro(&'static str),
    SyncSceneTime { scene: u64, frame: i32 },
    SyncSceneRange { scene: u64, start: i32, end: i32 },
    SetSpecialPreview { strip: u64 },
    ClearSpecialPreview,
}

pub fn deselect_all_strips(strips: &mut [Strip]) -> bool {
    let mut any = false;
    for s in strips.iter_mut() {
        any |= s.selected || s.handle_left_selected || s.handle_right_selected;
        s.selected = false;
        s.handle_left_selected = false;
        s.handle_right_selected = false;
    }
    any
}

pub fn select_strip_single(strips: &mut [Strip], id: u64, deselect_all: bool) {
    if deselect_all { deselect_all_strips(strips); }
    for s in strips.iter_mut() {
        if s.id == id { s.selected = true; }
    }
}

pub fn selected_strips(strips: &[Strip]) -> Vec<u64> {
    strips.iter().filter(|s| s.selected).map(|s| s.id).collect()
}

pub fn can_select_handle(strip: &Strip) -> bool { !strip.locked }
pub fn handle_is_selected(strip: &Strip, handle: StripHandle) -> bool {
    match handle {
        StripHandle::Left => strip.handle_left_selected,
        StripHandle::Right => strip.handle_right_selected,
        StripHandle::None => false,
    }
}

/// Pick the topmost strip at (frame, channel); within `handle_px`
/// frames of an edge the corresponding handle is reported, and a
/// second strip sharing that edge is reported as `strip2`.
pub fn pick_strip_and_handle(strips: &[Strip], frame: f32, channel: i32,
                             handle_width: f32) -> StripSelection {
    let hit = strips.iter()
        .filter(|s| s.channel == channel && frame >= s.start - handle_width
            && frame <= s.end + handle_width)
        .max_by_key(|s| s.channel);
    let Some(hit) = hit else { return StripSelection::default() };
    let handle = if (frame - hit.start).abs() <= handle_width { StripHandle::Left }
        else if (frame - hit.end).abs() <= handle_width { StripHandle::Right }
        else { StripHandle::None };
    let neighbour = match handle {
        StripHandle::Left => strips.iter().find(|s| s.id != hit.id
            && s.channel == channel && (s.end - hit.start).abs() < 0.001),
        StripHandle::Right => strips.iter().find(|s| s.id != hit.id
            && s.channel == channel && (s.start - hit.end).abs() < 0.001),
        StripHandle::None => None,
    };
    StripSelection { strip1: Some(hit.id), strip2: neighbour.map(|s| s.id), handle }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpaceSeqState {
    pub view_type: i32, // 0 strips, 1 preview, 2 mask
    pub has_mask: bool,
    pub show_imbuf: bool,
}
pub const SEQ_VIEW_PREVIEW: i32 = 1;
pub const SEQ_VIEW_MASK: i32 = 2;

pub fn check_show_maskedit(space: &SpaceSeqState, scene_has_mask_strip: bool) -> bool {
    space.view_type == SEQ_VIEW_MASK && (space.has_mask || scene_has_mask_strip)
}
pub fn maskedit_mask_poll(space: &SpaceSeqState) -> bool {
    space.view_type == SEQ_VIEW_MASK && space.has_mask
}
pub fn maskedit_poll(space: &SpaceSeqState, scene_has_mask_strip: bool) -> bool {
    check_show_maskedit(space, scene_has_mask_strip)
}
pub fn check_show_imbuf(space: &SpaceSeqState) -> bool {
    space.view_type == SEQ_VIEW_PREVIEW && space.show_imbuf
}
pub fn check_show_strip(space: &SpaceSeqState) -> bool {
    space.view_type != SEQ_VIEW_MASK
}
pub fn has_playback_animation(strips: &[Strip], current_frame: f32) -> bool {
    strips.iter().any(|s| s.contains_frame(current_frame))
}

#[derive(Clone, Debug, Default)]
pub struct SpecialPreview { pub strip: Option<u64> }
impl SpecialPreview {
    pub fn get(&self) -> Option<u64> { self.strip }
    pub fn set(&mut self, strips: &[Strip], frame: f32, channel: i32) -> Option<SequencerAction> {
        let pick = pick_strip_and_handle(strips, frame, channel, 0.0);
        self.strip = pick.strip1;
        self.strip.map(|strip| SequencerAction::SetSpecialPreview { strip })
    }
    pub fn clear(&mut self) -> SequencerAction {
        self.strip = None;
        SequencerAction::ClearSpecialPreview
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenePlaybackRange { pub start: i32, pub end: i32 }

/// Scene strip under the playhead, if any.
pub fn scene_strip_at(strips: &[Strip], frame: f32) -> Option<&Strip> {
    strips.iter().filter(|s| s.is_scene_strip && s.contains_frame(frame))
        .max_by_key(|s| s.channel)
}
pub fn is_scene_time_sync_needed(strips: &[Strip], frame: f32, sync_enabled: bool) -> bool {
    sync_enabled && scene_strip_at(strips, frame).is_some()
}
pub fn is_scene_frame_range_from_strip_needed(strips: &[Strip], frame: f32,
                                              use_strip_range: bool) -> bool {
    use_strip_range && scene_strip_at(strips, frame).is_some()
}
pub fn get_scene_strip_frame_range(strips: &[Strip], frame: f32) -> Option<ScenePlaybackRange> {
    scene_strip_at(strips, frame).map(|s| ScenePlaybackRange {
        start: s.start.round() as i32, end: (s.end.round() as i32 - 1).max(s.start.round() as i32),
    })
}
pub fn sync_active_scene_and_time(strips: &[Strip], frame: f32) -> Option<SequencerAction> {
    let strip = scene_strip_at(strips, frame)?;
    let scene = strip.scene?;
    Some(SequencerAction::SyncSceneTime {
        scene, frame: (frame - strip.start).round() as i32 })
}
pub fn sync_sequencer_scene_strip_range(strips: &[Strip], frame: f32) -> Option<SequencerAction> {
    let strip = scene_strip_at(strips, frame)?;
    let range = get_scene_strip_frame_range(strips, frame)?;
    Some(SequencerAction::SyncSceneRange {
        scene: strip.scene?, start: range.start, end: range.end })
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }

/// View bounds clamped so the strip area never scrolls past content
/// by more than `margin` frames / one channel.
pub fn sequencer_clamped_view_bounds(strips: &[Strip], view: Rctf, margin: f32) -> Rctf {
    if strips.is_empty() { return view; }
    let content_min = strips.iter().map(|s| s.start).fold(f32::INFINITY, f32::min);
    let content_max = strips.iter().map(|s| s.end).fold(f32::NEG_INFINITY, f32::max);
    let chan_max = strips.iter().map(|s| s.channel).max().unwrap_or(0) as f32;
    let width = (view.xmax - view.xmin).max(1.0);
    let mut xmin = view.xmin.clamp(content_min - margin, (content_max + margin - width).max(content_min - margin));
    if xmin > content_max + margin - width && content_max + margin - width >= content_min - margin {
        xmin = content_max + margin - width;
    }
    Rctf { xmin, xmax: xmin + width,
        ymin: view.ymin.max(-1.0), ymax: view.ymax.min(chan_max + 2.0).max(view.ymin.max(-1.0) + 1.0) }
}

pub mod ripple_flag {
    pub const NONE: i32 = 0;
    pub const ALL: i32 = 1 << 0;
    pub const MARKERS: i32 = 1 << 1;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RippleProperties { pub ripple_all: bool, pub ripple_markers: bool }
pub fn operator_properties_ripple(options: i32) -> RippleProperties {
    RippleProperties {
        ripple_all: options & ripple_flag::ALL != 0,
        ripple_markers: options & ripple_flag::MARKERS != 0,
    }
}

pub const SEQUENCER_MACROS: &[&str] = &[
    "SEQUENCER_OT_duplicate_move", "SEQUENCER_OT_split",
    "SEQUENCER_OT_slide", "SEQUENCER_OT_transform",
];
pub fn operatormacros_sequencer() -> Vec<SequencerAction> {
    SEQUENCER_MACROS.iter().map(|id| SequencerAction::RegisterMacro(id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip(id: u64, start: f32, end: f32) -> Strip {
        Strip { id, channel: 1, start, end, selected: false,
            handle_left_selected: false, handle_right_selected: false,
            locked: false, is_scene_strip: false, scene: None }
    }
    #[test]
    fn pick_handle_and_neighbour() {
        let strips = vec![strip(1, 0.0, 10.0), strip(2, 10.0, 20.0)];
        let pick = pick_strip_and_handle(&strips, 10.0, 1, 0.5);
        assert_eq!(pick.strip1, Some(1));
        assert_eq!(pick.handle, StripHandle::Right);
        assert_eq!(pick.strip2, Some(2));
    }
    #[test]
    fn scene_strip_range() {
        let mut s = strip(1, 10.0, 40.0);
        s.is_scene_strip = true; s.scene = Some(9);
        assert_eq!(get_scene_strip_frame_range(&[s], 15.0),
            Some(ScenePlaybackRange { start: 10, end: 39 }));
    }
}
