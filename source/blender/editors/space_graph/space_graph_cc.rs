//! Graph Editor space type: creation/duplication, region layout and
//! registration, view2d setup, listeners/refresh decisions, subtype
//! (Animation/Drivers) handling and blend read/write state.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/space_graph.cc";
pub const ORIGINAL_LINES: u32 = 1189;
pub const STATUS: &str =
    "written-partial: GPU curve/channel/header drawing, keymap handler installation and blend-file IO represented as data/decisions";

/// DNA space id.
pub const SPACE_GRAPH: i32 = 2;
pub const SPACE_NAME: &str = "Graph";

/// DNA `eGraphEdit_Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum GraphMode {
    Animation = 0,
    Drivers = 1,
}
impl GraphMode {
    pub fn from_value(v: i32) -> Self {
        if v == 1 {
            Self::Drivers
        } else {
            Self::Animation
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Animation => "Graph Editor",
            Self::Drivers => "Drivers",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Animation => "GRAPH",
            Self::Drivers => "DRIVER",
        }
    }
}

/// DNA `eGraphEdit_Flag` bits.
pub mod flag {
    pub const SIPO_NOTRANSKEYCULL: i32 = 1 << 1;
    pub const SIPO_NOHANDLES: i32 = 1 << 2;
    pub const SIPO_AUTOLOCK_AXIS: i32 = 1 << 3;
    pub const SIPO_DRAWTIME: i32 = 1 << 4;
    pub const SIPO_SLIDERS: i32 = 1 << 7;
    pub const SIPO_NODRAWCURSOR: i32 = 1 << 8;
    pub const SIPO_SELVHANDLESONLY: i32 = 1 << 9;
    pub const SIPO_NOREALTIMEUPDATES: i32 = 1 << 11;
    pub const SIPO_NORMALIZE: i32 = 1 << 14;
    pub const SIPO_NORMALIZE_FREEZE: i32 = 1 << 15;
    pub const SIPO_SHOW_MARKERS: i32 = 1 << 16;
    pub const SIPO_NO_DRAW_EXTRAPOLATION: i32 = 1 << 17;
}
/// DopeSheet filter: only selected channels by default.
pub const ADS_FILTER_ONLYSEL: i32 = 1 << 1;

/// DNA region types used by this space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum RegionType {
    Window = 0,
    Header = 1,
    Channels = 2,
    Ui = 4,
    Footer = 11,
    Hud = 12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Top,
    Bottom,
    Left,
    Right,
    None,
}

/// View2D scroll flags (subset used here).
pub mod scroll {
    pub const RIGHT: i32 = 1 << 0;
    pub const LEFT: i32 = 1 << 1;
    pub const TOP: i32 = 1 << 2;
    pub const BOTTOM: i32 = 1 << 3;
    pub const HORIZONTAL_HANDLES: i32 = 1 << 4;
    pub const VERTICAL_HANDLES: i32 = 1 << 5;
    pub const HORIZONTAL_HIDE: i32 = 1 << 6;
    pub const VERTICAL_HIDE: i32 = 1 << 7;
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct View2D {
    pub tot: [f32; 4],
    pub cur: [f32; 4],
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub scroll: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub region_type: RegionType,
    pub alignment: Align,
    pub hidden: bool,
    pub v2d: View2D,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DopeSheet {
    pub source_scene: Option<String>,
    pub filter_flag: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpaceGraph {
    pub spacetype: i32,
    pub mode: GraphMode,
    pub flag: i32,
    pub cursor_time: f32,
    pub cursor_val: f32,
    pub around: i32,
    pub local_view_bit: u16,
    pub ads: Option<DopeSheet>,
    pub regions: Vec<Region>,
    pub ghost_curve_count: usize,
    pub channel_ui_state_count: usize,
}

pub const MAXFRAMEF: f32 = 1_048_574.0;

/// Create a graph space for a scene frame range. Header/footer swap with
/// the header-at-bottom preference; footer starts hidden; the main view
/// spans the scene range widened by ten frames below.
pub fn graph_create(scene_name: &str, sfra: i32, efra: i32, header_bottom: bool) -> SpaceGraph {
    let header_align = if header_bottom { Align::Bottom } else { Align::Top };
    let footer_align = if header_bottom { Align::Top } else { Align::Bottom };
    let mut channels = Region {
        region_type: RegionType::Channels,
        alignment: Align::Left,
        hidden: false,
        v2d: View2D::default(),
    };
    channels.v2d.scroll = scroll::RIGHT | scroll::BOTTOM;
    let mut main = Region {
        region_type: RegionType::Window,
        alignment: Align::None,
        hidden: false,
        v2d: View2D::default(),
    };
    main.v2d.tot = [0.0, efra as f32, sfra as f32 - 10.0, 10.0];
    // tot is stored xmin,xmax,ymin,ymax in this mirror.
    main.v2d.cur = main.v2d.tot;
    main.v2d.min = [f32::MIN_POSITIVE, f32::MIN_POSITIVE];
    main.v2d.max = [MAXFRAMEF, f32::MAX];
    main.v2d.scroll =
        scroll::BOTTOM | scroll::HORIZONTAL_HANDLES | scroll::RIGHT | scroll::VERTICAL_HANDLES;
    SpaceGraph {
        spacetype: SPACE_GRAPH,
        mode: GraphMode::Animation,
        flag: flag::SIPO_SHOW_MARKERS,
        cursor_time: 0.0,
        cursor_val: 0.0,
        around: 0,
        local_view_bit: 0,
        ads: Some(DopeSheet {
            source_scene: Some(scene_name.to_string()),
            filter_flag: ADS_FILTER_ONLYSEL,
        }),
        regions: vec![
            Region {
                region_type: RegionType::Header,
                alignment: header_align,
                hidden: false,
                v2d: View2D::default(),
            },
            Region {
                region_type: RegionType::Footer,
                alignment: footer_align,
                hidden: true,
                v2d: View2D::default(),
            },
            channels,
            Region {
                region_type: RegionType::Ui,
                alignment: Align::Right,
                hidden: false,
                v2d: View2D::default(),
            },
            main,
        ],
        ghost_curve_count: 0,
        channel_ui_state_count: 0,
    }
}

/// Freeing releases the dopesheet and ghost curves (the space link
/// itself is owned by the caller).
pub fn graph_free(sipo: &mut SpaceGraph) {
    sipo.ads = None;
    sipo.ghost_curve_count = 0;
}

/// Init: recreate a missing dopesheet (old files) and tag a refresh so
/// invalid F-curve colors are fixed immediately. Channel sync is not
/// forced here, or selection state would be lost on resize.
pub fn graph_init(sipo: &mut SpaceGraph, active_scene: Option<&str>) -> bool {
    if sipo.ads.is_none() {
        sipo.ads = Some(DopeSheet {
            source_scene: active_scene.map(|s| s.to_string()),
            filter_flag: 0,
        });
    }
    true // refresh tagged
}

pub fn graph_duplicate(source: &SpaceGraph) -> SpaceGraph {
    source.clone()
}

/// Keymaps installed per region kind.
pub fn region_keymaps(region: RegionType) -> &'static [&'static str] {
    match region {
        RegionType::Window => &["Graph Editor", "Graph Editor Generic"],
        RegionType::Channels => &["Animation Channels", "Graph Editor Generic"],
        RegionType::Header | RegionType::Footer => &["Graph Editor Generic"],
        _ => &[],
    }
}

/// Normalization borders are drawn at y=0 and y=1 when normalization is
/// enabled (frozen or live).
pub fn normalization_borders(sipo: &SpaceGraph) -> Option<[f32; 2]> {
    if sipo.flag & flag::SIPO_NORMALIZE != 0 {
        Some([0.0, 1.0])
    } else {
        None
    }
}

/// What the main region draws, in order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MainDrawPlan {
    pub grid: bool,
    pub markers: bool,
    pub ghost_curves: bool,
    pub curves: bool,
    pub cursor: bool,
    pub normalization_borders: bool,
    pub sliders: bool,
}
pub fn main_region_draw_plan(sipo: &SpaceGraph) -> MainDrawPlan {
    MainDrawPlan {
        grid: true,
        markers: sipo.flag & flag::SIPO_SHOW_MARKERS != 0,
        ghost_curves: sipo.ghost_curve_count > 0,
        curves: true,
        cursor: sipo.flag & flag::SIPO_NODRAWCURSOR == 0,
        normalization_borders: normalization_borders(sipo).is_some(),
        sliders: sipo.flag & flag::SIPO_SLIDERS != 0,
    }
}
/// Overlay pass: gizmos/handles only.
pub fn main_region_overlay_plan(sipo: &SpaceGraph) -> bool {
    sipo.flag & flag::SIPO_NOHANDLES == 0
}

/// Channel list view height from item count and row height.
pub fn set_v2d_height(item_count: usize, row_height: f32) -> f32 {
    item_count as f32 * row_height
}

/// Channel region scroll setup: right scroller only, handles hidden.
pub fn channel_region_scroll() -> i32 {
    scroll::RIGHT | scroll::HORIZONTAL_HIDE | scroll::VERTICAL_HIDE
}

/// Pre-draw: sync channel colors/state when flagged dirty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuntimeFlags {
    pub need_chan_sync: bool,
    pub need_chan_sync_color: bool,
}
pub fn graph_draw_pre(rt: &mut RuntimeFlags) -> (bool, bool) {
    let out = (rt.need_chan_sync, rt.need_chan_sync_color);
    rt.need_chan_sync = false;
    rt.need_chan_sync_color = false;
    out
}
pub fn graph_on_show(rt: &mut RuntimeFlags) {
    rt.need_chan_sync = true;
    rt.need_chan_sync_color = true;
}

/// Notifier categories the region/space listeners react to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notify {
    SpaceGraph,
    Animation,
    SceneFrame,
    Selection,
    Other,
}
pub fn region_listener(n: Notify) -> bool {
    matches!(n, Notify::SpaceGraph | Notify::Animation | Notify::SceneFrame)
}
pub fn space_listener(n: Notify) -> bool {
    matches!(n, Notify::SpaceGraph | Notify::Selection)
}
/// Message-bus subscriptions: animation data and scene frame.
pub const MESSAGE_SUBSCRIPTIONS: &[&str] = &["animdata", "scene.frame_current"];

/// Exit local view when no object uses this space's local-view bit.
pub fn local_view_exit_if_unused(sipo: &mut SpaceGraph, users_of_bit: usize) -> bool {
    if sipo.local_view_bit != 0 && users_of_bit == 0 {
        sipo.local_view_bit = 0;
        return true;
    }
    false
}

pub fn refresh_fcurve_colors(rt: &mut RuntimeFlags) {
    rt.need_chan_sync_color = true;
}
pub fn graph_refresh(rt: &mut RuntimeFlags) {
    rt.need_chan_sync = true;
    rt.need_chan_sync_color = true;
}

/// ID remap: the dopesheet source follows the remapped scene.
pub fn graph_id_remap(sipo: &mut SpaceGraph, old: &str, new: Option<&str>) {
    if let Some(ads) = &mut sipo.ads {
        if ads.source_scene.as_deref() == Some(old) {
            ads.source_scene = new.map(|s| s.to_string());
        }
    }
}
/// IDs referenced by the space (for foreach-id walks).
pub fn graph_foreach_id(sipo: &SpaceGraph) -> Vec<String> {
    sipo.ads
        .as_ref()
        .and_then(|a| a.source_scene.clone())
        .into_iter()
        .collect()
}

pub fn subtype_get(sipo: &SpaceGraph) -> i32 {
    sipo.mode as i32
}
pub fn subtype_set(sipo: &mut SpaceGraph, value: i32) {
    sipo.mode = GraphMode::from_value(value);
}
/// Subtype enum items: (value, identifier, label).
pub const SUBTYPE_ITEMS: &[(i32, &str, &str)] =
    &[(0, "FCURVES", "Graph Editor"), (1, "DRIVERS", "Drivers")];
pub fn space_name_get(sipo: &SpaceGraph) -> &'static str {
    sipo.mode.name()
}
pub fn space_icon_get(sipo: &SpaceGraph) -> &'static str {
    sipo.mode.icon()
}

/// Blend read: runtime is rebuilt, channel UI states restored by count;
/// after liblink the dopesheet source is re-resolved.
pub fn blend_read_data(sipo: &mut SpaceGraph, channel_states: usize) {
    sipo.channel_ui_state_count = channel_states;
    sipo.ghost_curve_count = 0;
}
pub fn blend_read_after_liblink(sipo: &mut SpaceGraph, scene: Option<&str>) {
    if let Some(ads) = &mut sipo.ads {
        if ads.source_scene.is_none() {
            ads.source_scene = scene.map(|s| s.to_string());
        }
    }
}
/// Blend write persists mode/flags/cursor and channel UI state count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendWriteState {
    pub mode: GraphMode,
    pub flag: i32,
    pub cursor: (f32, f32),
    pub channel_ui_states: usize,
}
pub fn blend_write(sipo: &SpaceGraph) -> BlendWriteState {
    BlendWriteState {
        mode: sipo.mode,
        flag: sipo.flag,
        cursor: (sipo.cursor_time, sipo.cursor_val),
        channel_ui_states: sipo.channel_ui_state_count,
    }
}

/// Footer (action region) is hidden in Drivers mode.
pub fn action_region_poll(sipo: &SpaceGraph) -> bool {
    sipo.mode != GraphMode::Drivers
}

/// Region type registration table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionTypeDef {
    pub region: RegionType,
    pub prefsize_x: i32,
    pub prefsize_y: i32,
    pub keymap_flags: &'static [&'static str],
    pub has_draw_overlay: bool,
    pub poll_hide_in_driver_mode: bool,
}
pub const HEADER_Y: i32 = 26;
pub const V2D_SCROLL_WIDTH: i32 = 14;
pub const UI_SIDEBAR_PANEL_WIDTH: i32 = 280;

pub fn region_type_defs() -> Vec<RegionTypeDef> {
    vec![
        RegionTypeDef {
            region: RegionType::Window,
            prefsize_x: 0,
            prefsize_y: 0,
            keymap_flags: &["VIEW2D", "ANIMATION", "FRAMES"],
            has_draw_overlay: true,
            poll_hide_in_driver_mode: false,
        },
        RegionTypeDef {
            region: RegionType::Header,
            prefsize_x: 0,
            prefsize_y: HEADER_Y,
            keymap_flags: &["UI", "VIEW2D", "FRAMES", "HEADER"],
            has_draw_overlay: false,
            poll_hide_in_driver_mode: false,
        },
        RegionTypeDef {
            region: RegionType::Footer,
            prefsize_x: 0,
            prefsize_y: HEADER_Y,
            keymap_flags: &["UI", "VIEW2D", "FOOTER", "FRAMES"],
            has_draw_overlay: false,
            poll_hide_in_driver_mode: true,
        },
        RegionTypeDef {
            region: RegionType::Channels,
            prefsize_x: 200 + V2D_SCROLL_WIDTH,
            prefsize_y: 0,
            keymap_flags: &["UI", "VIEW2D", "FRAMES"],
            has_draw_overlay: false,
            poll_hide_in_driver_mode: false,
        },
        RegionTypeDef {
            region: RegionType::Ui,
            prefsize_x: UI_SIDEBAR_PANEL_WIDTH,
            prefsize_y: 0,
            keymap_flags: &["UI", "FRAMES"],
            has_draw_overlay: false,
            poll_hide_in_driver_mode: false,
        },
        RegionTypeDef {
            region: RegionType::Hud,
            prefsize_x: 0,
            prefsize_y: 0,
            keymap_flags: &[],
            has_draw_overlay: false,
            poll_hide_in_driver_mode: false,
        },
    ]
}

/// Space type registration summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub space_id: i32,
    pub name: &'static str,
    pub operatortypes: &'static str,
    pub keymap: &'static str,
}
pub fn spacetype_ipo() -> SpaceTypeDef {
    SpaceTypeDef {
        space_id: SPACE_GRAPH,
        name: SPACE_NAME,
        operatortypes: "graphedit_operatortypes",
        keymap: "graphedit_keymap",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_defaults() {
        let s = graph_create("Scene", 1, 250, false);
        assert_eq!(s.spacetype, SPACE_GRAPH);
        assert_eq!(s.flag & flag::SIPO_SHOW_MARKERS, flag::SIPO_SHOW_MARKERS);
        assert_eq!(s.regions.len(), 5);
        assert_eq!(s.regions[0].alignment, Align::Top);
        assert!(s.regions[1].hidden);
        let main = &s.regions[4];
        assert_eq!(main.v2d.tot, [0.0, 250.0, -9.0, 10.0]);
        assert_eq!(s.ads.unwrap().filter_flag & ADS_FILTER_ONLYSEL, ADS_FILTER_ONLYSEL);
        let flipped = graph_create("Scene", 1, 10, true);
        assert_eq!(flipped.regions[0].alignment, Align::Bottom);
    }

    #[test]
    fn subtype_and_footer_poll() {
        let mut s = graph_create("Scene", 1, 10, false);
        assert!(action_region_poll(&s));
        subtype_set(&mut s, 1);
        assert_eq!(subtype_get(&s), 1);
        assert_eq!(space_name_get(&s), "Drivers");
        assert!(!action_region_poll(&s));
        subtype_set(&mut s, 99);
        assert_eq!(s.mode, GraphMode::Animation);
    }

    #[test]
    fn listeners_local_view_and_registration() {
        assert!(region_listener(Notify::Animation));
        assert!(!region_listener(Notify::Other));
        let mut s = graph_create("Scene", 1, 10, false);
        s.local_view_bit = 4;
        assert!(!local_view_exit_if_unused(&mut s, 2));
        assert!(local_view_exit_if_unused(&mut s, 0));
        assert_eq!(region_type_defs().len(), 6);
        assert_eq!(spacetype_ipo().space_id, 2);
        assert_eq!(set_v2d_height(10, 20.0), 200.0);
    }
}
