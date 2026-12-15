//! Action / Dope Sheet / Timeline space type: creation, regions, listeners,
//! subtype switching, ID remap/foreach, blend I/O hooks.
//! Original: `source/blender/editors/space_action/space_action.cc` (1255 lines).
//! STATUS: written-partial — space/region tables + lifecycle/listener logic
//! over stand-ins; omitted: live View2D, GPU drawing, message bus, blend files.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/space_action.cc";
pub const ORIGINAL_LINES: u32 = 1255;
pub const STATUS: &str = "written-partial";
// Verified: DNA_space_enums.h SPACE_ACTION=12; DNA_action_types.h modes below.
pub const SPACE_ACTION: i32 = 12;
pub const SACTCONT_ACTION: i32 = 0;
pub const SACTCONT_SHAPEKEY: i32 = 1;
pub const SACTCONT_GPENCIL: i32 = 2;
pub const SACTCONT_DOPESHEET: i32 = 3;
pub const SACTCONT_MASK: i32 = 4;
pub const SACTCONT_CACHEFILE: i32 = 5;
pub const SACTCONT_TIMELINE: i32 = 6;
pub const CHANNELS_PREFSIZE_X: i32 = 200; // verified prefsizex
pub const SACTION_RUNTIME_FLAG_NEED_CHAN_SYNC: u32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Mode { Action=0, ShapeKey=1, GreasePencil=2, DopeSheet=3, Mask=4,
                CacheFile=5, Timeline=6 }
impl Mode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0=>Some(Self::Action),1=>Some(Self::ShapeKey),2=>Some(Self::GreasePencil),
                  3=>Some(Self::DopeSheet),4=>Some(Self::Mask),5=>Some(Self::CacheFile),
                  6=>Some(Self::Timeline),_=>None }
    }
    pub fn name(self) -> &'static str {
        match self { Self::Action=>"Action Editor", Self::ShapeKey=>"Shape Key Editor",
            Self::GreasePencil=>"Grease Pencil", Self::DopeSheet=>"Dope Sheet",
            Self::Mask=>"Mask", Self::CacheFile=>"Cache File", Self::Timeline=>"Timeline" }
    }
    pub fn icon(self) -> &'static str {
        match self { Self::Action=>"ACTION", Self::ShapeKey=>"SHAPEKEY_DATA",
            Self::GreasePencil=>"GREASEPENCIL", Self::DopeSheet=>"DOPESHEET",
            Self::Mask=>"MOD_MASK", Self::CacheFile=>"FILE_CACHE",
            Self::Timeline=>"TIME" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionKind { Window, Header, Footer, Channels, Ui, Hud }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align { Top, Bottom, Left, Right, None }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionSpec {
    pub kind: RegionKind, pub prefsize_x: Option<i32>, pub prefsize_y: Option<&'static str>,
    pub keymap_flags: &'static [&'static str], pub poll: Option<&'static str>,
    pub init: &'static str, pub draw: &'static str, pub listener: &'static str,
}
/// Region types in registration order (each BLI_addhead'ed upstream).
pub const REGION_SPECS: &[RegionSpec] = &[
    RegionSpec { kind: RegionKind::Window, prefsize_x: None, prefsize_y: None,
        keymap_flags: &["ED_KEYMAP_GIZMO","ED_KEYMAP_VIEW2D","ED_KEYMAP_ANIMATION","ED_KEYMAP_FRAMES"],
        poll: None, init: "action_main_region_init", draw: "action_main_region_draw",
        listener: "action_main_region_listener" },
    RegionSpec { kind: RegionKind::Header, prefsize_x: None, prefsize_y: Some("HEADERY"),
        keymap_flags: &["ED_KEYMAP_UI","ED_KEYMAP_VIEW2D","ED_KEYMAP_FRAMES","ED_KEYMAP_HEADER"],
        poll: None, init: "action_header_region_init", draw: "action_header_region_draw",
        listener: "action_header_region_listener" },
    RegionSpec { kind: RegionKind::Footer, prefsize_x: None, prefsize_y: Some("HEADERY"),
        keymap_flags: &["ED_KEYMAP_UI","ED_KEYMAP_VIEW2D","ED_KEYMAP_FOOTER","ED_KEYMAP_FRAMES"],
        poll: Some("action_region_poll_hide_in_timeline"),
        init: "action_header_region_init", draw: "action_header_region_draw",
        listener: "action_footer_region_listener" },
    RegionSpec { kind: RegionKind::Channels, prefsize_x: Some(CHANNELS_PREFSIZE_X),
        prefsize_y: None,
        keymap_flags: &["ED_KEYMAP_UI","ED_KEYMAP_VIEW2D","ED_KEYMAP_FRAMES"],
        poll: None, init: "action_channel_region_init", draw: "action_channel_region_draw",
        listener: "action_channel_region_listener" },
    RegionSpec { kind: RegionKind::Ui, prefsize_x: None,
        prefsize_y: Some("UI_SIDEBAR_PANEL_WIDTH"),
        keymap_flags: &["ED_KEYMAP_UI","ED_KEYMAP_FRAMES"],
        poll: Some("action_region_poll_hide_in_timeline"),
        init: "action_buttons_area_init", draw: "action_buttons_area_draw",
        listener: "action_region_listener" },
    RegionSpec { kind: RegionKind::Hud, prefsize_x: None, prefsize_y: None,
        keymap_flags: &[], poll: None, init: "ED_area_type_hud",
        draw: "hud_draw", listener: "hud_listener" },
];
/// SpaceType callbacks wired in ED_spacetype_action.
pub const SPACE_CALLBACKS: &[(&str, &str)] = &[
    ("create","action_create"),("free","action_free"),("init","action_init"),
    ("duplicate","action_duplicate"),("operatortypes","action_operatortypes"),
    ("keymap","action_keymap"),("listener","action_listener"),
    ("refresh","action_refresh"),("draw_pre","action_draw_pre"),
    ("on_show","action_on_show"),("id_remap","action_id_remap"),
    ("foreach_id","action_foreach_id"),
    ("space_subtype_item_extend","action_space_subtype_item_extend"),
    ("space_subtype_get","action_space_subtype_get"),
    ("space_subtype_set","action_space_subtype_set"),
    ("space_name_get","action_space_name_get"),
    ("space_icon_get","action_space_icon_get"),
    ("blend_read_data","action_space_blend_read_data"),
    ("blend_read_after_liblink","action_space_blend_read_after_liblink"),
    ("blend_write","action_space_blend_write"),
];

/// Regions created by action_create, alignment depends on header-bottom pref.
pub fn created_regions(header_bottom: bool) -> Vec<(RegionKind, Align)> {
    vec![
        (RegionKind::Header, if header_bottom { Align::Bottom } else { Align::Top }),
        (RegionKind::Footer, if header_bottom { Align::Top } else { Align::Bottom }),
        (RegionKind::Channels, Align::Left),
        (RegionKind::Ui, Align::Right),
        (RegionKind::Window, Align::None),
    ]
}
/// action_region_poll_hide_in_timeline (footer + sidebar hidden in Timeline).
pub fn region_visible(kind: RegionKind, mode: Mode) -> bool {
    !(mode == Mode::Timeline && matches!(kind, RegionKind::Footer | RegionKind::Ui))
}

#[derive(Clone, Debug)]
pub struct SpaceActionStandIn {
    pub mode: Mode, pub mode_prev: Mode, pub runtime_flag: u32,
    pub source_id: Option<String>, pub filter_group: Option<String>,
    pub show_markers: bool, pub show_interpolation: bool, pub sliders: bool,
    pub channel_count: usize, pub redraw_tags: Vec<RegionKind>,
}
impl Default for SpaceActionStandIn {
    fn default() -> Self { Self { mode: Mode::DopeSheet, mode_prev: Mode::DopeSheet,
        runtime_flag: 0, source_id: None, filter_group: None, show_markers: true,
        show_interpolation: false, sliders: false, channel_count: 0, redraw_tags: Vec::new() } }
}
impl SpaceActionStandIn {
    pub fn create() -> Self { Self::default() }
    pub fn duplicate(&self) -> Self {
        let mut d = self.clone(); d.redraw_tags.clear(); d
    }
    /// action_space_subtype_get: Timeline vs. everything else.
    pub fn subtype_get(&self) -> i32 {
        if self.mode == Mode::Timeline { SACTCONT_TIMELINE } else { SACTCONT_DOPESHEET }
    }
    /// action_space_subtype_set with mode_prev memory.
    pub fn subtype_set(&mut self, value: i32) {
        if value == SACTCONT_TIMELINE {
            if self.mode != Mode::Timeline { self.mode_prev = self.mode; }
            self.mode = Mode::Timeline;
        } else {
            self.mode = if self.mode_prev == Mode::Timeline {
                Mode::DopeSheet
            } else { self.mode_prev };
        }
    }
    pub fn name_get(&self) -> &'static str { self.mode.name() }
    pub fn icon_get(&self) -> &'static str { self.mode.icon() }
    /// action_refresh / draw_pre chan-sync handshake.
    pub fn request_chan_sync(&mut self) {
        self.runtime_flag |= SACTION_RUNTIME_FLAG_NEED_CHAN_SYNC;
    }
    pub fn needs_chan_sync(&self) -> bool {
        self.runtime_flag & SACTION_RUNTIME_FLAG_NEED_CHAN_SYNC != 0
    }
    /// Returns true if a sync ran (and tags all regions for redraw).
    pub fn draw_pre(&mut self, synced_channel_count: usize) -> bool {
        if !self.needs_chan_sync() { return false; }
        self.runtime_flag &= !SACTION_RUNTIME_FLAG_NEED_CHAN_SYNC;
        self.channel_count = synced_channel_count;
        self.redraw_tags = REGION_SPECS.iter().map(|r| r.kind).collect();
        true
    }
    /// action_id_remap over ads.source / ads.filter_grp.
    pub fn id_remap(&mut self, map: &[(&str, Option<&str>)]) {
        let apply = |slot: &mut Option<String>| {
            if let Some(cur) = slot.clone() {
                if let Some((_, new)) = map.iter().find(|(old, _)| *old == cur) {
                    *slot = new.map(str::to_string);
                }
            }
        };
        apply(&mut self.source_id);
        apply(&mut self.filter_group);
        self.request_chan_sync();
    }
    /// action_foreach_id: visited IDs; non-readonly forces chan sync.
    pub fn foreach_id(&mut self, readonly: bool) -> Vec<String> {
        let mut ids = Vec::new();
        if let Some(s) = &self.source_id { ids.push(s.clone()); }
        if let Some(g) = &self.filter_group { ids.push(g.clone()); }
        if !readonly { self.request_chan_sync(); }
        ids
    }
}

/// Notifier categories the space listener reacts to (redraw / chan-sync).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notify { Animation, Gpencil, Id, Mask, Node, Object, Scene, Screen,
                  Space, Window, Wm, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenerAction { Redraw, ChanSync, Ignore }
pub fn listener_action(notify: Notify) -> ListenerAction {
    match notify {
        Notify::Animation | Notify::Gpencil | Notify::Mask => ListenerAction::ChanSync,
        Notify::Scene | Notify::Object | Notify::Id | Notify::Space
        | Notify::Screen | Notify::Window | Notify::Wm | Notify::Node =>
            ListenerAction::Redraw,
        Notify::Other => ListenerAction::Ignore,
    }
}
pub fn apply_listener(space: &mut SpaceActionStandIn, notify: Notify) {
    match listener_action(notify) {
        ListenerAction::ChanSync => { space.request_chan_sync(); }
        ListenerAction::Redraw => space.redraw_tags.push(RegionKind::Window),
        ListenerAction::Ignore => {}
    }
}

/// set_v2d_height: total channel-list height incl. scroll pad.
pub fn v2d_total_height(channel_count: usize, row_height: f32) -> f32 {
    channel_count as f32 * row_height + 100.0 // EXTRA_SCROLL_PAD
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn subtype_round_trip() {
        let mut s = SpaceActionStandIn::create();
        s.mode = Mode::ShapeKey;
        assert_eq!(s.subtype_get(), SACTCONT_DOPESHEET);
        s.subtype_set(SACTCONT_TIMELINE);
        assert_eq!(s.mode, Mode::Timeline);
        assert_eq!(s.mode_prev, Mode::ShapeKey);
        s.subtype_set(SACTCONT_DOPESHEET);
        assert_eq!(s.mode, Mode::ShapeKey); // remembers last dope-sheet mode
        s.mode_prev = Mode::Timeline; s.mode = Mode::Timeline;
        s.subtype_set(SACTCONT_DOPESHEET);
        assert_eq!(s.mode, Mode::DopeSheet); // prev==Timeline falls back
    }
    #[test] fn regions_and_poll() {
        assert_eq!(REGION_SPECS.len(), 6);
        assert_eq!(SPACE_CALLBACKS.len(), 20);
        assert!(!region_visible(RegionKind::Footer, Mode::Timeline));
        assert!(region_visible(RegionKind::Footer, Mode::DopeSheet));
        assert_eq!(created_regions(true)[0], (RegionKind::Header, Align::Bottom));
        assert_eq!(created_regions(false)[1], (RegionKind::Footer, Align::Bottom));
    }
    #[test] fn sync_and_remap() {
        let mut s = SpaceActionStandIn::create();
        s.source_id = Some("Action".into());
        assert!(!s.draw_pre(3));
        s.id_remap(&[("Action", Some("Action.001"))]);
        assert_eq!(s.source_id.as_deref(), Some("Action.001"));
        assert!(s.draw_pre(7));
        assert_eq!(s.channel_count, 7);
        assert!(!s.needs_chan_sync());
        let ids = s.foreach_id(true);
        assert_eq!(ids, vec!["Action.001".to_string()]);
        assert!(!s.needs_chan_sync());
        apply_listener(&mut s, Notify::Animation);
        assert!(s.needs_chan_sync());
    }
}
