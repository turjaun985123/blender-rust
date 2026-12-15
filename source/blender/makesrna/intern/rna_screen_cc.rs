//! Port of `source/blender/makesrna/intern/rna_screen.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_screen.cc";
pub const ORIGINAL_LINES: usize = 922;
pub const STATUS: &str = "written-partial: window/context area-type switching, ED/Wm notifiers and depsgraph tagging recorded as events; statusbar string and View2D transforms modelled locally; space subtype enum extension needs registered SpaceTypes";

/// One RNA enum entry: value, identifier, icon name, label, description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
    FloatArray,
    IntArray,
}

/// RNA struct definition as registered by the upstream `rna_def_*` code.
/// Owners written as `<helper>` are property groups a helper registers on
/// several structs; see the expansion notes in this file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub options: &'static str,
}

/// RNA property (or function parameter) definition with its metadata.
/// `options` carries the remaining builder flags verbatim
/// (editable/animatable/required/no_deg_update/...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub array_len: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: &'static str,
    pub precision: &'static str,
    pub default: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub options: &'static str,
}

/// RNA function definition with its parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static str,
    pub params: &'static [PropertyDef],
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn find_property(owner: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.identifier == identifier)
}

pub fn properties_of(owner: &str) -> Vec<&'static PropertyDef> {
    PROPERTIES.iter().filter(|p| p.owner == owner).collect()
}

pub fn enum_by_identifier(items: &'static [EnumItem], identifier: &str) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &'static [EnumItem], value: i64) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty())
}

/// Clamp a numeric value to a property's hard range, if it has one.
pub fn clamp_to_range(prop: &PropertyDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Enum items from `rna_enum_region_type_items_data`.
pub const RNA_ENUM_REGION_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "WINDOW", icon: "0", name: "Window", description: "" },
    EnumItem { value: 1, identifier: "HEADER", icon: "0", name: "Header", description: "" },
    EnumItem { value: 2, identifier: "CHANNELS", icon: "0", name: "Channels", description: "" },
    EnumItem { value: 3, identifier: "TEMPORARY", icon: "0", name: "Temporary", description: "" },
    EnumItem { value: 4, identifier: "UI", icon: "0", name: "Sidebar", description: "" },
    EnumItem { value: 5, identifier: "TOOLS", icon: "0", name: "Tools", description: "" },
    EnumItem { value: 6, identifier: "TOOL_PROPS", icon: "0", name: "Tool Properties", description: "" },
    EnumItem { value: 14, identifier: "ASSET_SHELF", icon: "0", name: "Asset Shelf", description: "" },
    EnumItem { value: 15, identifier: "ASSET_SHELF_HEADER", icon: "0", name: "Asset Shelf Header", description: "" },
    EnumItem { value: 7, identifier: "PREVIEW", icon: "0", name: "Preview", description: "" },
    EnumItem { value: 8, identifier: "HUD", icon: "0", name: "Floating Region", description: "" },
    EnumItem { value: 9, identifier: "NAVIGATION_BAR", icon: "0", name: "Navigation Bar", description: "" },
    EnumItem { value: 10, identifier: "EXECUTE", icon: "0", name: "Execute Buttons", description: "" },
    EnumItem { value: 11, identifier: "FOOTER", icon: "0", name: "Footer", description: "" },
    EnumItem { value: 12, identifier: "TOOL_HEADER", icon: "0", name: "Tool Header", description: "" },
    EnumItem { value: 13, identifier: "XR", icon: "0", name: "XR", description: "" },
    EnumItem { value: 16, identifier: "SCRUBBING", icon: "0", name: "Scrubbing", description: "" },
];

/// Enum items from `rna_enum_region_panel_category_items_data`.
pub const RNA_ENUM_REGION_PANEL_CATEGORY_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: -1, identifier: "UNSUPPORTED", icon: "0", name: "Not Supported", description: "This region does not support panel categories" },
];

/// Enum items from `alignment_types`.
pub const ALIGNMENT_TYPES: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Don't use any fixed alignment, fill available space" },
    EnumItem { value: 1, identifier: "TOP", icon: "0", name: "Top", description: "" },
    EnumItem { value: 2, identifier: "BOTTOM", icon: "0", name: "Bottom", description: "" },
    EnumItem { value: 3, identifier: "LEFT", icon: "0", name: "Left", description: "" },
    EnumItem { value: 4, identifier: "RIGHT", icon: "0", name: "Right", description: "" },
    EnumItem { value: 5, identifier: "HORIZONTAL_SPLIT", icon: "0", name: "Horizontal Split", description: "" },
    EnumItem { value: 6, identifier: "VERTICAL_SPLIT", icon: "0", name: "Vertical Split", description: "" },
    EnumItem { value: 7, identifier: "FLOAT", icon: "0", name: "Float", description: "Region floats on screen, does not use any fixed alignment" },
    EnumItem { value: 8, identifier: "QUAD_SPLIT", icon: "0", name: "Quad Split", description: "Region is split horizontally and vertically" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "AreaSpaces", base: "", label: "Area Spaces", description: "Collection of spaces", sdna: "\"ScrArea\"", options: "" },
    StructDef { name: "Area", base: "", label: "Area", description: "Area in a subdivided screen, containing an editor", sdna: "\"ScrArea\"", options: "path_func(\"BKE_screen_path_to_area\")" },
    StructDef { name: "View2D", base: "", label: "View2D", description: "Scroll and zoom for a 2D region", sdna: "\"View2D\"", options: "" },
    StructDef { name: "Region", base: "", label: "Region", description: "Region in a subdivided screen area", sdna: "\"ARegion\"", options: "" },
    StructDef { name: "Screen", base: "ID", label: "Screen", description: "Screen data-block, defining the layout of areas in a window", sdna: "\"bScreen\"", options: "icon(ICON_WORKSPACE)" },
];

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { owner: "AreaSpaces", identifier: "active", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Active Space", description: "Space currently being displayed in this area", sdna: "\"spacedata.first_\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Space", options: "" },
    PropertyDef { owner: "Area", identifier: "spaces", kind: PropKind::Collection, subtype: "", array_len: "", label: "Spaces", description: "Spaces contained in this area, the first being the active space (NOTE: Useful for example to restore a previously used 3D view space in a certain area to get the old view orientation)", sdna: "\"spacedata\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Space", options: "" },
    PropertyDef { owner: "Area", identifier: "regions", kind: PropKind::Collection, subtype: "", array_len: "", label: "Regions", description: "Regions this area is subdivided in", sdna: "\"regionbase\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Region", options: "" },
    PropertyDef { owner: "Area", identifier: "show_menus", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Menus", description: "Show menus in the header", sdna: "\"flag\", HEADER_NO_PULLDOWN", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", HEADER_NO_PULLDOWN)" },
    PropertyDef { owner: "Area", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Editor Type", description: "Current editor type for this area", sdna: "\"spacetype\"", range: None, soft_range: None, step: "", precision: "", default: "SPACE_VIEW3D", update: "\"rna_Area_type_update\"", funcs: "\"rna_Area_type_get\", \"rna_Area_type_set\"", items: "rna_enum_space_type_items", struct_type: "", options: "context_update(); animatable(false)" },
    PropertyDef { owner: "Area", identifier: "ui_type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Editor Type", description: "Current editor type for this area", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "SPACE_VIEW3D << 16", update: "\"rna_Area_ui_type_update\"", funcs: "\"rna_Area_ui_type_get\", \"rna_Area_ui_type_set\", \"rna_Area_ui_type_itemf\"", items: "rna_enum_dummy_NULL_items", struct_type: "", options: "context_update(); animatable(false)" },
    PropertyDef { owner: "Area", identifier: "x", kind: PropKind::Int, subtype: "", array_len: "", label: "X Position", description: "The window relative vertical location of the area", sdna: "\"totrct.xmin\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Area", identifier: "y", kind: PropKind::Int, subtype: "", array_len: "", label: "Y Position", description: "The window relative horizontal location of the area", sdna: "\"totrct.ymin\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Area", identifier: "width", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Width", description: "Area width", sdna: "\"winx\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Area", identifier: "height", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Height", description: "Area height", sdna: "\"winy\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Region Type", description: "Type of this region", sdna: "\"regiontype\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "rna_enum_region_type_items", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "x", kind: PropKind::Int, subtype: "", array_len: "", label: "X Position", description: "The window relative vertical location of the region", sdna: "\"winrct.xmin\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "y", kind: PropKind::Int, subtype: "", array_len: "", label: "Y Position", description: "The window relative horizontal location of the region", sdna: "\"winrct.ymin\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "width", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Width", description: "Region width", sdna: "\"winx\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "height", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Height", description: "Region height", sdna: "\"winy\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "view2d", kind: PropKind::Pointer, subtype: "", array_len: "", label: "View2D", description: "2D view of the region", sdna: "\"v2d\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false); never_null()" },
    PropertyDef { owner: "Region", identifier: "alignment", kind: PropKind::Enum, subtype: "", array_len: "", label: "Alignment", description: "Alignment of the region within the area", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Region_alignment_get\"", items: "alignment_types", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "data", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Region Data", description: "Region specific data (the type depends on the region type)", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Region_data_get\"", items: "", struct_type: "AnyType", options: "editable(false)" },
    PropertyDef { owner: "Region", identifier: "active_panel_category", kind: PropKind::Enum, subtype: "", array_len: "", label: "Active Panel Category", description: "The current active panel category, may be Null if the region does not support this feature (NOTE: these categories are generated at runtime, so list may be empty at initialization, before any drawing took place)", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Region_active_panel_category_get\", \"rna_Region_active_panel_category_set\", \"rna_Region_active_panel_category_itemf\"", items: "rna_enum_region_panel_category_items", struct_type: "", options: "editable_func(\"rna_Region_active_panel_category_editable_get\")" },
    PropertyDef { owner: "Region", identifier: "search_filter", kind: PropKind::String, subtype: "", array_len: "", label: "Display Filter", description: "Live search filtering string", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_Region_search_filter_update\"", funcs: "\"rna_Region_search_filter_get\", \"rna_Region_search_filter_length\", \"rna_Region_search_filter_set\"", items: "", struct_type: "", options: "editable_func(\"rna_Region_search_filter_editable\"); textedit_update()" },
    PropertyDef { owner: "Screen", identifier: "areas", kind: PropKind::Collection, subtype: "", array_len: "", label: "Areas", description: "Areas the screen is subdivided into", sdna: "\"areabase\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Area", options: "" },
    PropertyDef { owner: "Screen", identifier: "is_animation_playing", kind: PropKind::Bool, subtype: "", array_len: "", label: "Animation Playing", description: "Animation playback is active", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Screen_is_animation_playing_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Screen", identifier: "is_scrubbing", kind: PropKind::Bool, subtype: "", array_len: "", label: "User is Scrubbing", description: "True when the user is scrubbing through time", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Screen_is_scrubbing_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Screen", identifier: "is_temporary", kind: PropKind::Bool, subtype: "", array_len: "", label: "Temporary", description: "", sdna: "\"temp\", 1", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Screen", identifier: "show_fullscreen", kind: PropKind::Bool, subtype: "", array_len: "", label: "Maximize", description: "An area is maximized, filling this screen", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Screen_fullscreen_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Screen", identifier: "show_statusbar", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Status Bar", description: "Show status bar", sdna: "\"flag\", SCREEN_COLLAPSE_STATUSBAR", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_Screen_bar_update\"", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", SCREEN_COLLAPSE_STATUSBAR)" },
    PropertyDef { owner: "Screen", identifier: "use_play_top_left_3d_editor", kind: PropKind::Bool, subtype: "", array_len: "", label: "Top-Left 3D Editor", description: "", sdna: "\"redraws_flag\", TIME_REGION", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_3d_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "All 3D Viewports", description: "", sdna: "\"redraws_flag\", TIME_ALL_3D_WIN", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_follow", kind: PropKind::Bool, subtype: "", array_len: "", label: "Follow", description: "Follow current frame in editors", sdna: "\"redraws_flag\", TIME_FOLLOW", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_animation_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Animation Editors", description: "", sdna: "\"redraws_flag\", TIME_ALL_ANIM_WIN", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_properties_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Property Editors", description: "", sdna: "\"redraws_flag\", TIME_ALL_BUTS_WIN", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_image_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Image Editors", description: "", sdna: "\"redraws_flag\", TIME_ALL_IMAGE_WIN", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_sequence_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Sequencer Editors", description: "", sdna: "\"redraws_flag\", TIME_SEQ", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_node_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Node Editors", description: "", sdna: "\"redraws_flag\", TIME_NODES", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_clip_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Clip Editors", description: "", sdna: "\"redraws_flag\", TIME_CLIPS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Screen", identifier: "use_play_spreadsheet_editors", kind: PropKind::Bool, subtype: "", array_len: "", label: "Spreadsheet Editors", description: "", sdna: "\"redraws_flag\", TIME_SPREADSHEETS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_TIME, \"rna_Screen_redraw_update\"", funcs: "", items: "", struct_type: "", options: "" },
];

const PARAMS_1: &[PropertyDef] = &[
    PropertyDef { owner: "Area::header_text_set", identifier: "text", kind: PropKind::String, subtype: "", array_len: "", label: "Text", description: "New string for the header, None clears the text", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required(); never_null(false)" },
];
const PARAMS_2: &[PropertyDef] = &[
    PropertyDef { owner: "View2D::region_to_view", identifier: "x", kind: PropKind::Float, subtype: "", array_len: "", label: "x", description: "Region x coordinate", sdna: "", range: Some((-3.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "1", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "View2D::region_to_view", identifier: "y", kind: PropKind::Float, subtype: "", array_len: "", label: "y", description: "Region y coordinate", sdna: "", range: Some((-3.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "1", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "View2D::region_to_view", identifier: "result", kind: PropKind::FloatArray, subtype: "", array_len: "2", label: "Result", description: "View coordinates", sdna: "", range: Some((-3.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "1", precision: "", default: "view_default", update: "", funcs: "", items: "", struct_type: "", options: "function_output()" },
];
const PARAMS_3: &[PropertyDef] = &[
    PropertyDef { owner: "View2D::view_to_region", identifier: "x", kind: PropKind::Float, subtype: "", array_len: "", label: "x", description: "2D View x coordinate", sdna: "", range: Some((-3.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "1", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "View2D::view_to_region", identifier: "y", kind: PropKind::Float, subtype: "", array_len: "", label: "y", description: "2D View y coordinate", sdna: "", range: Some((-3.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "1", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "View2D::view_to_region", identifier: "clip", kind: PropKind::Bool, subtype: "", array_len: "", label: "Clip", description: "Clip coordinates to the visible region", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "true", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "View2D::view_to_region", identifier: "result", kind: PropKind::IntArray, subtype: "", array_len: "2", label: "Result", description: "Region coordinates", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "", precision: "", default: "region_default", update: "", funcs: "", items: "", struct_type: "", options: "function_output()" },
];
const PARAMS_6: &[PropertyDef] = &[
    PropertyDef { owner: "Region::active_item_index_get", identifier: "listtype_name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Identifier of the list type, the listtype_name of template_list", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Region::active_item_index_get", identifier: "list_id", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Identifier of the list, the list_id of template_list", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Region::active_item_index_get", identifier: "index", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "Index of the active item in the order of the data the list displays, the first item when none is stored. Callers must check the index is within the range of the data", sdna: "", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "function_return()" },
];
const PARAMS_7: &[PropertyDef] = &[
    PropertyDef { owner: "Region::active_item_index_set", identifier: "listtype_name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Identifier of the list type, see active_item_index_get", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Region::active_item_index_set", identifier: "list_id", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Identifier of the list, see active_item_index_get", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Region::active_item_index_set", identifier: "index", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "Index of the active item in the order of the data the list displays", sdna: "", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
];
const PARAMS_8: &[PropertyDef] = &[
    PropertyDef { owner: "Screen::statusbar_info", identifier: "statusbar_info", kind: PropKind::String, subtype: "", array_len: "", label: "Status Bar Info", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "function_return()" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "Area", identifier: "tag_redraw", callback: "ED_area_tag_redraw", description: "", options: "", params: &[] },
    FunctionDef { owner: "Area", identifier: "header_text_set", callback: "ED_area_status_text", description: "Set the header status text", options: "", params: PARAMS_1 },
    FunctionDef { owner: "View2D", identifier: "region_to_view", callback: "rna_View2D_region_to_view", description: "Transform region coordinates to 2D view", options: "", params: PARAMS_2 },
    FunctionDef { owner: "View2D", identifier: "view_to_region", callback: "rna_View2D_view_to_region", description: "Transform 2D view coordinates to region", options: "", params: PARAMS_3 },
    FunctionDef { owner: "Region", identifier: "tag_redraw", callback: "ED_region_tag_redraw", description: "", options: "", params: &[] },
    FunctionDef { owner: "Region", identifier: "tag_refresh_ui", callback: "rna_Region_tag_refresh_ui", description: "", options: "use_reports()", params: &[] },
    FunctionDef { owner: "Region", identifier: "active_item_index_get", callback: "rna_Region_active_item_index_get", description: "Get the active item of a list drawn in this region, for lists that store their active item in the region instead of the data they display (template_list without an active property). Lists drawn in a popup store their active item in the region the popup was opened from", options: "", params: PARAMS_6 },
    FunctionDef { owner: "Region", identifier: "active_item_index_set", callback: "rna_Region_active_item_index_set", description: "Set the active item of a list drawn in this region, see active_item_index_get", options: "use_context()", params: PARAMS_7 },
    FunctionDef { owner: "Screen", identifier: "statusbar_info", callback: "rna_Screen_statusbar_info_get", description: "", options: "use_main(); use_context()", params: PARAMS_8 },
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Update callbacks that need a window/context/depsgraph record their intent
// in `events` instead of calling into those systems (named in STATUS).
// ---------------------------------------------------------------------------

pub const SPACE_EMPTY: i32 = 0;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_NODE: i32 = 16;
pub const SPACE_TOPBAR: i32 = 21;
pub const SPACE_STATUSBAR: i32 = 22;
pub const SCREENMAXIMIZED: i32 = 1;
pub const SCREENFULL: i32 = 2;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_TEMPORARY: i32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenEvent {
    BarUpdate,
    RedrawTimerUpdate { redraws_flag: i32 },
    AreaTypeChanged { new_type: i32 },
    AreaTagRedraw,
    AreaTagRefresh,
    VisibleGeometryTag,
    NodeContextSync,
    NodeGizmoNotifier,
    RegionTagRefreshUi,
    RegionTagRedraw,
    PopupTagRefreshUi,
    SearchFilterUpdate,
}

#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub state: i32,
    pub scrubbing: bool,
    pub do_draw: bool,
    pub do_refresh: bool,
    pub redraws_flag: i32,
    pub events: Vec<ScreenEvent>,
}

impl Screen {
    /// `rna_Screen_bar_update`.
    pub fn bar_update(&mut self) {
        self.do_draw = true;
        self.do_refresh = true;
        self.events.push(ScreenEvent::BarUpdate);
    }
    /// `rna_Screen_redraw_update`.
    pub fn redraw_update(&mut self) {
        self.events.push(ScreenEvent::RedrawTimerUpdate { redraws_flag: self.redraws_flag });
    }
    /// `rna_Screen_fullscreen_get`.
    pub fn is_fullscreen(&self) -> bool {
        self.state == SCREENMAXIMIZED || self.state == SCREENFULL
    }
    /// `rna_Screen_is_scrubbing_get`.
    pub fn is_scrubbing(&self) -> bool {
        self.scrubbing
    }
}

/// `rna_Screen_is_animation_playing_get`: no window manager means false.
pub fn is_animation_playing(window_manager_present: bool, playing: bool) -> bool {
    window_manager_present && playing
}

#[derive(Debug, Clone)]
pub struct Area {
    pub spacetype: i32,
    pub butspacetype: i32,
    pub butspacetype_subtype: i32,
    /// Whether the (resolved) space type offers subtypes, and its current one.
    pub has_subtypes: bool,
    pub current_subtype: i32,
    pub events: Vec<ScreenEvent>,
}

impl Default for Area {
    fn default() -> Self {
        Self { spacetype: SPACE_VIEW3D, butspacetype: SPACE_EMPTY, butspacetype_subtype: 0,
               has_subtypes: false, current_subtype: 0, events: Vec::new() }
    }
}

impl Area {
    /// `rna_Area_type_get`: pending type wins while a switch is in flight.
    pub fn area_type(&self) -> i32 {
        if self.butspacetype == SPACE_EMPTY { self.spacetype } else { self.butspacetype }
    }
    /// `rna_Area_type_set`: global bars and empty areas are refused.
    pub fn set_area_type(&mut self, value: i32) {
        if value == SPACE_TOPBAR || value == SPACE_STATUSBAR {
            return;
        }
        if value == SPACE_EMPTY || self.spacetype == SPACE_EMPTY {
            return;
        }
        self.butspacetype = value;
    }
    /// `rna_Area_type_update` (context/window plumbing recorded as events).
    pub fn area_type_update(&mut self) {
        if self.butspacetype == SPACE_EMPTY {
            return;
        }
        self.spacetype = self.butspacetype;
        self.butspacetype = SPACE_EMPTY;
        self.events.push(ScreenEvent::AreaTypeChanged { new_type: self.spacetype });
        self.events.push(ScreenEvent::AreaTagRedraw);
        if self.spacetype == SPACE_VIEW3D {
            self.events.push(ScreenEvent::VisibleGeometryTag);
        } else if self.spacetype == SPACE_NODE {
            self.events.push(ScreenEvent::NodeContextSync);
        }
        self.events.push(ScreenEvent::NodeGizmoNotifier);
    }
    /// `rna_Area_ui_type_get`: space type in the high half, subtype low.
    pub fn ui_type(&self) -> i32 {
        if self.spacetype == SPACE_EMPTY {
            return SPACE_EMPTY;
        }
        let changing = self.butspacetype != SPACE_EMPTY;
        let mut value = self.area_type() << 16;
        if self.has_subtypes {
            value |= if changing { self.butspacetype_subtype } else { self.current_subtype };
        }
        value
    }
    /// `rna_Area_ui_type_set`.
    pub fn set_ui_type(&mut self, value: i32) {
        let space_type = value >> 16;
        if space_type == SPACE_EMPTY || self.spacetype == SPACE_EMPTY {
            return;
        }
        self.set_area_type(space_type);
        if self.has_subtypes {
            self.butspacetype_subtype = value & 0xffff;
        }
    }
    /// `rna_Area_ui_type_update`.
    pub fn ui_type_update(&mut self) {
        self.area_type_update();
        self.events.push(ScreenEvent::AreaTagRefresh);
    }
}

/// One entry feeding `rna_Area_ui_type_itemf`.
#[derive(Debug, Clone)]
pub struct SpaceTypeEntry {
    pub value: i32,
    pub identifier: &'static str,
    /// Subtype items contributed by this space type, if any.
    pub subtypes: Vec<EnumItem>,
}

/// `rna_Area_ui_type_itemf`: skip EMPTY for non-empty areas, drop the global
/// bars, and pack the space type into the high half of every item value.
pub fn area_ui_type_items(area_spacetype: i32, spaces: &[SpaceTypeEntry]) -> Vec<EnumItem> {
    let mut out = Vec::new();
    for (index, space) in spaces.iter().enumerate() {
        if index == 0 && area_spacetype != SPACE_EMPTY {
            continue; // first entry is SPACE_EMPTY
        }
        if space.value == SPACE_TOPBAR || space.value == SPACE_STATUSBAR {
            continue;
        }
        if space.subtypes.is_empty() {
            out.push(EnumItem { value: (space.value as i64) << 16, identifier: space.identifier,
                                icon: "", name: space.identifier, description: "" });
        } else {
            for sub in &space.subtypes {
                let mut item = *sub;
                item.value |= (space.value as i64) << 16;
                out.push(item);
            }
        }
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct Region {
    pub regiontype: i32,
    pub alignment: i32,
    pub has_region_data: bool,
    pub is_view3d_window: bool,
    pub panel_categories: Vec<String>,
    pub active_panel_category: usize,
    pub search_filter: String,
    pub search_filter_visible: bool,
    pub active_items: Vec<(String, i32)>,
    pub events: Vec<ScreenEvent>,
}

impl Region {
    /// `rna_Region_alignment_get`: enum part is the low four bits.
    pub fn alignment(&self) -> i32 {
        self.alignment & ((1 << 4) - 1)
    }
    /// `rna_Region_data_get`: only a 3D-view window region exposes data.
    pub fn data_kind(&self) -> Option<&'static str> {
        if self.has_region_data && self.regiontype == RGN_TYPE_WINDOW && self.is_view3d_window {
            Some("RegionView3D")
        } else {
            None
        }
    }
    pub fn has_panel_categories(&self) -> bool {
        !self.panel_categories.is_empty()
    }
    /// Editable callback: `Err(info)` mirrors a non-editable result + reason.
    pub fn active_panel_category_editable(&self) -> Result<(), &'static str> {
        if self.has_panel_categories() { Ok(()) } else { Err("This region does not support panel categories") }
    }
    pub fn active_panel_category(&self) -> i32 {
        // Index of the active category idname; -1 when unsupported.
        if self.has_panel_categories() { self.active_panel_category as i32 } else { -1 }
    }
    pub fn set_active_panel_category(&mut self, value: i32) {
        if value >= 0 && (value as usize) < self.panel_categories.len() {
            self.active_panel_category = value as usize;
        }
    }
    /// `rna_region_active_panel_category_itemf`.
    pub fn panel_category_items(&self) -> Vec<(i64, String)> {
        if !self.has_panel_categories() {
            return vec![(-1, "UNSUPPORTED".to_string())];
        }
        self.panel_categories.iter().enumerate().map(|(i, c)| (i as i64, c.clone())).collect()
    }
    /// `rna_Region_tag_refresh_ui`.
    pub fn tag_refresh_ui(&mut self) -> Result<(), &'static str> {
        if self.regiontype != RGN_TYPE_TEMPORARY {
            return Err("Only supported for \"TEMPORARY\" type regions (pop-ups)");
        }
        self.events.push(ScreenEvent::RegionTagRefreshUi);
        Ok(())
    }
    fn full_list_id(listtype_name: &str, list_id: &str) -> String {
        format!("{listtype_name}_{list_id}")
    }
    pub fn active_item_index(&self, listtype_name: &str, list_id: &str) -> i32 {
        let key = Self::full_list_id(listtype_name, list_id);
        self.active_items.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(0)
    }
    pub fn set_active_item_index(&mut self, listtype_name: &str, list_id: &str, index: i32, popup_open: bool) {
        let key = Self::full_list_id(listtype_name, list_id);
        if let Some(slot) = self.active_items.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = index;
        } else {
            self.active_items.push((key, index));
        }
        self.events.push(ScreenEvent::RegionTagRedraw);
        if popup_open {
            self.events.push(ScreenEvent::PopupTagRefreshUi);
        }
    }
    pub fn search_filter(&self) -> &str {
        &self.search_filter
    }
    pub fn search_filter_length(&self) -> usize {
        self.search_filter.len()
    }
    pub fn set_search_filter(&mut self, value: Option<&str>) {
        self.search_filter = value.unwrap_or("").to_string();
    }
    pub fn search_filter_editable(&self) -> Result<(), &'static str> {
        if self.search_filter_visible { Ok(()) } else { Err("Only for side-panels") }
    }
    pub fn search_filter_update(&mut self) {
        self.events.push(ScreenEvent::SearchFilterUpdate);
    }
}

/// View2D transform stand-in: region pixels <-> view coordinates.
#[derive(Debug, Clone, Copy)]
pub struct View2D {
    pub cur_min: [f32; 2],
    pub cur_max: [f32; 2],
    pub win_size: [f32; 2],
}

impl View2D {
    pub fn region_to_view(&self, x: f32, y: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        for axis in 0..2 {
            let input = if axis == 0 { x } else { y };
            let span = self.cur_max[axis] - self.cur_min[axis];
            out[axis] = self.cur_min[axis] + span * input / self.win_size[axis].max(1.0);
        }
        out
    }
    pub fn view_to_region(&self, x: f32, y: f32, clip: bool) -> [i32; 2] {
        let mut out = [0; 2];
        for axis in 0..2 {
            let input = if axis == 0 { x } else { y };
            let span = (self.cur_max[axis] - self.cur_min[axis]).max(f32::EPSILON);
            let mut px = (input - self.cur_min[axis]) / span * self.win_size[axis];
            if clip {
                px = px.clamp(0.0, self.win_size[axis]);
            }
            out[axis] = px as i32;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_type_rules() {
        let mut area = Area::default();
        area.set_area_type(SPACE_TOPBAR);
        assert_eq!(area.butspacetype, SPACE_EMPTY);
        area.set_area_type(SPACE_NODE);
        assert_eq!(area.area_type(), SPACE_NODE);
        area.area_type_update();
        assert_eq!(area.spacetype, SPACE_NODE);
        assert_eq!(area.butspacetype, SPACE_EMPTY);
        assert!(area.events.contains(&ScreenEvent::NodeContextSync));
        let mut empty = Area { spacetype: SPACE_EMPTY, ..Area::default() };
        empty.set_area_type(SPACE_VIEW3D);
        assert_eq!(empty.butspacetype, SPACE_EMPTY);
        assert_eq!(empty.ui_type(), SPACE_EMPTY);
    }

    #[test]
    fn ui_type_packing() {
        let mut area = Area { has_subtypes: true, current_subtype: 3, ..Area::default() };
        assert_eq!(area.ui_type(), (SPACE_VIEW3D << 16) | 3);
        area.set_ui_type((SPACE_NODE << 16) | 5);
        assert_eq!(area.butspacetype, SPACE_NODE);
        assert_eq!(area.butspacetype_subtype, 5);
    }

    #[test]
    fn region_logic() {
        let mut region = Region { regiontype: RGN_TYPE_TEMPORARY, alignment: (1 << 5) | 2, ..Region::default() };
        assert_eq!(region.alignment(), 2);
        assert!(region.tag_refresh_ui().is_ok());
        region.regiontype = RGN_TYPE_WINDOW;
        assert!(region.tag_refresh_ui().is_err());
        assert_eq!(region.active_panel_category(), -1);
        region.panel_categories = vec!["Tool".into(), "Item".into()];
        region.set_active_panel_category(1);
        assert_eq!(region.active_panel_category(), 1);
        assert_eq!(region.panel_category_items().len(), 2);
        region.set_active_item_index("UI_UL_list", "id", 4, true);
        assert_eq!(region.active_item_index("UI_UL_list", "id"), 4);
        assert_eq!(region.active_item_index("UI_UL_list", "other"), 0);
    }

    #[test]
    fn metadata_present() {
        assert!(find_struct("Screen").is_some());
        assert!(find_property("Area", "type").is_some());
        assert_eq!(enum_by_identifier(RNA_ENUM_REGION_TYPE_ITEMS_DATA, "WINDOW").unwrap().value, 0);
        assert!(!FUNCTIONS.is_empty());
    }
}
