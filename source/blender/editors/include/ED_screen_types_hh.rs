//! Screen animation-playback and action-zone types: playback state
//! stored on the screen animation timer, direction/sync modes,
//! pre-scrubbing capture, and action-zone kinds. Frame stepping and
//! lag/frame-drop accounting are real logic over stand-in ids.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_screen_types.hh";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

pub mod animplay_flag {
    pub const REVERSE: i16 = 1 << 0;
    pub const JUMPED: i16 = 1 << 1;
    pub const SYNC: i16 = 1 << 2;
    pub const NO_SYNC: i16 = 1 << 3;
    pub const USE_NEXT_FRAME: i16 = 1 << 4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum PlaybackDirection { Backwards = -1, Forwards = 1 }
impl PlaybackDirection {
    pub fn step(self) -> i32 { self as i32 }
    pub fn flipped(self) -> Self {
        match self { Self::Forwards => Self::Backwards, Self::Backwards => Self::Forwards }
    }
    pub fn from_mode(mode: i32) -> Self {
        if mode < 0 { Self::Backwards } else { Self::Forwards }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum PlaySyncMode { Unchanged = -1, Off = 0, On = 1 }
impl PlaySyncMode {
    /// Resolve against the scene frame-drop setting.
    pub fn resolves_to_sync(self, scene_frame_drop: bool) -> bool {
        match self { Self::On => true, Self::Off => false, Self::Unchanged => scene_frame_drop }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ActionZoneType {
    Area = 1, Region = 2, RegionQuad = 3, Fullscreen = 4, RegionScroll = 5,
}
impl ActionZoneType {
    pub fn from_raw(v: i32) -> Option<Self> {
        Some(match v { 1 => Self::Area, 2 => Self::Region, 3 => Self::RegionQuad,
            4 => Self::Fullscreen, 5 => Self::RegionScroll, _ => return None })
    }
    pub fn splits_or_swaps_areas(self) -> bool { self == Self::Area }
    pub fn resizes_region(self) -> bool {
        matches!(self, Self::Region | Self::RegionQuad | Self::RegionScroll)
    }
}

/// Playback data hung off the screen animation timer. Region/scene/
/// view-layer are identity tokens only (compared, never dereferenced).
#[derive(Clone, Debug)]
pub struct ScreenAnimData {
    pub region: Option<u64>,
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub do_scene_syncing: bool,
    pub use_seq_scenestrip_range: bool,
    pub redraws: i16,
    pub flag: i16,
    pub sfra: i32,
    pub nextfra: i32,
    pub lagging_frame_count: f64,
    pub from_anim_edit: bool,
}

impl ScreenAnimData {
    pub fn new(scene: u64, sfra: i32, direction: PlaybackDirection, sync: PlaySyncMode) -> Self {
        let mut flag = 0;
        if direction == PlaybackDirection::Backwards { flag |= animplay_flag::REVERSE; }
        match sync {
            PlaySyncMode::On => flag |= animplay_flag::SYNC,
            PlaySyncMode::Off => flag |= animplay_flag::NO_SYNC,
            PlaySyncMode::Unchanged => {}
        }
        Self { region: None, scene: Some(scene), view_layer: None,
            do_scene_syncing: false, use_seq_scenestrip_range: false,
            redraws: 0, flag, sfra, nextfra: sfra, lagging_frame_count: 0.0,
            from_anim_edit: false }
    }
    pub fn direction(&self) -> PlaybackDirection {
        if self.flag & animplay_flag::REVERSE != 0 { PlaybackDirection::Backwards }
        else { PlaybackDirection::Forwards }
    }
    pub fn syncs(&self, scene_frame_drop: bool) -> bool {
        if self.flag & animplay_flag::NO_SYNC != 0 { return false; }
        if self.flag & animplay_flag::SYNC != 0 { return true; }
        scene_frame_drop
    }
    pub fn queue_next_frame(&mut self, frame: i32) {
        self.nextfra = frame;
        self.flag |= animplay_flag::USE_NEXT_FRAME;
    }
    /// Next frame to display inside `[start, end]`, honouring a queued
    /// frame, direction, wrap (marking JUMPED) and accumulated lag when
    /// syncing. Returns the frame and whether playback wrapped.
    pub fn advance(&mut self, current: i32, start: i32, end: i32, scene_frame_drop: bool) -> (i32, bool) {
        let (lo, hi) = if start <= end { (start, end) } else { (end, start) };
        if self.flag & animplay_flag::USE_NEXT_FRAME != 0 {
            self.flag &= !animplay_flag::USE_NEXT_FRAME;
            return (self.nextfra.clamp(lo, hi), false);
        }
        let mut step = self.direction().step();
        if self.syncs(scene_frame_drop) && self.lagging_frame_count >= 1.0 {
            let drop = self.lagging_frame_count.floor() as i32;
            step += drop * self.direction().step();
            self.lagging_frame_count -= drop as f64;
        }
        let mut next = current + step;
        let mut wrapped = false;
        if next > hi { next = lo + (next - hi - 1).rem_euclid((hi - lo + 1).max(1)); wrapped = true; }
        if next < lo { next = hi - (lo - next - 1).rem_euclid((hi - lo + 1).max(1)); wrapped = true; }
        if wrapped { self.flag |= animplay_flag::JUMPED; } else { self.flag &= !animplay_flag::JUMPED; }
        self.redraws = self.redraws.saturating_add(1);
        (next, wrapped)
    }
    pub fn note_lag(&mut self, elapsed_frames: f64) {
        if elapsed_frames > 1.0 { self.lagging_frame_count += elapsed_frames - 1.0; }
    }
}

/// State captured when scrubbing starts, consumed to resume playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreScrubbingState {
    pub play_sync: PlaySyncMode,
    pub play_mode: PlaybackDirection,
}
impl Default for PreScrubbingState {
    fn default() -> Self {
        Self { play_sync: PlaySyncMode::Unchanged, play_mode: PlaybackDirection::Forwards }
    }
}
impl PreScrubbingState {
    pub fn capture(data: &ScreenAnimData) -> Self {
        let play_sync = if data.flag & animplay_flag::SYNC != 0 { PlaySyncMode::On }
            else if data.flag & animplay_flag::NO_SYNC != 0 { PlaySyncMode::Off }
            else { PlaySyncMode::Unchanged };
        Self { play_sync, play_mode: data.direction() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advance_wraps_and_marks_jumped() {
        let mut d = ScreenAnimData::new(1, 1, PlaybackDirection::Forwards, PlaySyncMode::Off);
        assert_eq!(d.advance(10, 1, 10, false), (1, true));
        assert!(d.flag & animplay_flag::JUMPED != 0);
        assert_eq!(d.advance(1, 1, 10, false), (2, false));
    }
    #[test]
    fn queued_frame_and_sync_drop() {
        let mut d = ScreenAnimData::new(1, 5, PlaybackDirection::Backwards, PlaySyncMode::On);
        d.queue_next_frame(99);
        assert_eq!(d.advance(5, 1, 10, false).0, 10);
        d.note_lag(3.5);
        assert_eq!(d.advance(10, 1, 10, false).0, 7);
    }
}
