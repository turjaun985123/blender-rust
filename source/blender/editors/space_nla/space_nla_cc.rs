//! NLA editor space type: creation/layout of regions, listener routing,
//! message subscriptions, ID remapping/iteration and blend-file IO shape.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/space_nla.cc";
pub const ORIGINAL_LINES: u32 = 748;
pub const STATUS: &str =
    "written-partial: region drawing and keymap handlers modelled as layout/listener data";

/// DNA `SPACE_NLA`.
pub const SPACE_NLA: i32 = 13;
/// DNA `SNLA_SHOW_MARKERS` / `SNLA_DRAWTIME`.
pub const SNLA_SHOW_MARKERS: i32 = 1 << 8;
pub const SNLA_DRAWTIME: i32 = 1 << 2;
pub const MAXFRAMEF: f32 = 1_048_574.0;
pub const TRACK_REGION_PREF_WIDTH: i32 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionType {
    Header,
    Footer,
    Channels,
    Ui,
    Window,
    Hud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionAlign {
    Top,
    Bottom,
    Left,
    Right,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View2d {
    pub tot: [f32; 4], // xmin, ymin, xmax, ymax
    pub cur: [f32; 4],
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub scroll_bottom: bool,
    pub scroll_right: bool,
    pub scroll_horizontal_handles: bool,
    pub lock_zoom_y: bool,
    pub keep_offset_y: bool,
    pub align_no_pos_y: bool,
    pub view_sync_area_vertical: bool,
}

impl Default for View2d {
    fn default() -> Self {
        Self {
            tot: [0.0; 4],
            cur: [0.0; 4],
            min: [0.0; 2],
            max: [0.0; 2],
            min_zoom: 0.0,
            max_zoom: 0.0,
            scroll_bottom: false,
            scroll_right: false,
            scroll_horizontal_handles: false,
            lock_zoom_y: false,
            keep_offset_y: false,
            align_no_pos_y: false,
            view_sync_area_vertical: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub region_type: RegionType,
    pub alignment: RegionAlign,
    pub hidden: bool,
    pub view2d: View2d,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DopeSheet {
    pub source: Option<String>,
    pub filter_group: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpaceNla {
    pub space_type: i32,
    pub flag: i32,
    pub ads: Option<DopeSheet>,
    pub regions: Vec<Region>,
}

pub fn nla_create(
    header_at_bottom: bool,
    scene_start_frame: i32,
    scene_end_frame: i32,
    area_height: i32,
    scene_name: &str,
) -> SpaceNla {
    let header_align = if header_at_bottom { RegionAlign::Bottom } else { RegionAlign::Top };
    let footer_align = if header_at_bottom { RegionAlign::Top } else { RegionAlign::Bottom };

    let mut channels_view = View2d::default();
    channels_view.scroll_bottom = true;
    channels_view.view_sync_area_vertical = true;

    let tot = [
        (scene_start_frame - 10) as f32,
        (-area_height) as f32 / 3.0,
        (scene_end_frame + 10) as f32,
        0.0,
    ];
    let main_view = View2d {
        tot,
        cur: tot,
        min: [0.0, 0.0],
        max: [MAXFRAMEF, 10_000.0],
        min_zoom: 0.01,
        max_zoom: 50.0,
        scroll_bottom: true,
        scroll_right: true,
        scroll_horizontal_handles: true,
        lock_zoom_y: true,
        keep_offset_y: true,
        align_no_pos_y: true,
        view_sync_area_vertical: true,
    };

    SpaceNla {
        space_type: SPACE_NLA,
        flag: SNLA_SHOW_MARKERS,
        ads: Some(DopeSheet {
            source: Some(scene_name.to_string()),
            filter_group: None,
        }),
        regions: vec![
            Region { region_type: RegionType::Header, alignment: header_align,
                     hidden: false, view2d: View2d::default() },
            Region { region_type: RegionType::Footer, alignment: footer_align,
                     hidden: true, view2d: View2d::default() },
            Region { region_type: RegionType::Channels, alignment: RegionAlign::Left,
                     hidden: false, view2d: channels_view },
            Region { region_type: RegionType::Ui, alignment: RegionAlign::Right,
                     hidden: false, view2d: View2d::default() },
            Region { region_type: RegionType::Window, alignment: RegionAlign::None,
                     hidden: false, view2d: main_view },
        ],
    }
}

/// Frees editor-owned data, not the space itself.
pub fn nla_free(space: &mut SpaceNla) {
    space.ads = None;
}

/// Recreates missing dope-sheet data (old files) and tags a refresh.
pub fn nla_init(space: &mut SpaceNla, active_scene: Option<&str>) -> bool {
    if space.ads.is_none() {
        space.ads = Some(DopeSheet {
            source: active_scene.map(str::to_string),
            filter_group: None,
        });
    }
    true // area refresh requested
}

pub fn nla_duplicate(space: &SpaceNla) -> SpaceNla {
    space.clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeymapBinding {
    pub keymap: &'static str,
    pub space: &'static str,
    pub mask_no_marker_poll: bool,
}

pub fn nla_track_region_init() -> Vec<KeymapBinding> {
    vec![
        KeymapBinding { keymap: "NLA Tracks", space: "SPACE_NLA", mask_no_marker_poll: true },
        KeymapBinding { keymap: "Animation Channels", space: "SPACE_EMPTY", mask_no_marker_poll: false },
        KeymapBinding { keymap: "NLA Generic", space: "SPACE_NLA", mask_no_marker_poll: false },
    ]
}

pub fn nla_main_region_init() -> Vec<KeymapBinding> {
    vec![
        KeymapBinding { keymap: "NLA Editor", space: "SPACE_NLA", mask_no_marker_poll: false },
        KeymapBinding { keymap: "NLA Generic", space: "SPACE_NLA", mask_no_marker_poll: false },
    ]
}

pub fn nla_buttons_region_init() -> Vec<KeymapBinding> {
    vec![KeymapBinding { keymap: "NLA Generic", space: "SPACE_NLA", mask_no_marker_poll: false }]
}

/// Height the track list needs: items plus header padding, plus marker
/// margin when markers exist.
pub fn nla_track_list_height(
    item_count: usize,
    track_step: i32,
    first_top: i32,
    header_height: i32,
    has_markers: bool,
    marker_margin_y: i32,
) -> i32 {
    let mut height = first_top + item_count as i32 * track_step;
    height += header_height;
    if has_markers {
        height += marker_margin_y - track_step;
    }
    height
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifierCategory {
    Animation,
    Scene,
    Object,
    Node,
    Id,
    Screen,
    Space,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifierData {
    AnimPlay,
    Frame,
    FrameRange,
    Markers,
    ObActive,
    ObSelect,
    LayerContent,
    World,
    RenderOptions,
    BoneActive,
    BoneSelect,
    Keys,
    Draw,
    Transform,
    Layer,
    SpaceNla,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifierAction {
    Edited,
    Rename,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notifier {
    pub category: NotifierCategory,
    pub data: NotifierData,
    pub action: NotifierAction,
}

impl Notifier {
    pub fn new(category: NotifierCategory, data: NotifierData) -> Self {
        Self { category, data, action: NotifierAction::Other }
    }
}

pub fn nla_footer_region_listener(n: &Notifier) -> bool {
    matches!(
        (n.category, n.data),
        (NotifierCategory::Screen, NotifierData::AnimPlay)
            | (NotifierCategory::Scene, NotifierData::Frame)
    )
}

/// Shared listener for the sidebar (UI) region.
pub fn nla_region_listener(n: &Notifier) -> bool {
    use NotifierCategory as C;
    use NotifierData as D;
    match n.category {
        C::Animation => true,
        C::Scene => matches!(n.data, D::ObActive | D::Frame | D::Markers
            | D::LayerContent | D::ObSelect | D::World),
        C::Object => matches!(n.data, D::BoneActive | D::BoneSelect | D::Keys | D::Draw),
        _ => n.data == D::Keys,
    }
}

pub fn nla_main_region_listener(n: &Notifier) -> bool {
    use NotifierCategory as C;
    use NotifierData as D;
    match n.category {
        C::Animation => true,
        C::Scene => matches!(n.data, D::RenderOptions | D::ObActive | D::Frame
            | D::FrameRange | D::Markers | D::LayerContent | D::ObSelect | D::World),
        C::Object => matches!(n.data, D::BoneActive | D::BoneSelect | D::Keys | D::Transform),
        C::Node => n.action == NotifierAction::Edited,
        C::Id => n.action == NotifierAction::Rename,
        C::Screen => n.data == D::Layer,
        _ => n.data == D::Keys,
    }
}

pub fn nla_track_region_listener(n: &Notifier) -> bool {
    use NotifierCategory as C;
    use NotifierData as D;
    match n.category {
        C::Animation => true,
        C::Scene => matches!(n.data, D::ObActive | D::LayerContent | D::Frame
            | D::ObSelect | D::World),
        C::Object => matches!(n.data, D::BoneActive | D::BoneSelect | D::Keys | D::Draw),
        C::Id => n.action == NotifierAction::Rename,
        _ => n.data == D::Keys,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaTag {
    None,
    Refresh,
    Redraw,
}

pub fn nla_listener(n: &Notifier) -> AreaTag {
    match n.category {
        NotifierCategory::Animation | NotifierCategory::Scene => AreaTag::Refresh,
        NotifierCategory::Object => {
            if n.data == NotifierData::Transform {
                AreaTag::None
            } else {
                AreaTag::Refresh
            }
        }
        NotifierCategory::Space => {
            if n.data == NotifierData::SpaceNla {
                AreaTag::Redraw
            } else {
                AreaTag::None
            }
        }
        _ => AreaTag::None,
    }
}

/// Scene RNA properties the main region subscribes to, preview-range aware.
pub fn nla_main_region_message_subscribe(use_preview_range: bool) -> Vec<&'static str> {
    vec![
        if use_preview_range { "frame_preview_start" } else { "frame_start" },
        if use_preview_range { "frame_preview_end" } else { "frame_end" },
        "use_preview_range",
        "frame_current",
    ]
}

/// The track region subscribes to the whole DopeSheet struct.
pub fn nla_track_region_message_subscribe() -> Vec<&'static str> {
    vec!["DopeSheet"]
}

pub fn nla_id_remap(space: &mut SpaceNla, remap: &dyn Fn(&str) -> Option<String>) {
    if let Some(ads) = &mut space.ads {
        if let Some(group) = &ads.filter_group {
            ads.filter_group = remap(group);
        }
        if let Some(source) = &ads.source {
            ads.source = remap(source);
        }
    }
}

/// IDs referenced weakly by the space, in visitation order.
pub fn nla_foreach_id(space: &SpaceNla) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(ads) = &space.ads {
        if let Some(source) = &ads.source {
            out.push(source.clone());
        }
        if let Some(group) = &ads.filter_group {
            out.push(group.clone());
        }
    }
    out
}

/// Blend write order: the space struct, then its dope-sheet when present.
pub fn nla_space_blend_write(space: &SpaceNla) -> Vec<&'static str> {
    let mut out = vec!["SpaceNla"];
    if space.ads.is_some() {
        out.push("bDopeSheet");
    }
    out
}

pub fn nla_space_blend_read_data(has_ads: bool) -> Option<DopeSheet> {
    if has_ads { Some(DopeSheet::default()) } else { None }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionTypeDef {
    pub region_type: RegionType,
    pub pref_size_x: i32,
    pub pref_size_y: i32,
    pub keymap_flags: &'static [&'static str],
    pub init: &'static str,
    pub draw: &'static str,
    pub draw_overlay: Option<&'static str>,
    pub listener: Option<&'static str>,
    pub message_subscribe: Option<&'static str>,
    pub panel_categories_search: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub space_id: i32,
    pub name: &'static str,
    pub create: &'static str,
    pub free: &'static str,
    pub init: &'static str,
    pub duplicate: &'static str,
    pub operator_types: &'static str,
    pub listener: &'static str,
    pub keymap: &'static str,
    pub id_remap: &'static str,
    pub foreach_id: &'static str,
    pub blend_read_data: &'static str,
    pub blend_write: &'static str,
    pub regions: Vec<RegionTypeDef>,
}

pub fn ed_spacetype_nla(header_height: i32, sidebar_panel_width: i32) -> SpaceTypeDef {
    let region = |region_type, pref_size_x, pref_size_y, keymap_flags, init, draw| {
        RegionTypeDef {
            region_type,
            pref_size_x,
            pref_size_y,
            keymap_flags,
            init,
            draw,
            draw_overlay: None,
            listener: None,
            message_subscribe: None,
            panel_categories_search: false,
        }
    };
    let mut window = region(
        RegionType::Window, 0, 0,
        &["VIEW2D", "ANIMATION", "FRAMES"],
        "nla_main_region_init", "nla_main_region_draw",
    );
    window.draw_overlay = Some("nla_main_region_draw_overlay");
    window.listener = Some("nla_main_region_listener");
    window.message_subscribe = Some("nla_main_region_message_subscribe");

    let header = region(
        RegionType::Header, 0, header_height,
        &["UI", "VIEW2D", "FRAMES", "HEADER"],
        "nla_header_region_init", "nla_header_region_draw",
    );
    let mut footer = region(
        RegionType::Footer, 0, header_height,
        &["UI", "VIEW2D", "FOOTER", "FRAMES"],
        "nla_header_region_init", "nla_header_region_draw",
    );
    footer.listener = Some("nla_footer_region_listener");

    let mut channels = region(
        RegionType::Channels, TRACK_REGION_PREF_WIDTH, 0,
        &["UI", "VIEW2D", "FRAMES"],
        "nla_track_region_init", "nla_track_region_draw",
    );
    channels.listener = Some("nla_track_region_listener");
    channels.message_subscribe = Some("nla_track_region_message_subscribe");

    let mut ui = region(
        RegionType::Ui, sidebar_panel_width, 0,
        &["UI", "FRAMES"],
        "nla_buttons_region_init", "nla_buttons_region_draw",
    );
    ui.listener = Some("nla_region_listener");
    ui.panel_categories_search = true;

    let hud = region(RegionType::Hud, 0, 0, &[], "hud_init", "hud_draw");

    SpaceTypeDef {
        space_id: SPACE_NLA,
        name: "NLA",
        create: "nla_create",
        free: "nla_free",
        init: "nla_init",
        duplicate: "nla_duplicate",
        operator_types: "nla_operatortypes",
        listener: "nla_listener",
        keymap: "nla_keymap",
        id_remap: "nla_id_remap",
        foreach_id: "nla_foreach_id",
        blend_read_data: "nla_space_blend_read_data",
        blend_write: "nla_space_blend_write",
        // Registered with add-head, so iteration order reverses creation.
        regions: vec![hud, ui, channels, footer, header, window],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_layout() {
        let space = nla_create(false, 1, 250, 300, "Scene");
        assert_eq!(space.flag, SNLA_SHOW_MARKERS);
        assert_eq!(space.regions.len(), 5);
        assert_eq!(space.regions[0].alignment, RegionAlign::Top);
        assert!(space.regions[1].hidden);
        let main = &space.regions[4].view2d;
        assert_eq!(main.tot, [-9.0, -100.0, 260.0, 0.0]);
        assert_eq!(main.max, [MAXFRAMEF, 10_000.0]);
        let flipped = nla_create(true, 1, 250, 300, "Scene");
        assert_eq!(flipped.regions[0].alignment, RegionAlign::Bottom);
    }

    #[test]
    fn listeners() {
        let frame = Notifier::new(NotifierCategory::Scene, NotifierData::Frame);
        assert!(nla_footer_region_listener(&frame));
        assert!(nla_main_region_listener(&frame));
        let transform = Notifier::new(NotifierCategory::Object, NotifierData::Transform);
        assert!(nla_main_region_listener(&transform));
        assert!(!nla_track_region_listener(&transform));
        assert_eq!(nla_listener(&transform), AreaTag::None);
        let keys = Notifier::new(NotifierCategory::Other, NotifierData::Keys);
        assert!(nla_region_listener(&keys));
    }

    #[test]
    fn spacetype_and_ids() {
        let def = ed_spacetype_nla(26, 280);
        assert_eq!(def.space_id, 13);
        assert_eq!(def.regions.len(), 6);
        assert_eq!(def.regions[2].pref_size_x, 200);
        let mut space = nla_create(false, 1, 10, 90, "Scene");
        assert_eq!(nla_foreach_id(&space), vec!["Scene".to_string()]);
        nla_id_remap(&mut space, &|_| Some("Scene.001".to_string()));
        assert_eq!(space.ads.unwrap().source.as_deref(), Some("Scene.001"));
    }
}
