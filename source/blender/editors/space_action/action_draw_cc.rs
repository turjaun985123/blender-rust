//! Drawing for the Action editor: channel names, keyframe strips, backdrops
//! and the Timeline cache display.
//! Original: `source/blender/editors/space_action/action_draw.cc` (963 lines).
//! STATUS: written-partial — draw-plan/layout data + cache segment logic;
//! omitted: GPU immediate-mode drawing, theme lookup, text rendering.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_draw.cc";
pub const ORIGINAL_LINES: u32 = 963;
pub const STATUS: &str = "written-partial";
pub const EXTRA_SCROLL_PAD: f32 = 100.0;
// Verified DNA_action_types.h cache-display bits.
pub const TIME_CACHE_DISPLAY: u32 = 1 << 0;
pub const TIME_CACHE_SOFTBODY: u32 = 1 << 1;
pub const TIME_CACHE_PARTICLES: u32 = 1 << 2;
pub const TIME_CACHE_CLOTH: u32 = 1 << 3;
pub const TIME_CACHE_SMOKE: u32 = 1 << 4;
pub const TIME_CACHE_DYNAMICPAINT: u32 = 1 << 5;
pub const TIME_CACHE_RIGIDBODY: u32 = 1 << 6;
pub const TIME_CACHE_SIMULATION_NODES: u32 = 1 << 7;
pub const TIME_CACHE_COMPOSITOR: u32 = 1 << 8;
/// Group-colour overlay alpha used when channel group colours are shown.
pub const GROUP_COLOR_ALPHA: u8 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    Summary, ActionSlot, Scene, Object, Action, Group, FCurve,
    GreasePencilCel, GreasePencilGroup, GreasePencilData, GreasePencilFrame,
    MaskLayer, NlaStrip, None,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelRow {
    pub name: String, pub kind: ChannelKind, pub selected: bool,
    pub expanded: bool, pub indent: i32, pub group_color: Option<[u8; 3]>,
    pub missing_id: bool,
}
/// Theme colour slot chosen for a channel row (draw_channel_names logic).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSlot { Channel, ChannelSelect, AnimActive, Group, GroupActive,
                     DopeSheetChannelOb, DopeSheetChannelSubOb }
pub fn row_theme_slot(row: &ChannelRow) -> ThemeSlot {
    match row.kind {
        ChannelKind::Summary => ThemeSlot::AnimActive,
        ChannelKind::Group | ChannelKind::GreasePencilGroup =>
            if row.selected { ThemeSlot::GroupActive } else { ThemeSlot::Group },
        ChannelKind::GreasePencilData => ThemeSlot::DopeSheetChannelSubOb,
        ChannelKind::Scene | ChannelKind::Object | ChannelKind::ActionSlot =>
            ThemeSlot::DopeSheetChannelOb,
        _ => if row.selected { ThemeSlot::ChannelSelect } else { ThemeSlot::Channel },
    }
}
/// One planned row in the channels region.
#[derive(Clone, Debug, PartialEq)]
pub struct RowDrawPlan {
    pub y_min: f32, pub y_max: f32, pub theme: ThemeSlot,
    pub backdrop_alpha_divisor: u32, pub label: String,
    pub show_expand_toggle: bool, pub group_overlay_alpha: Option<u8>,
}
pub fn plan_channel_names(rows: &[ChannelRow], row_height: f32, top: f32,
                          show_group_colors: bool) -> Vec<RowDrawPlan> {
    rows.iter().enumerate().map(|(i, row)| {
        let y_max = top - i as f32 * row_height;
        RowDrawPlan {
            y_min: y_max - row_height, y_max,
            theme: row_theme_slot(row),
            backdrop_alpha_divisor: 2, // backdrop at half alpha upstream
            label: if row.missing_id { format!("{} (missing)", row.name) } else { row.name.clone() },
            show_expand_toggle: matches!(row.kind, ChannelKind::Group | ChannelKind::Summary
                | ChannelKind::Object | ChannelKind::Action | ChannelKind::GreasePencilGroup),
            group_overlay_alpha: if show_group_colors && row.group_color.is_some() {
                Some(GROUP_COLOR_ALPHA) } else { None },
        }
    }).collect()
}

/// Keyframe strip segment for one channel (draw_channel_strips / backdrops).
#[derive(Clone, Debug, PartialEq)]
pub struct StripPlan {
    pub channel: String, pub frame_start: f32, pub frame_end: f32,
    pub selected_frames: Vec<f32>, pub show_interpolation: bool,
}
pub fn plan_strip(channel: &str, keys: &[(f32, bool)], show_interpolation: bool)
    -> Option<StripPlan>
{
    if keys.is_empty() { return None; }
    let start = keys.iter().map(|k| k.0).fold(f32::INFINITY, f32::min);
    let end = keys.iter().map(|k| k.0).fold(f32::NEG_INFINITY, f32::max);
    Some(StripPlan { channel: channel.into(), frame_start: start, frame_end: end,
        selected_frames: keys.iter().filter(|k| k.1).map(|k| k.0).collect(),
        show_interpolation })
}

/// Point-cache kinds (PTCACHE_TYPE_* stand-ins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtCacheKind { SoftBody, Particles, Cloth, SmokeDomain, SmokeHighRes,
                       DynamicPaint, RigidBody, Other }
/// timeline_cache_is_hidden_by_setting.
pub fn cache_hidden_by_setting(kind: PtCacheKind, cache_display: u32) -> bool {
    let bit = match kind {
        PtCacheKind::SoftBody => TIME_CACHE_SOFTBODY,
        PtCacheKind::Particles => TIME_CACHE_PARTICLES,
        PtCacheKind::Cloth => TIME_CACHE_CLOTH,
        PtCacheKind::SmokeDomain | PtCacheKind::SmokeHighRes => TIME_CACHE_SMOKE,
        PtCacheKind::DynamicPaint => TIME_CACHE_DYNAMICPAINT,
        PtCacheKind::RigidBody => TIME_CACHE_RIGIDBODY,
        PtCacheKind::Other => return false,
    };
    cache_display & bit == 0
}
/// timeline_cache_color_get (verified RGBA values).
pub fn cache_color(kind: PtCacheKind) -> [f32; 4] {
    match kind {
        PtCacheKind::SoftBody => [1.0, 0.4, 0.02, 0.1],
        PtCacheKind::Particles => [1.0, 0.1, 0.02, 0.1],
        PtCacheKind::Cloth => [0.1, 0.1, 0.75, 0.1],
        PtCacheKind::SmokeDomain | PtCacheKind::SmokeHighRes => [0.2, 0.2, 0.2, 0.1],
        PtCacheKind::DynamicPaint => [1.0, 0.1, 0.75, 0.1],
        PtCacheKind::RigidBody => [1.0, 0.6, 0.0, 0.1],
        PtCacheKind::Other => [1.0, 0.0, 1.0, 0.1],
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheState { Baked, Outdated, Simulated }
/// timeline_cache_modify_color_based_on_state: returns (color, state_color).
pub fn modify_color_for_state(mut color: [f32; 4], state: CacheState)
    -> ([f32; 4], [f32; 4])
{
    let mut state_color = color;
    match state {
        CacheState::Baked => { color[3] = 1.0; state_color[3] = 1.0; }
        CacheState::Outdated => {
            color[3] = 0.7; state_color[3] = 0.7;
            for c in &mut state_color[..3] { *c *= 0.5; }
        }
        CacheState::Simulated => { color[3] = 0.7; state_color[3] = 0.7; }
    }
    (color, state_color)
}

/// Contiguous cached frame range (CacheRange).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheRange { pub start: i32, pub end: i32 }
impl CacheRange {
    pub fn contains(&self, frame: i32) -> bool { frame >= self.start && frame <= self.end }
    pub fn len(&self) -> i32 { (self.end - self.start + 1).max(0) }
}
/// Merge per-frame cached flags into segments
/// (timeline_cache_find_next_cached_segment / segments_count).
pub fn cached_segments(cached: &[(i32, bool)]) -> Vec<CacheRange> {
    let mut sorted: Vec<_> = cached.to_vec();
    sorted.sort_by_key(|c| c.0);
    let mut out: Vec<CacheRange> = Vec::new();
    for (frame, is_cached) in sorted {
        if !is_cached { continue; }
        match out.last_mut() {
            Some(last) if frame == last.end + 1 => last.end = frame,
            Some(last) if frame <= last.end => {}
            _ => out.push(CacheRange { start: frame, end: frame }),
        }
    }
    out
}
pub fn segments_count(cached: &[(i32, bool)]) -> usize { cached_segments(cached).len() }
pub fn find_next_cached_segment(cached: &[(i32, bool)], after: i32) -> Option<CacheRange> {
    cached_segments(cached).into_iter().find(|s| s.end > after)
}

/// Timeline cache draw plan for one cache (timeline_cache_draw_single).
#[derive(Clone, Debug, PartialEq)]
pub struct CacheDrawPlan {
    pub kind: PtCacheKind, pub rect: (f32, f32, f32, f32),
    pub color: [f32; 4], pub state_color: [f32; 4], pub segments: Vec<CacheRange>,
}
pub fn plan_cache_draw(kind: PtCacheKind, start_frame: i32, end_frame: i32,
                       state: CacheState, background: [f32; 4],
                       cached: &[(i32, bool)]) -> CacheDrawPlan {
    // Mix toward background by 0.6 to tone down, as upstream.
    let mut color = cache_color(kind);
    for i in 0..3 { color[i] += (background[i] - color[i]) * 0.6; }
    let (color, state_color) = modify_color_for_state(color, state);
    CacheDrawPlan { kind,
        rect: (start_frame as f32, 0.0, end_frame as f32, 1.0),
        color, state_color, segments: cached_segments(cached) }
}

/// Which cache rows the Timeline shows (timeline_draw_cache gating).
pub fn visible_cache_kinds(cache_display: u32, timeline_mode: bool) -> Vec<PtCacheKind> {
    if !timeline_mode || cache_display & TIME_CACHE_DISPLAY == 0 { return Vec::new(); }
    [PtCacheKind::SoftBody, PtCacheKind::Particles, PtCacheKind::Cloth,
     PtCacheKind::SmokeDomain, PtCacheKind::DynamicPaint, PtCacheKind::RigidBody]
        .into_iter().filter(|k| !cache_hidden_by_setting(*k, cache_display)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cache_visibility_and_colors() {
        assert!(cache_hidden_by_setting(PtCacheKind::Cloth, TIME_CACHE_DISPLAY));
        assert!(!cache_hidden_by_setting(PtCacheKind::Cloth, TIME_CACHE_CLOTH));
        assert_eq!(cache_color(PtCacheKind::Cloth), [0.1, 0.1, 0.75, 0.1]);
        assert!(visible_cache_kinds(TIME_CACHE_DISPLAY, true).is_empty());
        assert_eq!(visible_cache_kinds(TIME_CACHE_DISPLAY | TIME_CACHE_CLOTH, true),
                   vec![PtCacheKind::Cloth]);
        assert!(visible_cache_kinds(TIME_CACHE_DISPLAY | TIME_CACHE_CLOTH, false).is_empty());
    }
    #[test] fn segments_merge() {
        let cached = [(3,true),(1,true),(2,true),(5,true),(4,false),(6,true)];
        assert_eq!(cached_segments(&cached),
                   vec![CacheRange{start:1,end:3}, CacheRange{start:5,end:6}]);
        assert_eq!(segments_count(&cached), 2);
        assert_eq!(find_next_cached_segment(&cached, 3), Some(CacheRange{start:5,end:6}));
    }
    #[test] fn row_plan() {
        let rows = vec![ChannelRow { name: "Cube".into(), kind: ChannelKind::Object,
            selected: true, expanded: true, indent: 0, group_color: Some([255,0,0]),
            missing_id: false }];
        let plan = plan_channel_names(&rows, 20.0, 100.0, true);
        assert_eq!(plan[0].theme, ThemeSlot::DopeSheetChannelOb);
        assert_eq!(plan[0].group_overlay_alpha, Some(32));
        assert_eq!((plan[0].y_min, plan[0].y_max), (80.0, 100.0));
        let strip = plan_strip("loc", &[(1.0,true),(10.0,false)], true).unwrap();
        assert_eq!(strip.selected_frames, vec![1.0]);
        assert!(plan_strip("loc", &[], false).is_none());
    }
    #[test] fn state_colors() {
        let (c, s) = modify_color_for_state([1.0,0.5,0.0,0.1], CacheState::Outdated);
        assert_eq!(c[3], 0.7); assert_eq!(s[0], 0.5);
        let (c, _) = modify_color_for_state([1.0,0.5,0.0,0.1], CacheState::Baked);
        assert_eq!(c[3], 1.0);
    }
}
