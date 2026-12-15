//! Theme resources: color-id -> theme-field table (275 entries),
//! theme state, and the shade/blend/value accessors over a stand-in
//! theme whose fields are addressed by their upstream path strings.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/resources.cc";
pub const ORIGINAL_LINES: u32 = 1580;
pub const STATUS: &str =
    "written-partial: DNA bTheme struct layout/default theme values, GPU frame-buffer clear, icon init/free";

use std::collections::HashMap;

pub const ERROR_COLOR: [u8; 4] = [240, 0, 240, 255];
pub const NONE_COLOR: [u8; 4] = [0, 0, 0, 0];
pub const WHITE: [u8; 4] = [255, 255, 255, 255];
pub const BLACK: [u8; 4] = [0, 0, 0, 255];

/// Space types (subset naming upstream SPACE_* ids used for theme pick).
pub mod space {
    pub const VIEW3D: i32 = 1;
    pub const PROPERTIES: i32 = 4;
    pub const FILE: i32 = 5;
    pub const IMAGE: i32 = 6;
    pub const SEQ: i32 = 7;
    pub const OUTLINER: i32 = 9;
    pub const USERPREF: i32 = 16;
    pub const PROJECT: i32 = 30;
}
/// Region types relevant to TH_BACK resolution / icon coloring.
pub mod region {
    pub const WINDOW: i32 = 1;
    pub const HEADER: i32 = 2;
    pub const CHANNELS: i32 = 4;
    pub const PREVIEW: i32 = 5;
    pub const NAV_BAR: i32 = 9;
    pub const FOOTER: i32 = 12;
    pub const ASSET_SHELF: i32 = 16;
    pub const ASSET_SHELF_HEADER: i32 = 17;
}

/// Which ThemeSpace a spacetype maps to (upstream switch; default view3d).
pub fn theme_space_name(spacetype: i32) -> &'static str {
    match spacetype {
        4 => "space_properties",
        1 => "space_view3d",
        2 => "space_graph",
        5 => "space_file",
        3 => "space_nla",
        8 => "space_action",
        7 => "space_sequencer",
        6 => "space_image",
        10 => "space_text",
        9 => "space_outliner",
        11 => "space_info",
        16 | 30 => "space_preferences",
        12 => "space_console",
        13 => "space_node",
        14 => "space_clip",
        17 => "space_topbar",
        18 => "space_statusbar",
        19 => "space_spreadsheet",
        _ => "space_view3d",
    }
}

/// Color ids below TH_THEMEUI come from the UI-buttons theme.
pub const TH_THEMEUI: i32 = 1000;
/// Numeric stand-in ids: table index + 1 for space colors; the small
/// UI ids below are < TH_THEMEUI as upstream.
pub fn color_id(name: &str) -> Option<i32> {
    match name {
        "TH_NONE" => Some(1),
        "TH_BLACK" => Some(2),
        "TH_WHITE" => Some(3),
        "TH_REDALERT" => Some(4),
        "TH_ERROR" => Some(5),
        "TH_WARNING" => Some(6),
        "TH_INFO" => Some(7),
        "TH_SUCCESS" => Some(8),
        "TH_LINK" => Some(9),
        _ => COLOR_TABLE
            .iter()
            .position(|(n, _)| *n == name)
            .map(|i| TH_THEMEUI + i as i32),
    }
}
pub fn color_name(id: i32) -> Option<&'static str> {
    if id < TH_THEMEUI {
        return COLOR_TABLE
            .iter()
            .find(|(n, _)| color_id(n) == Some(id))
            .map(|(n, _)| *n);
    }
    COLOR_TABLE.get((id - TH_THEMEUI) as usize).map(|(n, _)| *n)
}

/// (color id name, theme field path) for every case in get_color_ptr.
/// `ts->` paths resolve inside the selected ThemeSpace; `btheme->`
/// paths are theme-global; bare names are the static colors.
pub const COLOR_TABLE: &[(&str, &str)] = &[
    ("TH_NONE","none"), ("TH_BLACK","black"),
    ("TH_WHITE","white"), ("TH_REDALERT","btheme->tui.wcol_state.error"),
    ("TH_ERROR","btheme->tui.wcol_state.error"), ("TH_WARNING","btheme->tui.wcol_state.warning"),
    ("TH_INFO","btheme->tui.wcol_state.info"), ("TH_SUCCESS","btheme->tui.wcol_state.success"),
    ("TH_LINK","btheme->tui.link"), ("TH_BACK","ts->back"),
    ("TH_BACK_GRAD","ts->back_grad"), ("TH_BACKGROUND_TYPE","&setting"),
    ("TH_TEXT","btheme->tui.panel_text"), ("TH_TEXT_HI","btheme->regions.channels.text_selected"),
    ("TH_HEADER","ts->header"), ("TH_PANEL_HEADER","btheme->tui.panel_header"),
    ("TH_PANEL_BACK","btheme->tui.panel_back"), ("TH_PANEL_SUB_BACK","btheme->tui.panel_sub_back"),
    ("TH_PANEL_OUTLINE","btheme->tui.panel_outline"), ("TH_PANEL_ACTIVE","btheme->tui.panel_active"),
    ("TH_TAB_TEXT","btheme->tui.wcol_tab.text"), ("TH_TAB_TEXT_HI","btheme->tui.wcol_tab.text_sel"),
    ("TH_TAB_ACTIVE","btheme->tui.wcol_tab.inner_sel"), ("TH_TAB_INACTIVE","btheme->tui.wcol_tab.inner"),
    ("TH_TAB_OUTLINE","btheme->tui.wcol_tab.outline"), ("TH_TAB_OUTLINE_ACTIVE","btheme->tui.wcol_tab.outline_sel"),
    ("TH_TAB_BACK","btheme->regions.sidebars.tab_back"), ("TH_SHADE1","ts->shade1"),
    ("TH_SHADE2","ts->shade2"), ("TH_HILITE","ts->hilite"),
    ("TH_GRID","ts->grid"), ("TH_GRID_MAJOR","ts->grid_major"),
    ("TH_TIME_SCRUB_BACKGROUND","btheme->regions.scrubbing.back"), ("TH_TIME_SCRUB_TEXT","btheme->regions.scrubbing.text"),
    ("TH_TIME_MARKER_LINE","btheme->regions.scrubbing.time_marker"), ("TH_TIME_MARKER_LINE_SELECTED","btheme->regions.scrubbing.time_marker_selected"),
    ("TH_VIEW_OVERLAY","ts->view_overlay"), ("TH_WIRE","ts->wire"),
    ("TH_WIRE_INNER","ts->syntaxr"), ("TH_WIRE_EDIT","ts->wire_edit"),
    ("TH_LIGHT","ts->lamp"), ("TH_SPEAKER","ts->speaker"),
    ("TH_CAMERA","ts->camera"), ("TH_EMPTY","ts->empty"),
    ("TH_SELECT","btheme->space_view3d.select"), ("TH_ACTIVE","ts->active"),
    ("TH_GROUP","btheme->common.anim.channel_group"), ("TH_GROUP_ACTIVE","btheme->common.anim.channel_group_active"),
    ("TH_TRANSFORM","btheme->space_view3d.transform"), ("TH_VERTEX","ts->vertex"),
    ("TH_VERTEX_SELECT","ts->vertex_select"), ("TH_VERTEX_ACTIVE","ts->vertex_active"),
    ("TH_VERTEX_UNREFERENCED","ts->vertex_unreferenced"), ("TH_VERTEX_SIZE","&ts->vertex_size"),
    ("TH_OUTLINE_WIDTH","&ts->outline_width"), ("TH_OBCENTER_DIA","&ts->obcenter_dia"),
    ("TH_EDGE","ts->edge"), ("TH_EDGE_WIDTH","&ts->edge_width"),
    ("TH_EDGE_SELECT","ts->edge_select"), ("TH_EDGE_MODE_SELECT","ts->edge_mode_select"),
    ("TH_EDITMESH_ACTIVE","ts->editmesh_active"), ("TH_FACE","ts->face"),
    ("TH_FACE_SELECT","ts->face_select"), ("TH_FACE_MODE_SELECT","ts->face_mode_select"),
    ("TH_FACE_RETOPOLOGY","ts->face_retopology"), ("TH_FACE_BACK","ts->face_back"),
    ("TH_FACE_FRONT","ts->face_front"), ("TH_FACEDOT_SIZE","&ts->facedot_size"),
    ("TH_BEVEL","btheme->space_view3d.bevel"), ("TH_CREASE","btheme->space_view3d.crease"),
    ("TH_SEAM","btheme->space_view3d.seam"), ("TH_SHARP","btheme->space_view3d.sharp"),
    ("TH_FREESTYLE","btheme->space_view3d.freestyle"), ("TH_DRAWEXTRA_EDGELEN","ts->extra_edge_len"),
    ("TH_DRAWEXTRA_EDGEANG","ts->extra_edge_angle"), ("TH_DRAWEXTRA_FACEAREA","ts->extra_face_area"),
    ("TH_DRAWEXTRA_FACEANG","ts->extra_face_angle"), ("TH_NORMAL","ts->normal"),
    ("TH_VNORMAL","ts->vertex_normal"), ("TH_LNORMAL","ts->loop_normal"),
    ("TH_BONE_SOLID","ts->bone_solid"), ("TH_BONE_POSE","ts->bone_pose"),
    ("TH_BONE_POSE_ACTIVE","ts->bone_pose_active"), ("TH_BONE_LOCKED_WEIGHT","ts->bone_locked_weight"),
    ("TH_LONGKEY","btheme->common.anim.long_key"), ("TH_LONGKEY_SELECT","btheme->common.anim.long_key_selected"),
    ("TH_STRIP","ts->strip"), ("TH_STRIP_SELECT","ts->strip_select"),
    ("TH_CHANNEL","btheme->common.anim.channel"), ("TH_CHANNEL_SELECT","btheme->common.anim.channel_selected"),
    ("TH_KEYTYPE_KEYFRAME","btheme->common.anim.keyframe"), ("TH_KEYTYPE_KEYFRAME_SELECT","btheme->common.anim.keyframe_selected"),
    ("TH_KEYTYPE_EXTREME","btheme->common.anim.keyframe_extreme"), ("TH_KEYTYPE_EXTREME_SELECT","btheme->common.anim.keyframe_extreme_selected"),
    ("TH_KEYTYPE_BREAKDOWN","btheme->common.anim.keyframe_breakdown"), ("TH_KEYTYPE_BREAKDOWN_SELECT","btheme->common.anim.keyframe_breakdown_selected"),
    ("TH_KEYTYPE_JITTER","btheme->common.anim.keyframe_jitter"), ("TH_KEYTYPE_JITTER_SELECT","btheme->common.anim.keyframe_jitter_selected"),
    ("TH_KEYTYPE_MOVEHOLD","btheme->common.anim.keyframe_moving_hold"), ("TH_KEYTYPE_MOVEHOLD_SELECT","btheme->common.anim.keyframe_moving_hold_selected"),
    ("TH_KEYTYPE_GENERATED","btheme->common.anim.keyframe_generated"), ("TH_KEYTYPE_GENERATED_SELECT","btheme->common.anim.keyframe_generated_selected"),
    ("TH_KEYBORDER","ts->keyborder"), ("TH_KEYBORDER_SELECT","ts->keyborder_select"),
    ("TH_CFRAME","btheme->common.anim.playhead"), ("TH_FRAME_BEFORE","ts->before_current_frame"),
    ("TH_FRAME_AFTER","ts->after_current_frame"), ("TH_TIME_GP_KEYFRAME","ts->time_gp_keyframe"),
    ("TH_NURB_ULINE","ts->nurb_uline"), ("TH_NURB_VLINE","ts->nurb_vline"),
    ("TH_NURB_SEL_ULINE","ts->nurb_sel_uline"), ("TH_NURB_SEL_VLINE","ts->nurb_sel_vline"),
    ("TH_HANDLE_FREE","btheme->common.curves.handle_free"), ("TH_HANDLE_SEL_FREE","btheme->common.curves.handle_sel_free"),
    ("TH_HANDLE_AUTO","btheme->common.curves.handle_auto"), ("TH_HANDLE_SEL_AUTO","btheme->common.curves.handle_sel_auto"),
    ("TH_HANDLE_VECT","btheme->common.curves.handle_vect"), ("TH_HANDLE_SEL_VECT","btheme->common.curves.handle_sel_vect"),
    ("TH_HANDLE_ALIGN","btheme->common.curves.handle_align"), ("TH_HANDLE_SEL_ALIGN","btheme->common.curves.handle_sel_align"),
    ("TH_HANDLE_AUTOCLAMP","btheme->common.curves.handle_auto_clamped"), ("TH_HANDLE_SEL_AUTOCLAMP","btheme->common.curves.handle_sel_auto_clamped"),
    ("TH_SYNTAX_B","ts->syntaxb"), ("TH_SYNTAX_V","ts->syntaxv"),
    ("TH_SYNTAX_C","ts->syntaxc"), ("TH_SYNTAX_L","ts->syntaxl"),
    ("TH_SYNTAX_D","ts->syntaxd"), ("TH_SYNTAX_R","ts->syntaxr"),
    ("TH_SYNTAX_N","ts->syntaxn"), ("TH_SYNTAX_S","ts->syntaxs"),
    ("TH_LINENUMBERS","ts->line_numbers"), ("TH_NODE","ts->syntaxl"),
    ("TH_NODE_OUTLINE","ts->node_outline"), ("TH_NODE_INPUT","ts->syntaxn"),
    ("TH_NODE_OUTPUT","ts->nodeclass_output"), ("TH_NODE_COLOR","ts->syntaxb"),
    ("TH_NODE_FILTER","ts->nodeclass_filter"), ("TH_NODE_VECTOR","ts->nodeclass_vector"),
    ("TH_NODE_TEXTURE","ts->nodeclass_texture"), ("TH_NODE_SCRIPT","ts->nodeclass_script"),
    ("TH_NODE_GEOMETRY","ts->nodeclass_geometry"), ("TH_NODE_ATTRIBUTE","ts->nodeclass_attribute"),
    ("TH_NODE_SHADER","ts->nodeclass_shader"), ("TH_NODE_CONVERTER","ts->syntaxv"),
    ("TH_NODE_GROUP","ts->syntaxc"), ("TH_NODE_INTERFACE","ts->console_output"),
    ("TH_NODE_FRAME","ts->movie"), ("TH_NODE_MATTE","ts->syntaxs"),
    ("TH_NODE_DISTORT","ts->syntaxd"), ("TH_NODE_GRID_LEVELS","&ts->grid_levels"),
    ("TH_NODE_ZONE_SIMULATION","ts->node_zone_simulation"), ("TH_NODE_ZONE_REPEAT","ts->node_zone_repeat"),
    ("TH_NODE_ZONE_FOREACH_GEOMETRY_ELEMENT","ts->node_zone_foreach_geometry_element"), ("TH_NODE_ZONE_CLOSURE","ts->node_zone_closure"),
    ("TH_SIMULATED_FRAMES","ts->simulated_frames"), ("TH_SEQ_MOVIE","ts->movie"),
    ("TH_SEQ_MOVIECLIP","ts->movieclip"), ("TH_SEQ_MASK","ts->mask"),
    ("TH_SEQ_IMAGE","ts->image"), ("TH_SEQ_SCENE","ts->scene"),
    ("TH_SEQ_AUDIO","ts->audio"), ("TH_SEQ_EFFECT","ts->effect"),
    ("TH_SEQ_TRANSITION","ts->transition"), ("TH_SEQ_META","ts->meta"),
    ("TH_SEQ_TEXT","ts->text_strip"), ("TH_SEQ_PREVIEW","ts->preview_back"),
    ("TH_SEQ_COLOR","ts->color_strip"), ("TH_SEQ_ACTIVE","ts->active_strip"),
    ("TH_SEQ_SELECTED","ts->selected_strip"), ("TH_SEQ_TEXT_CURSOR","ts->text_strip_cursor"),
    ("TH_SEQ_SELECTED_TEXT","ts->selected_text"), ("TH_CONSOLE_OUTPUT","ts->console_output"),
    ("TH_CONSOLE_INPUT","ts->console_input"), ("TH_CONSOLE_INFO","ts->console_info"),
    ("TH_CONSOLE_ERROR","ts->console_error"), ("TH_CONSOLE_CURSOR","ts->console_cursor"),
    ("TH_CONSOLE_SELECT","ts->console_select"), ("TH_HANDLE_VERTEX","btheme->common.curves.handle_vertex"),
    ("TH_HANDLE_VERTEX_SELECT","btheme->common.curves.handle_vertex_select"), ("TH_HANDLE_VERTEX_SIZE","&btheme->common.curves.handle_vertex_size"),
    ("TH_GP_WIRE_EDIT","ts->gp_wire_edit"), ("TH_GP_VERTEX","ts->gp_vertex"),
    ("TH_GP_VERTEX_SELECT","ts->gp_vertex_select"), ("TH_GP_VERTEX_SIZE","&ts->gp_vertex_size"),
    ("TH_DOPESHEET_CHANNELOB","btheme->common.anim.channels"), ("TH_DOPESHEET_CHANNELSUBOB","btheme->common.anim.channels_sub"),
    ("TH_DOPESHEET_IPOLINE","ts->anim_interpolation_linear"), ("TH_DOPESHEET_IPOCONST","ts->anim_interpolation_constant"),
    ("TH_DOPESHEET_IPOOTHER","ts->anim_interpolation_other"), ("TH_PREVIEW_BACK","ts->preview_back"),
    ("TH_STITCH_PREVIEW_FACE","ts->preview_stitch_face"), ("TH_STITCH_PREVIEW_EDGE","ts->preview_stitch_edge"),
    ("TH_STITCH_PREVIEW_VERT","ts->preview_stitch_vert"), ("TH_STITCH_PREVIEW_STITCHABLE","ts->preview_stitch_stitchable"),
    ("TH_STITCH_PREVIEW_UNSTITCHABLE","ts->preview_stitch_unstitchable"), ("TH_STITCH_PREVIEW_ACTIVE","ts->preview_stitch_active"),
    ("TH_METADATA_BG","ts->metadatabg"), ("TH_METADATA_TEXT","ts->metadatatext"),
    ("TH_UV_SHADOW","ts->uv_shadow"), ("TH_MARKER_OUTLINE","ts->marker_outline"),
    ("TH_MARKER","ts->marker"), ("TH_ACT_MARKER","ts->act_marker"),
    ("TH_SEL_MARKER","ts->sel_marker"), ("TH_BUNDLE_SOLID","ts->bundle_solid"),
    ("TH_DIS_MARKER","ts->dis_marker"), ("TH_PATH_BEFORE","ts->path_before"),
    ("TH_PATH_AFTER","ts->path_after"), ("TH_PATH_KEYFRAME_BEFORE","ts->path_keyframe_before"),
    ("TH_PATH_KEYFRAME_AFTER","ts->path_keyframe_after"), ("TH_CAMERA_PATH","ts->camera_path"),
    ("TH_CAMERA_PASSEPARTOUT","ts->camera_passepartout"), ("TH_LOCK_MARKER","ts->lock_marker"),
    ("TH_MATCH","ts->match"), ("TH_SELECT_HIGHLIGHT","ts->selected_highlight"),
    ("TH_SELECT_ACTIVE","ts->active"), ("TH_SELECTED_OBJECT","ts->selected_object"),
    ("TH_ACTIVE_OBJECT","ts->active_object"), ("TH_EDITED_OBJECT","ts->edited_object"),
    ("TH_ROW_ALTERNATE","ts->row_alternate"), ("TH_SKIN_ROOT","ts->skin_root"),
    ("TH_ANIM_ACTIVE","ts->anim_active"), ("TH_ANIM_INACTIVE","ts->anim_non_active"),
    ("TH_ANIM_PREVIEW_RANGE","btheme->common.anim.preview_range"), ("TH_ANIM_SCENE_STRIP_RANGE","btheme->common.anim.scene_strip_range"),
    ("TH_NLA_TWEAK","ts->nla_tweaking"), ("TH_NLA_TWEAK_DUPLI","ts->nla_tweakdupli"),
    ("TH_NLA_TRACK","btheme->common.anim.channel"), ("TH_NLA_TRANSITION","ts->nla_transition"),
    ("TH_NLA_TRANSITION_SEL","ts->nla_transition_sel"), ("TH_NLA_META","ts->nla_meta"),
    ("TH_NLA_META_SEL","ts->nla_meta_sel"), ("TH_NLA_SOUND","ts->nla_sound"),
    ("TH_NLA_SOUND_SEL","ts->nla_sound_sel"), ("TH_WIDGET_EMBOSS","btheme->tui.widget_emboss"),
    ("TH_EDITOR_BORDER","btheme->tui.editor_border"), ("TH_EDITOR_OUTLINE","btheme->tui.editor_outline"),
    ("TH_EDITOR_OUTLINE_ACTIVE","btheme->tui.editor_outline_active"), ("TH_WIDGET_TEXT_CURSOR","btheme->tui.widget_text_cursor"),
    ("TH_WIDGET_TEXT_SELECTION","btheme->tui.wcol_text.item"), ("TH_WIDGET_TEXT_HIGHLIGHT","btheme->tui.wcol_text.text_sel"),
    ("TH_TRANSPARENT_CHECKER_PRIMARY","btheme->tui.transparent_checker_primary"), ("TH_TRANSPARENT_CHECKER_SECONDARY","btheme->tui.transparent_checker_secondary"),
    ("TH_TRANSPARENT_CHECKER_SIZE","&btheme->tui.transparent_checker_size"), ("TH_AXIS_X","btheme->tui.xaxis"),
    ("TH_AXIS_Y","btheme->tui.yaxis"), ("TH_AXIS_Z","btheme->tui.zaxis"),
    ("TH_AXIS_W","btheme->tui.waxis"), ("TH_GIZMO_HI","btheme->tui.gizmo_hi"),
    ("TH_GIZMO_PRIMARY","btheme->tui.gizmo_primary"), ("TH_GIZMO_SECONDARY","btheme->tui.gizmo_secondary"),
    ("TH_GIZMO_VIEW_ALIGN","btheme->tui.gizmo_view_align"), ("TH_GIZMO_A","btheme->tui.gizmo_a"),
    ("TH_GIZMO_B","btheme->tui.gizmo_b"), ("TH_ICON_SCENE","btheme->tui.icon_scene"),
    ("TH_ICON_COLLECTION","btheme->tui.icon_collection"), ("TH_ICON_OBJECT","btheme->tui.icon_object"),
    ("TH_ICON_OBJECT_DATA","btheme->tui.icon_object_data"), ("TH_ICON_MODIFIER","btheme->tui.icon_modifier"),
    ("TH_ICON_SHADING","btheme->tui.icon_shading"), ("TH_ICON_FOLDER","btheme->tui.icon_folder"),
    ("TH_ICON_AUTOKEY","btheme->tui.icon_autokey"), ("TH_ICON_FUND","red"),
    ("TH_SCROLL_TEXT","btheme->tui.wcol_scroll.text"), ("TH_INFO_SELECTED","ts->info_selected"),
    ("TH_INFO_SELECTED_TEXT","ts->info_selected_text"), ("TH_INFO_ERROR_TEXT","ts->info_error_text"),
    ("TH_INFO_WARNING_TEXT","ts->info_warning_text"), ("TH_INFO_INFO_TEXT","ts->info_info_text"),
    ("TH_INFO_DEBUG","ts->info_debug"), ("TH_INFO_DEBUG_TEXT","ts->info_debug_text"),
    ("TH_INFO_PROPERTY","ts->info_property"), ("TH_INFO_PROPERTY_TEXT","ts->info_property_text"),
    ("TH_INFO_OPERATOR","ts->info_operator"), ("TH_INFO_OPERATOR_TEXT","ts->info_operator_text"),
    ("TH_V3D_CLIPPING_BORDER","ts->clipping_border_3d"),
];

/// Stand-in bTheme: field path -> RGBA, plus scalar settings.
#[derive(Clone, Debug, Default)]
pub struct BTheme {
    pub name: String,
    pub fields: HashMap<String, [u8; 4]>,
    pub settings: HashMap<String, u8>,
    pub menu_shadow_width: i32,
    pub active_theme_area: i32,
}
impl BTheme {
    pub fn set(&mut self, path: &str, col: [u8; 4]) {
        self.fields.insert(path.to_string(), col);
    }
    pub fn get(&self, path: &str) -> Option<[u8; 4]> {
        self.fields.get(path).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeState {
    pub spacetype: i32,
    pub regionid: i32,
}
impl Default for ThemeState {
    fn default() -> Self {
        Self {
            spacetype: space::VIEW3D,
            regionid: region::WINDOW,
        }
    }
}

/// Theme registry + current state (g_theme_state / U.themes stand-in).
#[derive(Clone, Debug, Default)]
pub struct Resources {
    pub themes: Vec<BTheme>,
    pub state: ThemeState,
    pub icons_initialized: bool,
    pub ui_scale: f32,
}

pub fn resources_init(res: &mut Resources) {
    res.icons_initialized = true; // icons_init
}
pub fn resources_free(res: &mut Resources) {
    res.icons_initialized = false; // icons_free
}

/// `init_default`: ensure the default-named theme exists, move it
/// first, reset state; preserving active_theme_area across the reset
/// of its values to `default_theme`.
pub fn init_default(res: &mut Resources, default_theme: &BTheme) {
    let pos = res.themes.iter().position(|t| t.name == default_theme.name);
    let index = match pos {
        Some(i) => i,
        None => {
            res.themes.push(BTheme {
                name: default_theme.name.clone(),
                ..Default::default()
            });
            res.themes.len() - 1
        }
    };
    let theme = res.themes.remove(index);
    let active_area = theme.active_theme_area;
    let mut theme = default_theme.clone();
    theme.active_theme_area = active_area;
    res.themes.insert(0, theme);
    theme_set(res, 0, 0);
}

/// `theme_set`.
pub fn theme_set(res: &mut Resources, spacetype: i32, regionid: i32) {
    if spacetype != 0 {
        res.state = ThemeState { spacetype, regionid };
    } else if regionid != 0 {
        res.state = ThemeState {
            spacetype: space::PROPERTIES,
            regionid,
        };
    } else {
        res.state = ThemeState::default();
    }
}
pub fn theme_get(res: &Resources) -> Option<&BTheme> {
    res.themes.first()
}
pub fn theme_store(res: &Resources) -> ThemeState {
    res.state
}
pub fn theme_restore(res: &mut Resources, state: ThemeState) {
    res.state = state;
}

fn resolve_path(path: &str, spacetype: i32) -> String {
    if let Some(rest) = path.strip_prefix("ts->") {
        format!("{}.{}", theme_space_name(spacetype), rest)
    } else if let Some(rest) = path.strip_prefix("btheme->") {
        rest.to_string()
    } else {
        path.to_string()
    }
}

/// `get_color_ptr`: resolve a color id to RGBA. Unknown ids and
/// missing fields yield the magenta error color, as upstream.
/// `region_is_overlap` stands in for ED_region_is_overlap (TH_BACK
/// alpha forcing).
pub fn get_color_ptr(
    theme: Option<&BTheme>,
    state: ThemeState,
    spacetype: i32,
    colorid_name: &str,
    region_is_overlap: bool,
) -> [u8; 4] {
    let Some(theme) = theme else {
        return ERROR_COLOR;
    };
    match colorid_name {
        "TH_NONE" => return NONE_COLOR,
        "TH_BLACK" => return BLACK,
        "TH_WHITE" => return WHITE,
        _ => {}
    }
    if colorid_name == "TH_BACK" {
        let path = match state.regionid {
            region::WINDOW | region::PREVIEW => {
                format!("{}.back", theme_space_name(spacetype))
            }
            region::CHANNELS => "regions.channels.back".to_string(),
            region::HEADER | region::FOOTER => {
                format!("{}.header", theme_space_name(spacetype))
            }
            region::NAV_BAR => "regions.sidebars.tab_back".to_string(),
            region::ASSET_SHELF => "regions.asset_shelf.back".to_string(),
            region::ASSET_SHELF_HEADER => "regions.asset_shelf.header_back".to_string(),
            _ => "regions.sidebars.back".to_string(),
        };
        let mut col = theme.get(&path).unwrap_or(ERROR_COLOR);
        if !region_is_overlap {
            col[3] = 255;
        }
        return col;
    }
    let Some((_, path)) = COLOR_TABLE.iter().find(|(n, _)| *n == colorid_name) else {
        return ERROR_COLOR;
    };
    if let Some(setting) = path.strip_prefix('&') {
        // Scalar setting exposed as a byte (e.g. background_type).
        let v = theme.settings.get(setting).copied().unwrap_or(0);
        return [v, 0, 0, 255];
    }
    if *path == "red" {
        return [255, 0, 0, 255];
    }
    theme
        .get(&resolve_path(path, spacetype))
        .unwrap_or(ERROR_COLOR)
}

impl Resources {
    fn color(&self, colorid_name: &str) -> [u8; 4] {
        get_color_ptr(
            self.themes.first(),
            self.state,
            self.state.spacetype,
            colorid_name,
            false,
        )
    }
    fn color_type(&self, colorid_name: &str, spacetype: i32) -> [u8; 4] {
        get_color_ptr(self.themes.first(), self.state, spacetype, colorid_name, false)
    }
}

fn clamp255(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}
fn shade(col: [u8; 4], offset: i32) -> [u8; 4] {
    [
        clamp255(col[0] as i32 + offset),
        clamp255(col[1] as i32 + offset),
        clamp255(col[2] as i32 + offset),
        col[3],
    ]
}
fn to_float(col: [u8; 4]) -> [f32; 4] {
    [
        col[0] as f32 / 255.0,
        col[1] as f32 / 255.0,
        col[2] as f32 / 255.0,
        col[3] as f32 / 255.0,
    ]
}

pub fn get_color_shade_alpha_4ubv(
    res: &Resources,
    colorid: &str,
    coloffset: i32,
    alphaoffset: i32,
) -> [u8; 4] {
    let cp = res.color(colorid);
    let mut col = shade(cp, coloffset);
    col[3] = clamp255(cp[3] as i32 + alphaoffset);
    col
}

/// `color_blend_3ubv_3ubv`: blend `col` toward `col_state` by fac.
pub fn color_blend_3ubv_3ubv(col: &mut [u8; 3], col_state: [u8; 3], fac: f32) {
    let fac = fac.clamp(0.0, 1.0);
    for i in 0..3 {
        col[i] = clamp255(((1.0 - fac) * col[i] as f32 + fac * col_state[i] as f32).floor() as i32);
    }
}

pub fn get_color_blend_3ubv(res: &Resources, id1: &str, id2: &str, fac: f32) -> [u8; 3] {
    let c1 = res.color(id1);
    let c2 = res.color(id2);
    let mut col = [c1[0], c1[1], c1[2]];
    color_blend_3ubv_3ubv(&mut col, [c2[0], c2[1], c2[2]], fac);
    col
}
pub fn get_color_blend_3f(res: &Resources, id1: &str, id2: &str, fac: f32) -> [f32; 3] {
    let c = get_color_blend_4f(res, id1, id2, fac);
    [c[0], c[1], c[2]]
}
pub fn get_color_blend_4f(res: &Resources, id1: &str, id2: &str, fac: f32) -> [f32; 4] {
    let fac = fac.clamp(0.0, 1.0);
    let c1 = to_float(res.color(id1));
    let c2 = to_float(res.color(id2));
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = ((1.0 - fac) * c1[i] + fac * c2[i]).clamp(0.0, 1.0);
    }
    out
}

/// Scalar theme values are stored in the first byte upstream.
pub fn get_value_f(res: &Resources, colorid: &str) -> f32 {
    res.color(colorid)[0] as f32 / 255.0
}
pub fn get_value(res: &Resources, colorid: &str) -> i32 {
    res.color(colorid)[0] as i32
}
pub fn get_value_type_f(res: &Resources, colorid: &str, spacetype: i32) -> f32 {
    res.color_type(colorid, spacetype)[0] as f32 / 255.0
}
pub fn get_value_type(res: &Resources, colorid: &str, spacetype: i32) -> i32 {
    res.color_type(colorid, spacetype)[0] as i32
}

pub fn get_color_3fv(res: &Resources, colorid: &str) -> [f32; 3] {
    let c = to_float(res.color(colorid));
    [c[0], c[1], c[2]]
}
pub fn get_color_4fv(res: &Resources, colorid: &str) -> [f32; 4] {
    to_float(res.color(colorid))
}
pub fn get_color_type_4fv(res: &Resources, colorid: &str, spacetype: i32) -> [f32; 4] {
    to_float(res.color_type(colorid, spacetype))
}
pub fn get_color_shade_3fv(res: &Resources, colorid: &str, offset: i32) -> [f32; 3] {
    let c = to_float(shade(res.color(colorid), offset));
    [c[0], c[1], c[2]]
}
pub fn get_color_shade_3ubv(res: &Resources, colorid: &str, offset: i32) -> [u8; 3] {
    let c = shade(res.color(colorid), offset);
    [c[0], c[1], c[2]]
}
pub fn get_color_blend_shade_3ubv(
    res: &Resources,
    id1: &str,
    id2: &str,
    fac: f32,
    offset: i32,
) -> [u8; 3] {
    let c1 = res.color(id1);
    let c2 = res.color(id2);
    get_color_blend_shade_3ubv_raw([c1[0], c1[1], c1[2]], [c2[0], c2[1], c2[2]], fac, offset)
}
pub fn get_color_shade_4ubv(res: &Resources, colorid: &str, offset: i32) -> [u8; 4] {
    shade(res.color(colorid), offset)
}
pub fn get_color_shade_alpha_4fv(
    res: &Resources,
    colorid: &str,
    coloffset: i32,
    alphaoffset: i32,
) -> [f32; 4] {
    to_float(get_color_shade_alpha_4ubv(res, colorid, coloffset, alphaoffset))
}
pub fn get_color_blend_shade_3fv(
    res: &Resources,
    id1: &str,
    id2: &str,
    fac: f32,
    offset: i32,
) -> [f32; 3] {
    let c = get_color_blend_shade_3ubv(res, id1, id2, fac, offset);
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}
pub fn get_color_blend_shade_4fv(
    res: &Resources,
    id1: &str,
    id2: &str,
    fac: f32,
    offset: i32,
) -> [f32; 4] {
    let c = get_color_blend_shade_3fv(res, id1, id2, fac, offset);
    [c[0], c[1], c[2], 1.0]
}
pub fn get_color_3ubv(res: &Resources, colorid: &str) -> [u8; 3] {
    let c = res.color(colorid);
    [c[0], c[1], c[2]]
}
pub fn get_color_shade_4fv(res: &Resources, colorid: &str, offset: i32) -> [f32; 4] {
    to_float(shade(res.color(colorid), offset))
}
pub fn get_color_4ubv(res: &Resources, colorid: &str) -> [u8; 4] {
    res.color(colorid)
}
pub fn get_color_type_3fv(res: &Resources, colorid: &str, spacetype: i32) -> [f32; 3] {
    let c = to_float(res.color_type(colorid, spacetype));
    [c[0], c[1], c[2]]
}
pub fn get_color_type_3ubv(res: &Resources, colorid: &str, spacetype: i32) -> [u8; 3] {
    let c = res.color_type(colorid, spacetype);
    [c[0], c[1], c[2]]
}
pub fn get_color_type_4ubv(res: &Resources, colorid: &str, spacetype: i32) -> [u8; 4] {
    res.color_type(colorid, spacetype)
}

/// `get_icon_color_4ubv`: colored icons only in outliner window,
/// properties nav-bar and file window; fund icon always colored.
pub fn get_icon_color_4ubv(res: &Resources, colorid: &str) -> Option<[u8; 4]> {
    if colorid.is_empty() || colorid == "TH_UNDEFINED" {
        return None;
    }
    let allowed = colorid == "TH_ICON_FUND"
        || (res.state.spacetype == space::OUTLINER && res.state.regionid == region::WINDOW)
        || (res.state.spacetype == space::PROPERTIES && res.state.regionid == region::NAV_BAR)
        || (res.state.spacetype == space::FILE && res.state.regionid == region::WINDOW);
    if !allowed {
        return None;
    }
    Some(res.color(colorid))
}

pub fn get_color_blend_alpha_4fv(
    cp1: [f32; 4],
    cp2: [f32; 4],
    fac: f32,
    alphaoffset: f32,
) -> [f32; 4] {
    let fac = fac.clamp(0.0, 1.0);
    let mut out = [0.0; 4];
    for i in 0..3 {
        out[i] = ((1.0 - fac) * cp1[i] + fac * cp2[i]).clamp(0.0, 1.0);
    }
    out[3] = ((1.0 - fac) * cp1[3] + fac * cp2[3] + alphaoffset).clamp(0.0, 1.0);
    out
}

pub fn get_color_shade_3ubv_raw(cp: [u8; 3], offset: i32) -> [u8; 3] {
    [
        clamp255(cp[0] as i32 + offset),
        clamp255(cp[1] as i32 + offset),
        clamp255(cp[2] as i32 + offset),
    ]
}
pub fn get_color_blend_shade_3ubv_raw(
    cp1: [u8; 3],
    cp2: [u8; 3],
    fac: f32,
    offset: i32,
) -> [u8; 3] {
    let fac = fac.clamp(0.0, 1.0);
    let mut out = [0u8; 3];
    for i in 0..3 {
        out[i] = clamp255(
            offset + ((1.0 - fac) * cp1[i] as f32 + fac * cp2[i] as f32).floor() as i32,
        );
    }
    out
}

/// `frame_buffer_clear` color (GPU clear itself omitted).
pub fn frame_buffer_clear_color(res: &Resources, colorid: &str) -> [f32; 4] {
    let c = get_color_3fv(res, colorid);
    [c[0], c[1], c[2], 1.0]
}

pub fn get_menu_shadow_width(res: &Resources) -> i32 {
    let scale = if res.ui_scale == 0.0 { 1.0 } else { res.ui_scale };
    theme_get(res).map(|t| (t.menu_shadow_width as f32 * scale) as i32).unwrap_or(0)
}

/// `make_axis_color`: blend toward the axis theme color, shade -10.
pub fn make_axis_color(res: &Resources, col: [u8; 3], axis: char) -> Option<[u8; 3]> {
    let id = match axis {
        'X' => "TH_AXIS_X",
        'Y' => "TH_AXIS_Y",
        'Z' => "TH_AXIS_Z",
        _ => return None,
    };
    let axis_col = get_color_3ubv(res, id);
    Some(get_color_blend_shade_3ubv_raw(col, axis_col, 0.5, -10))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Resources {
        let mut theme = BTheme {
            name: "Blender Dark".into(),
            menu_shadow_width: 9,
            ..Default::default()
        };
        theme.set("space_view3d.back", [10, 20, 30, 128]);
        theme.set("tui.panel_text", [200, 200, 200, 255]);
        theme.set("tui.wcol_state.error", [255, 0, 0, 255]);
        theme.set("tui.xaxis", [255, 0, 0, 255]);
        Resources {
            themes: vec![theme],
            ui_scale: 1.0,
            ..Default::default()
        }
    }
    #[test]
    fn table_complete() {
        assert_eq!(COLOR_TABLE.len(), 275);
        assert!(color_id("TH_BACK").is_some());
        assert_eq!(color_name(color_id("TH_TEXT").unwrap()), Some("TH_TEXT"));
    }
    #[test]
    fn back_alpha_forced_when_not_overlap() {
        let res = sample();
        assert_eq!(get_color_4ubv(&res, "TH_BACK"), [10, 20, 30, 255]);
        let col = get_color_ptr(
            res.themes.first(),
            res.state,
            space::VIEW3D,
            "TH_BACK",
            true,
        );
        assert_eq!(col[3], 128);
    }
    #[test]
    fn unknown_is_magenta() {
        let res = sample();
        assert_eq!(get_color_4ubv(&res, "TH_NOPE"), ERROR_COLOR);
        assert_eq!(get_color_4ubv(&res, "TH_WHITE"), WHITE);
    }
    #[test]
    fn shade_and_blend_clamp() {
        assert_eq!(get_color_shade_3ubv_raw([250, 5, 128], 20), [255, 25, 148]);
        assert_eq!(
            get_color_blend_shade_3ubv_raw([0, 0, 0], [100, 100, 100], 0.5, -10),
            [40, 40, 40]
        );
        let mut col = [0, 0, 0];
        color_blend_3ubv_3ubv(&mut col, [200, 100, 50], 0.5);
        assert_eq!(col, [100, 50, 25]);
    }
    #[test]
    fn theme_set_modes() {
        let mut res = sample();
        theme_set(&mut res, 0, region::HEADER);
        assert_eq!(res.state.spacetype, space::PROPERTIES);
        theme_set(&mut res, 0, 0);
        assert_eq!(res.state, ThemeState::default());
        let stored = theme_store(&res);
        theme_set(&mut res, space::FILE, region::WINDOW);
        theme_restore(&mut res, stored);
        assert_eq!(res.state, stored);
    }
    #[test]
    fn icon_color_gating() {
        let mut res = sample();
        assert!(get_icon_color_4ubv(&res, "TH_TEXT").is_none());
        assert!(get_icon_color_4ubv(&res, "TH_ICON_FUND").is_some());
        theme_set(&mut res, space::OUTLINER, region::WINDOW);
        assert!(get_icon_color_4ubv(&res, "TH_TEXT").is_some());
    }
}
