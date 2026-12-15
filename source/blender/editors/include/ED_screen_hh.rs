//! Screen/area/region editor interface: region lifecycle and redraw
//! tagging, panels/headers, region visibility and overlap blending,
//! area management (new/prev/swap space, headers, shared borders),
//! screen refresh/change/animation timer, workspace change/delete/
//! layout cycling, scrubbing, operator/keymap registration, and the
//! ED_operator_* poll family. Layout/visibility/poll logic is real
//! over stand-in area/region tables; drawing and RNA execution are
//! recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_screen.hh";
pub const ORIGINAL_LINES: u32 = 869;
pub const STATUS: &str = "written-partial: GPU region/panel drawing and RNA execution recorded as actions";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersects(&self, other: &Rcti) -> bool {
        self.xmin <= other.xmax && other.xmin <= self.xmax
            && self.ymin <= other.ymax && other.ymin <= self.ymax
    }
    pub fn intersect(&self, other: &Rcti) -> Option<Rcti> {
        let r = Rcti { xmin: self.xmin.max(other.xmin), xmax: self.xmax.min(other.xmax),
            ymin: self.ymin.max(other.ymin), ymax: self.ymax.min(other.ymax) };
        (r.width() >= 0 && r.height() >= 0).then_some(r)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RegionType {
    Window = 0, Header, Channels, Temporary, Ui, Tools, ToolProps,
    Preview, Hud, NavigationBar, Execute, Footer, ToolHeader,
    XPreview, AssetShelf, AssetShelfHeader,
}
impl RegionType {
    pub fn is_header_like(self) -> bool {
        matches!(self, Self::Header | Self::Footer | Self::ToolHeader
            | Self::AssetShelfHeader)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SpaceType {
    Empty = 0, View3d, Graph, Outliner, Properties, File, Image,
    Info, Sequence, Node, Text, DopeSheet, Nla, Console, UserPref,
    Clip, Topbar, StatusBar, Spreadsheet, Project,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScreenAction {
    RegionListen { region: u64 },
    RegionLayout { region: u64 },
    RegionDraw { region: u64 },
    RegionExit { region: u64 },
    RegionRemove { area: u64, region: u64 },
    PanelsLayout { region: u64 },
    PanelsDraw { region: u64 },
    HeaderLayout { region: u64 },
    HeaderDraw { region: u64 },
    CursorSet { cursor: i32 },
    RegionClear { region: u64, color_id: i32 },
    InfoDraw { region: u64, lines: Vec<String> },
    GridDraw { region: u64, zoom: [f32; 2] },
    AreaInit { area: u64 },
    AreaExit { area: u64 },
    AreaRefresh { area: u64 },
    ScreenRefresh,
    ScreenChange { screen: u64 },
    SceneChange { scene: u64 },
    AnimationTimerStart { frame: i32 },
    AnimationTimerRemove,
    AnimationStop,
    WorkspaceChange { workspace: u64 },
    WorkspaceDelete { workspace: u64 },
    WorkspaceLayoutDelete { layout: u64 },
    StatusText(String),
    RegisterOperator(&'static str),
    RegisterKeymap(&'static str),
    MessageSubscribe { region: u64 },
    DrawEdges,
    UpdateForNewFrame,
    ResetAudioDevice,
}

#[derive(Clone, Debug)]
pub struct Region {
    pub id: u64,
    pub region_type: RegionType,
    pub rect: Rcti,
    pub visible: bool,
    pub overlap: bool,
    pub flag_redraw: bool,
    pub flag_redraw_no_rebuild: bool,
    pub flag_refresh_ui: bool,
    pub flag_do_draw: bool,
    pub flag_do_layout: bool,
    pub flag_do_listen: bool,
    pub flag_search_filter_update: bool,
    pub search_filter: String,
    pub blend_factor: f32, // 0 hidden .. 1 shown (overlap regions)
    pub size_x: i32,
    pub size_y: i32,
    pub snap_size: i32,
    pub cursor: i32,
}
impl Region {
    pub fn new(id: u64, region_type: RegionType, rect: Rcti) -> Self {
        Self { id, region_type, rect, visible: true, overlap: false,
            flag_redraw: false, flag_redraw_no_rebuild: false,
            flag_refresh_ui: false, flag_do_draw: false, flag_do_layout: false,
            flag_do_listen: false, flag_search_filter_update: false,
            search_filter: String::new(), blend_factor: 1.0,
            size_x: rect.width(), size_y: rect.height(), snap_size: 0, cursor: 0 }
    }
    pub fn tag_redraw(&mut self) { self.flag_redraw = true; self.flag_do_draw = true; }
    pub fn tag_redraw_no_rebuild(&mut self) {
        self.flag_redraw_no_rebuild = true; self.flag_do_draw = true;
    }
    pub fn tag_redraw_cursor(&mut self) { self.flag_do_draw = true; }
    pub fn tag_refresh_ui(&mut self) {
        self.flag_refresh_ui = true; self.flag_do_layout = true; self.tag_redraw();
    }
    pub fn tag_redraw_editor_overlays(&mut self) { self.flag_do_draw = true; }
    pub fn tag_redraw_partial(&mut self, _rect: Option<Rcti>, rebuild: bool) {
        if rebuild { self.tag_redraw(); } else { self.tag_redraw_no_rebuild(); }
    }
    pub fn update_rect(&mut self, rect: Rcti) {
        self.rect = rect;
        self.size_x = rect.width();
        self.size_y = rect.height();
    }
    pub fn floating_init(&mut self) { self.overlap = true; self.blend_factor = 0.0; }
    pub fn blend_alpha(&self) -> f32 {
        if self.overlap { self.blend_factor.clamp(0.0, 1.0) } else { 1.0 }
    }
    pub fn blend_rect(&self) -> Rcti { self.rect }
    pub fn visible_rect(&self) -> Option<Rcti> {
        self.visible.then_some(self.rect)
    }
    pub fn toggle_hidden(&mut self) {
        self.visible = !self.visible;
        self.flag_do_layout = true;
        self.tag_redraw();
    }
    /// Animated visibility: step the blend factor toward shown/hidden.
    pub fn visibility_change_animated(&mut self, dt: f32) -> bool {
        let target = if self.visible { 1.0 } else { 0.0 };
        let step = dt.max(0.0) * 4.0;
        if (self.blend_factor - target).abs() <= step {
            self.blend_factor = target;
            false
        } else {
            self.blend_factor += step * (target - self.blend_factor).signum();
            self.tag_redraw_no_rebuild();
            true
        }
    }
    pub fn snap_size_test(&self) -> i32 { self.snap_size }
    pub fn snap_size_apply(&mut self, snap_flag: i32) -> bool {
        if snap_flag == 0 || self.snap_size <= 0 { return false; }
        let snapped = (self.size_x / self.snap_size) * self.snap_size;
        if snapped == self.size_x { return false; }
        self.size_x = snapped.max(self.snap_size);
        self.rect.xmax = self.rect.xmin + self.size_x;
        self.flag_do_layout = true;
        true
    }
    pub fn do_listen(&mut self) -> ScreenAction {
        self.flag_do_listen = false;
        ScreenAction::RegionListen { region: self.id }
    }
    pub fn do_layout(&mut self) -> ScreenAction {
        self.flag_do_layout = false;
        self.flag_refresh_ui = false;
        ScreenAction::RegionLayout { region: self.id }
    }
    pub fn do_draw(&mut self) -> ScreenAction {
        self.flag_do_draw = false;
        self.flag_redraw = false;
        self.flag_redraw_no_rebuild = false;
        ScreenAction::RegionDraw { region: self.id }
    }
    pub fn exit(&mut self) -> ScreenAction {
        ScreenAction::RegionExit { region: self.id }
    }
}

/// Overlap regions: headers/toolbars float over the main region in
/// editors that enable region overlap.
pub fn region_is_overlap(space: SpaceType, region: RegionType, overlap_enabled: bool) -> bool {
    overlap_enabled
        && matches!(space, SpaceType::View3d | SpaceType::Image
            | SpaceType::Sequence | SpaceType::Clip | SpaceType::Node)
        && matches!(region, RegionType::Header | RegionType::Tools
            | RegionType::ToolProps | RegionType::Ui | RegionType::ToolHeader)
}

#[derive(Clone, Debug)]
pub struct Area {
    pub id: u64,
    pub space_type: SpaceType,
    pub prev_space_type: Option<SpaceType>,
    pub rect: Rcti,
    pub regions: Vec<Region>,
    pub flag_redraw: bool,
    pub flag_refresh: bool,
    pub status_text: String,
    pub is_global: bool,
    pub global_size_y: i32,
    pub hud_padding: bool,
}
impl Area {
    pub fn new(id: u64, space_type: SpaceType, rect: Rcti) -> Self {
        Self { id, space_type, prev_space_type: None, rect, regions: Vec::new(),
            flag_redraw: false, flag_refresh: false, status_text: String::new(),
            is_global: false, global_size_y: 0, hud_padding: false }
    }
    pub fn region(&self, region_type: RegionType) -> Option<&Region> {
        self.regions.iter().find(|r| r.region_type == region_type)
    }
    pub fn region_mut(&mut self, region_type: RegionType) -> Option<&mut Region> {
        self.regions.iter_mut().find(|r| r.region_type == region_type)
    }
    pub fn tag_redraw(&mut self) {
        self.flag_redraw = true;
        for region in &mut self.regions { region.tag_redraw(); }
    }
    pub fn tag_redraw_no_rebuild(&mut self) {
        for region in &mut self.regions { region.tag_redraw_no_rebuild(); }
    }
    pub fn tag_redraw_regiontype(&mut self, region_type: RegionType) {
        if let Some(region) = self.region_mut(region_type) {
            region.tag_redraw();
        }
    }
    pub fn tag_refresh(&mut self) {
        self.flag_refresh = true;
        for region in &mut self.regions { region.tag_refresh_ui(); }
    }
    pub fn do_refresh(&mut self) -> ScreenAction {
        self.flag_refresh = false;
        ScreenAction::AreaRefresh { area: self.id }
    }
    pub fn status_text_set(&mut self, text: &str) -> ScreenAction {
        self.status_text = text.into();
        ScreenAction::StatusText(text.into())
    }
    pub fn new_space(&mut self, space_type: SpaceType) {
        self.prev_space_type = Some(self.space_type);
        self.space_type = space_type;
        self.tag_refresh();
    }
    pub fn prev_space(&mut self) {
        if let Some(prev) = self.prev_space_type.take() {
            self.prev_space_type = Some(self.space_type);
            self.space_type = prev;
            self.tag_refresh();
        }
    }
    pub fn icon(&self) -> i32 { self.space_type as i32 }
    pub fn header_size(&self, widget_unit: i32) -> i32 {
        if self.region(RegionType::Header).map(|r| r.visible).unwrap_or(false) {
            widget_unit
        } else { 0 }
    }
    pub fn max_region_size(&self, edge_size: i32) -> i32 {
        // A region may grow to at most 80% of the area dimension.
        ((edge_size as f32) * 0.8) as i32
    }
    pub fn search_filter_get(&self, region_type: RegionType) -> Option<&str> {
        self.region(region_type).map(|r| r.search_filter.as_str())
    }
    pub fn search_filter_update(&mut self) {
        for region in &mut self.regions {
            if region.flag_search_filter_update {
                region.flag_search_filter_update = false;
                region.tag_refresh_ui();
            }
        }
    }
}

pub fn area_swap_space(a: &mut Area, b: &mut Area) {
    std::mem::swap(&mut a.space_type, &mut b.space_type);
    std::mem::swap(&mut a.regions, &mut b.regions);
    a.tag_refresh();
    b.tag_refresh();
}
pub fn area_has_shared_border(a: &Area, b: &Area) -> bool {
    let vertical = (a.rect.xmax == b.rect.xmin || b.rect.xmax == a.rect.xmin)
        && a.rect.ymin < b.rect.ymax && b.rect.ymin < a.rect.ymax;
    let horizontal = (a.rect.ymax == b.rect.ymin || b.rect.ymax == a.rect.ymin)
        && a.rect.xmin < b.rect.xmax && b.rect.xmin < a.rect.xmax;
    vertical || horizontal
}
pub fn area_global_size_y(area: &Area) -> i32 {
    if area.is_global { area.global_size_y } else { 0 }
}
pub fn area_is_global(area: &Area) -> bool { area.is_global }
pub fn region_global_size_y(widget_unit: i32) -> i32 { widget_unit }

#[derive(Clone, Debug)]
pub struct Screen {
    pub id: u64,
    pub name: String,
    pub areas: Vec<Area>,
    pub active_area: Option<u64>,
    pub scene: Option<u64>,
    pub anim_timer_active: bool,
    pub anim_redraws: i32,
    pub temp_space_type: Option<SpaceType>,
    pub full_area: Option<u64>,
}
impl Screen {
    pub fn area_active(&self) -> Option<&Area> {
        let id = self.active_area?;
        self.areas.iter().find(|a| a.id == id)
    }
    pub fn set_active_region(&mut self, xy: [i32; 2]) -> Option<(u64, u64)> {
        for area in &self.areas {
            if area.rect.contains(xy[0], xy[1]) {
                self.active_area = Some(area.id);
                let region = area.regions.iter()
                    .find(|r| r.visible && r.rect.contains(xy[0], xy[1]))
                    .map(|r| r.id)
                    .unwrap_or(0);
                return Some((area.id, region));
            }
        }
        None
    }
    pub fn tag_redraw_all(&mut self) {
        for area in &mut self.areas { area.tag_redraw(); }
    }
    pub fn animation_timer_update(&mut self, redraws: i32) {
        self.anim_redraws = redraws;
    }
    pub fn animation_timer_remove(&mut self) -> ScreenAction {
        self.anim_timer_active = false;
        ScreenAction::AnimationTimerRemove
    }
    pub fn restore_temp_type(&mut self, area_id: u64) {
        if let Some(temp) = self.temp_space_type.take() {
            if let Some(area) = self.areas.iter_mut().find(|a| a.id == area_id) {
                area.space_type = temp;
                area.tag_refresh();
            }
        }
    }
    pub fn full_prevspace(&mut self, area_id: u64) {
        self.full_area = Some(area_id);
        if let Some(area) = self.areas.iter_mut().find(|a| a.id == area_id) {
            self.temp_space_type = Some(area.space_type);
        }
    }
    pub fn full_restore(&mut self) {
        if let Some(area_id) = self.full_area.take() {
            self.restore_temp_type(area_id);
        }
    }
    pub fn stereo3d_required(&self, scene_stereo: bool, view3d_stereo: bool) -> bool {
        scene_stereo && view3d_stereo
            && self.areas.iter().any(|a| a.space_type == SpaceType::View3d)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Workspace {
    pub id: u64,
    pub name: String,
    pub layouts: Vec<u64>,
    pub active_layout: usize,
    pub scene: Option<u64>,
    pub status_text: String,
}
impl Workspace {
    pub fn layout_cycle(&mut self, direction: i16) -> Option<u64> {
        if self.layouts.is_empty() { return None; }
        let n = self.layouts.len() as i32;
        self.active_layout = (self.active_layout as i32 + direction as i32)
            .rem_euclid(n) as usize;
        Some(self.layouts[self.active_layout])
    }
    pub fn layout_delete(&mut self, layout: u64) -> Option<ScreenAction> {
        if self.layouts.len() <= 1 { return None; }
        let pos = self.layouts.iter().position(|&l| l == layout)?;
        self.layouts.remove(pos);
        if self.active_layout >= self.layouts.len() {
            self.active_layout = self.layouts.len() - 1;
        }
        Some(ScreenAction::WorkspaceLayoutDelete { layout })
    }
    pub fn scene_data_sync(&mut self, scene: u64) { self.scene = Some(scene); }
    pub fn status_text_set(&mut self, text: &str) -> ScreenAction {
        self.status_text = text.into();
        ScreenAction::StatusText(text.into())
    }
}

pub const SCREEN_OPERATORS: &[&str] = &[
    "SCREEN_OT_area_split", "SCREEN_OT_area_join", "SCREEN_OT_area_swap",
    "SCREEN_OT_area_dupli", "SCREEN_OT_area_close", "SCREEN_OT_area_move",
    "SCREEN_OT_region_scale", "SCREEN_OT_region_flip",
    "SCREEN_OT_region_toggle", "SCREEN_OT_screen_set",
    "SCREEN_OT_screen_new", "SCREEN_OT_screen_delete",
    "SCREEN_OT_animation_play", "SCREEN_OT_animation_cancel",
    "SCREEN_OT_frame_offset", "SCREEN_OT_marker_add",
    "SCREEN_OT_marker_move", "SCREEN_OT_marker_delete",
    "SCREEN_OT_marker_rename", "SCREEN_OT_marker_camera_bind",
    "SCREEN_OT_space_context_cycle", "SCREEN_OT_back_to_previous",
    "SCREEN_OT_header", "SCREEN_OT_header_toggle_menus",
    "SCREEN_OT_userpref_show", "SCREEN_OT_info_log_show",
    "SCREEN_OT_screenshot", "SCREEN_OT_screencast",
    "SCREEN_OT_fullscreen_area", "SCREEN_OT_toggle_fullscreen",
    "SCREEN_OT_quadview", "SCREEN_OT_redo_last",
    "SCREEN_OT_repeat_last", "SCREEN_OT_repeat_history",
    "SCREEN_OT_keyframe_insert_menu", "SCREEN_OT_keyframe_delete_v3d",
    "SCREEN_OT_dopesheet_view_all", "SCREEN_OT_action_zone",
    "SCREEN_OT_space_type_set_or_cycle", "SCREEN_OT_execute_preset",
    "SCREEN_OT_region_context_menu", "SCREEN_OT_drivers_editor_show",
];
pub const WORKSPACE_OPERATORS: &[&str] = &[
    "WORKSPACE_OT_append_activate", "WORKSPACE_OT_add", "WORKSPACE_OT_delete",
    "WORKSPACE_OT_duplicate", "WORKSPACE_OT_cycle",
    "WORKSPACE_OT_reorder_to_front", "WORKSPACE_OT_status_text_set",
];
pub fn operatortypes_screen() -> Vec<ScreenAction> {
    SCREEN_OPERATORS.iter().map(|id| ScreenAction::RegisterOperator(id)).collect()
}
pub fn operatortypes_workspace() -> Vec<ScreenAction> {
    WORKSPACE_OPERATORS.iter().map(|id| ScreenAction::RegisterOperator(id)).collect()
}
pub fn keymap_screen() -> Vec<ScreenAction> {
    vec![ScreenAction::RegisterKeymap("Screen"),
        ScreenAction::RegisterKeymap("Window")]
}
pub fn spacetypes_keymap() -> Vec<ScreenAction> {
    vec![ScreenAction::RegisterKeymap("Frames")]
}

/// Context snapshot the ED_operator_* polls read.
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub has_screen: bool,
    pub has_scene: bool,
    pub scene_editable: bool,
    pub sequencer_scene: bool,
    pub has_area: bool,
    pub has_region: bool,
    pub space_type: Option<SpaceType>,
    pub region_type: Option<RegionType>,
    pub is_background: bool,
    pub main_window_active: bool,
    pub object_mode: bool,
    pub has_active_object: bool,
    pub active_object_editable: bool,
    pub active_object_local: bool,
    pub active_object_is_mesh: bool,
    pub has_edit_object: bool,
    pub file_browsing: bool,
    pub asset_browsing: bool,
    pub node_editable: bool,
}
impl PollContext {
    fn space_is(&self, space: SpaceType) -> bool {
        self.has_area && self.space_type == Some(space)
    }
    fn region_in(&self, space: SpaceType) -> bool {
        self.space_is(space) && self.has_region
    }
}
pub fn operator_screenactive(c: &PollContext) -> bool { c.has_screen }
pub fn operator_active_screen_and_scene(c: &PollContext) -> bool {
    c.has_screen && c.has_scene
}
pub fn operator_screenactive_nobackground(c: &PollContext) -> bool {
    c.has_screen && !c.is_background
}
pub fn operator_screen_mainwinactive(c: &PollContext) -> bool {
    c.has_screen && c.main_window_active
}
pub fn operator_areaactive(c: &PollContext) -> bool { c.has_area }
pub fn operator_regionactive(c: &PollContext) -> bool { c.has_region }
pub fn operator_scene(c: &PollContext) -> bool { c.has_scene }
pub fn operator_scene_editable(c: &PollContext) -> bool {
    c.has_scene && c.scene_editable
}
pub fn operator_sequencer_scene(c: &PollContext) -> bool {
    c.has_scene && c.sequencer_scene
}
pub fn operator_sequencer_scene_editable(c: &PollContext) -> bool {
    operator_sequencer_scene(c) && c.scene_editable
}
pub fn operator_objectmode(c: &PollContext) -> bool {
    c.has_scene && c.object_mode
}
pub fn operator_view3d_active(c: &PollContext) -> bool { c.space_is(SpaceType::View3d) }
pub fn operator_region_view3d_active(c: &PollContext) -> bool {
    c.region_in(SpaceType::View3d)
}
pub fn operator_region_gizmo_active(c: &PollContext) -> bool {
    operator_region_view3d_active(c)
        && c.region_type == Some(RegionType::Window)
}
pub fn operator_animview_active(c: &PollContext) -> bool {
    matches!(c.space_type, Some(SpaceType::Graph | SpaceType::DopeSheet
        | SpaceType::Nla | SpaceType::Sequence)) && c.has_area
}
pub fn operator_region_animview_active(c: &PollContext) -> bool {
    operator_animview_active(c) && c.has_region
}
pub fn operator_outliner_active(c: &PollContext) -> bool { c.space_is(SpaceType::Outliner) }
pub fn operator_region_outliner_active(c: &PollContext) -> bool {
    c.region_in(SpaceType::Outliner)
}
pub fn operator_outliner_active_no_editobject(c: &PollContext) -> bool {
    operator_outliner_active(c) && !c.has_edit_object
}
pub fn operator_file_active(c: &PollContext) -> bool { c.space_is(SpaceType::File) }
pub fn operator_region_file_active(c: &PollContext) -> bool { c.region_in(SpaceType::File) }
pub fn operator_file_browsing_active(c: &PollContext) -> bool {
    operator_file_active(c) && c.file_browsing
}
pub fn operator_asset_browsing_active(c: &PollContext) -> bool {
    operator_file_active(c) && c.asset_browsing
}
pub fn operator_spreadsheet_active(c: &PollContext) -> bool {
    c.space_is(SpaceType::Spreadsheet)
}
pub fn operator_action_active(c: &PollContext) -> bool { c.space_is(SpaceType::DopeSheet) }
pub fn operator_region_action_active(c: &PollContext) -> bool {
    c.region_in(SpaceType::DopeSheet)
}
pub fn operator_buttons_active(c: &PollContext) -> bool { c.space_is(SpaceType::Properties) }
pub fn operator_node_active(c: &PollContext) -> bool { c.space_is(SpaceType::Node) }
pub fn operator_node_editable(c: &PollContext) -> bool {
    operator_node_active(c) && c.node_editable
}
pub fn operator_graphedit_active(c: &PollContext) -> bool { c.space_is(SpaceType::Graph) }
pub fn operator_region_graphedit_active(c: &PollContext) -> bool {
    c.region_in(SpaceType::Graph)
}
pub fn operator_sequencer_active(c: &PollContext) -> bool { c.space_is(SpaceType::Sequence) }
pub fn operator_sequencer_active_editable(c: &PollContext) -> bool {
    operator_sequencer_active(c) && c.scene_editable
}
pub fn operator_image_active(c: &PollContext) -> bool { c.space_is(SpaceType::Image) }
pub fn operator_nla_active(c: &PollContext) -> bool { c.space_is(SpaceType::Nla) }
pub fn operator_region_nla_active(c: &PollContext) -> bool { c.region_in(SpaceType::Nla) }
pub fn operator_info_active(c: &PollContext) -> bool { c.space_is(SpaceType::Info) }
pub fn operator_region_info_active(c: &PollContext) -> bool { c.region_in(SpaceType::Info) }
pub fn operator_console_active(c: &PollContext) -> bool { c.space_is(SpaceType::Console) }
pub fn operator_preferences_active(c: &PollContext) -> bool { c.space_is(SpaceType::UserPref) }
pub fn operator_object_active_only(c: &PollContext) -> bool { c.has_active_object }
pub fn operator_object_active(c: &PollContext) -> bool {
    c.has_scene && c.has_active_object
}
pub fn operator_object_active_objectmode(c: &PollContext) -> bool {
    operator_object_active(c) && c.object_mode
}
pub fn operator_object_active_editable(c: &PollContext) -> bool {
    operator_object_active(c) && c.active_object_editable
}
pub fn operator_object_active_local_editable(c: &PollContext) -> bool {
    operator_object_active_editable(c) && c.active_object_local
}
pub fn operator_object_active_editable_mesh(c: &PollContext) -> bool {
    operator_object_active_editable(c) && c.active_object_is_mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn region_tags_and_blend() {
        let mut region = Region::new(1, RegionType::Tools,
            Rcti { xmin: 0, xmax: 100, ymin: 0, ymax: 200 });
        region.floating_init();
        assert_eq!(region.blend_alpha(), 0.0);
        region.visible = true;
        while region.visibility_change_animated(0.1) {}
        assert_eq!(region.blend_alpha(), 1.0);
        region.tag_refresh_ui();
        assert!(region.flag_do_layout && region.flag_do_draw);
        region.do_layout();
        region.do_draw();
        assert!(!region.flag_do_layout && !region.flag_do_draw);
    }
    #[test]
    fn areas_borders_and_polls() {
        let a = Area::new(1, SpaceType::View3d,
            Rcti { xmin: 0, xmax: 100, ymin: 0, ymax: 100 });
        let b = Area::new(2, SpaceType::Outliner,
            Rcti { xmin: 100, xmax: 200, ymin: 0, ymax: 100 });
        assert!(area_has_shared_border(&a, &b));
        let ctx = PollContext { has_screen: true, has_scene: true,
            has_area: true, has_region: true,
            space_type: Some(SpaceType::View3d),
            region_type: Some(RegionType::Window),
            has_active_object: true, active_object_editable: true,
            active_object_is_mesh: true, ..Default::default() };
        assert!(operator_region_gizmo_active(&ctx));
        assert!(operator_object_active_editable_mesh(&ctx));
        assert!(!operator_node_active(&ctx));
    }
    #[test]
    fn workspace_layout_cycle() {
        let mut ws = Workspace { layouts: vec![1, 2, 3], ..Default::default() };
        assert_eq!(ws.layout_cycle(1), Some(2));
        assert_eq!(ws.layout_cycle(-1), Some(1));
        assert!(ws.layout_delete(1).is_some());
        assert_eq!(ws.layouts, vec![2, 3]);
    }
}
