//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_filebrowser.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_filebrowser.py";
pub const ORIGINAL_LINES: u32 = 1083;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy file/asset-browser params, bookmarks and WindowManager property registration not modelled as host behaviour";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression;
/// `set:<attr>` nodes record assignments to layout state (active, enabled,
/// operator_context, scale, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its declaration expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static str,
}

/// A function or method: signature, ordered call sequence, layout tree,
/// comparisons, assignments, returns, control-flow constructs, nested
/// function names, local imports and every distinct string literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub doc: &'static str,
    pub imports: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested: &'static [&'static str],
    pub strings: &'static [&'static str],
}

/// Registration record for one declared class. The `bl_*` fields are the
/// effective values after in-file base classes are taken into account;
/// `attrs` keeps the class's own assignments as expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_category: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_description: &'static str,
    pub bl_translation_context: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub nested_classes: &'static [&'static str],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Panels and menus are usually addressed by class name, which doubles as
/// the idname when no explicit `bl_idname` is declared.
pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| {
        c.name == idname || (!c.bl_idname.is_empty() && c.bl_idname == idname)
    })
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_base(base: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bases.contains(&base)).collect()
}

pub fn child_panels(parent_id: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent_id).collect()
}

pub fn method_of<'a>(class: &'a ClassDef, name: &str) -> Option<&'a MethodDef> {
    class.methods.iter().find(|m| m.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|m| m.name == name)
}

/// Every operator idname referenced from any layout tree, in source order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for method in CLASSES.iter().flat_map(|c| c.methods.iter()).chain(FUNCTIONS.iter()) {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}

pub fn is_registered(name: &str) -> bool {
    REGISTERED_CLASSES.contains(&name)
}


/// The upper region is left-aligned, or right-aligned after "Flip Regions".
pub fn panel_poll_is_upper_region(alignment: &str) -> bool {
    matches!(alignment, "LEFT" | "RIGHT")
}

/// The options region shows for the asset browser unconditionally, and for
/// the file browser only with an active operator; a collapsed TOOL_PROPS
/// region (width <= 1) hides it either way.
pub fn is_option_region_visible(
    is_asset_browser: bool,
    has_active_operator: bool,
    tool_props_width: Option<i32>,
) -> bool {
    if !is_asset_browser && !has_active_operator {
        return false;
    }
    match tool_props_width {
        Some(width) => width > 1,
        None => true,
    }
}

/// Display string for the asset path dummy property.
pub fn asset_path_str(
    has_asset: bool,
    local_id: bool,
    full_library_path: &str,
) -> &str {
    if !has_asset {
        ""
    } else if local_id {
        "Current File"
    } else {
        full_library_path
    }
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Panel, Menu, UIList", "bpy_extras: asset_utils",
    "bpy.app.translations: contexts as i18n_contexts",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "FILEBROWSER_HT_header", "FILEBROWSER_PT_display", "FILEBROWSER_PT_filter", "FILEBROWSER_UL_dir",
    "FILEBROWSER_MT_bookmarks_context_menu", "FILEBROWSER_PT_bookmarks_favorites",
    "FILEBROWSER_PT_bookmarks_system", "FILEBROWSER_PT_bookmarks_volumes",
    "FILEBROWSER_MT_bookmarks_recents_specials_menu", "FILEBROWSER_PT_bookmarks_recents",
    "FILEBROWSER_PT_advanced_filter", "FILEBROWSER_PT_directory_path", "FILEBROWSER_MT_editor_menus",
    "FILEBROWSER_MT_view", "FILEBROWSER_MT_select", "FILEBROWSER_MT_context_menu", "FILEBROWSER_MT_view_pie",
    "ASSETBROWSER_PT_display", "ASSETBROWSER_PT_filter", "ASSETBROWSER_MT_editor_menus",
    "ASSETBROWSER_MT_view", "ASSETBROWSER_MT_select", "ASSETBROWSER_MT_library", "ASSETBROWSER_MT_catalog",
    "ASSETBROWSER_MT_asset", "ASSETBROWSER_MT_asset_rename", "ASSETBROWSER_PT_import_settings",
    "ASSETBROWSER_MT_metadata_preview_menu", "ASSETBROWSER_PT_metadata", "ASSETBROWSER_PT_metadata_preview",
    "ASSETBROWSER_PT_metadata_tags", "ASSETBROWSER_UL_metadata_tags", "ASSETBROWSER_PT_import",
    "ASSETBROWSER_MT_context_menu",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "FILEBROWSER_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_HT_header", name: "draw_asset_browser_buttons",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.separator_spacer", "layout.popover", "layout.separator_spacer",
                    "layout.prop_with_popover", "layout.row", "sub.prop", "layout.popover", "layout.operator",
                    "is_option_region_visible",
                ],
                layout: &[
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "ASSETBROWSER_PT_import_settings", text: "Import Settings", icon: "", args: "('ASSETBROWSER_PT_import_settings', text='Import Settings')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_with_popover", receiver: "layout <- params", target: "display_type", text: "", icon: "", args: "(params, 'display_type', panel='ASSETBROWSER_PT_display', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:ui_units_x", receiver: "sub", target: "8", text: "", icon: "", args: "8" },
                    LayoutNode { kind: "prop", receiver: "sub <- params", target: "filter_search", text: "", icon: "VIEWZOOM", args: "(params, 'filter_search', text='', icon='VIEWZOOM')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "ASSETBROWSER_PT_filter", text: "", icon: "FILTER", args: "(panel='ASSETBROWSER_PT_filter', text='', icon='FILTER')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.region_toggle", text: "", icon: "PREFERENCES", args: "('screen.region_toggle', text='', icon='PREFERENCES', depress=is_option_region_visible(context, space_data))" },
                ],
                checks: &[
                    ("params.asset_library_reference", "NotIn {'LOCAL', 'ESSENTIALS'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space_data", "context.space_data"),
                    ("params", "space_data.params"), ("sub", "layout.row()"), ("sub.ui_units_x", "8"),
                    ("layout.operator('screen.region_toggle', text='', icon='PREFERENCES', depress=is_option_region_visible(context, space_data)).region_type", "'TOOL_PROPS'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "LOCAL", "ESSENTIALS", "ASSETBROWSER_PT_import_settings", "Import Settings",
                    "display_type", "ASSETBROWSER_PT_display", "", "filter_search", "VIEWZOOM",
                    "ASSETBROWSER_PT_filter", "FILTER", "screen.region_toggle", "PREFERENCES", "TOOL_PROPS",
                ],
            },
            MethodDef {
                owner: "FILEBROWSER_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bpy_extras.asset_utils: SpaceAssetInfo",
                ],
                calls: &[
                    "layout.template_header", "SpaceAssetInfo.is_asset_browser",
                    "ASSETBROWSER_MT_editor_menus.draw_collapsible", "layout.separator",
                    "self.draw_asset_browser_buttons", "FILEBROWSER_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "layout.template_running_jobs",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_running_jobs", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("space_data.active_operator", "Is None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space_data", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "FileBrowserPanel", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FileBrowserPanel", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("space_data.params", "Is None"), ("space_data.type", "Eq 'FILE_BROWSER'"),
                    ("space_data.browse_mode", "Eq 'FILES'"),
                ],
                assignments: &[
                    ("space_data", "context.space_data"),
                ],
                returns: &[
                    "False",
                    "space_data and space_data.type == 'FILE_BROWSER' and (space_data.browse_mode == 'FILES')",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "FILE_BROWSER", "FILES",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_display", bases: &[
            "FileBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Display Settings",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'HEADER'"), ("bl_label", "'Display Settings'"), ("bl_ui_units_x", "10"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.column", "col.prop", "col.prop", "layout.prop",
                    "layout.column().prop", "layout.column", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "display_size", text: "Size", icon: "", args: "(params, 'display_size', text='Size')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Columns', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "show_details_size", text: "Size", icon: "", args: "(params, 'show_details_size', text='Size')" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "show_details_datetime", text: "Date", icon: "", args: "(params, 'show_details_datetime', text='Date')" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "recursion_level", text: "Recursions", icon: "", args: "(params, 'recursion_level', text='Recursions')" },
                    LayoutNode { kind: "prop", receiver: "layout.column() <- params", target: "sort_method", text: "Sort By", icon: "", args: "(params, 'sort_method', text='Sort By', expand=True)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "use_sort_invert", text: "", icon: "", args: "(params, 'use_sort_invert')" },
                ],
                checks: &[
                    ("params.display_type", "Eq 'THUMBNAIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column(heading='Columns', align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "THUMBNAIL", "display_size", "Size", "Columns", "show_details_size",
                    "show_details_datetime", "Date", "recursion_level", "Recursions", "sort_method", "Sort By",
                    "use_sort_invert",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_filter", bases: &[
            "FileBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Filter Settings",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'HEADER'"), ("bl_label", "'Filter Settings'"), ("bl_ui_units_x", "10"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_filter", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.label", "row.prop", "col.label", "col.row", "row.label",
                    "row.prop", "col.row", "row.label", "row.prop", "col.row", "row.label", "row.prop",
                    "col.row", "row.label", "row.prop", "col.row", "row.label", "row.prop", "col.row",
                    "row.label", "row.prop", "col.row", "row.label", "row.prop", "col.row", "row.label",
                    "row.prop", "col.row", "row.label", "row.prop", "col.separator", "col.row", "row.label",
                    "row.prop", "col.row", "row.label", "row.column", "sub.prop", "dir",
                    "identifier.startswith", "sub.row", "subrow.label", "subrow.prop", "col.separator",
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "params.use_filter", text: "", icon: "", args: "params.use_filter" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_FOLDER", args: "(icon='FILE_FOLDER')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_folder", text: "Folders", icon: "", args: "(params, 'use_filter_folder', text='Folders', toggle=False)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "params.filter_glob", icon: "", args: "(text=params.filter_glob)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_BLEND", args: "(icon='FILE_BLEND')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_blender", text: ".blend Files", icon: "", args: "(params, 'use_filter_blender', text='.blend Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_BACKUP", args: "(icon='FILE_BACKUP')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_backup", text: "Backup .blend Files", icon: "", args: "(params, 'use_filter_backup', text='Backup .blend Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_IMAGE", args: "(icon='FILE_IMAGE')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_image", text: "Image Files", icon: "", args: "(params, 'use_filter_image', text='Image Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_MOVIE", args: "(icon='FILE_MOVIE')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_movie", text: "Movie Files", icon: "", args: "(params, 'use_filter_movie', text='Movie Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_SCRIPT", args: "(icon='FILE_SCRIPT')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_script", text: "Script Files", icon: "", args: "(params, 'use_filter_script', text='Script Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_FONT", args: "(icon='FILE_FONT')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_font", text: "Font Files", icon: "", args: "(params, 'use_filter_font', text='Font Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_SOUND", args: "(icon='FILE_SOUND')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_sound", text: "Sound Files", icon: "", args: "(params, 'use_filter_sound', text='Sound Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_TEXT", args: "(icon='FILE_TEXT')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_text", text: "Text Files", icon: "", args: "(params, 'use_filter_text', text='Text Files', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "FILE_VOLUME", args: "(icon='FILE_VOLUME')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_volume", text: "Volume Files", icon: "", args: "(params, 'use_filter_volume', text='Volume Files', toggle=False)" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "prop", receiver: "row <- params", target: "use_filter_blendid", text: "Blender IDs", icon: "", args: "(params, 'use_filter_blendid', text='Blender IDs', toggle=False)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "sub <- params", target: "use_filter_asset_only", text: "", icon: "", args: "(params, 'use_filter_asset_only')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "subrow", target: "", text: "", icon: "filter_id.bl_rna.properties[identifier].icon", args: "(icon=filter_id.bl_rna.properties[identifier].icon)" },
                    LayoutNode { kind: "prop", receiver: "subrow <- filter_id", target: "identifier", text: "", icon: "", args: "(filter_id, identifier, toggle=False)" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "show_hidden", text: "", icon: "", args: "(params, 'show_hidden')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("is_lib_browser", "params.use_library_browsing"), ("col", "layout.column()"),
                    ("col.active", "params.use_filter"), ("row", "col.row()"), ("row", "col.row()"),
                    ("row", "col.row()"), ("row", "col.row()"), ("row", "col.row()"), ("row", "col.row()"),
                    ("row", "col.row()"), ("row", "col.row()"), ("row", "col.row()"), ("row", "col.row()"),
                    ("row", "col.row()"), ("row", "col.row()"), ("sub", "row.column(align=True)"),
                    ("filter_id", "params.filter_id"), ("for identifier", "dir(filter_id)"),
                    ("subrow", "sub.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "For",
                ],
                nested: &[],
                strings: &[
                    "FILE_FOLDER", "use_filter_folder", "Folders", "FILE_BLEND", "use_filter_blender",
                    ".blend Files", "FILE_BACKUP", "use_filter_backup", "Backup .blend Files", "FILE_IMAGE",
                    "use_filter_image", "Image Files", "FILE_MOVIE", "use_filter_movie", "Movie Files",
                    "FILE_SCRIPT", "use_filter_script", "Script Files", "FILE_FONT", "use_filter_font",
                    "Font Files", "FILE_SOUND", "use_filter_sound", "Sound Files", "FILE_TEXT",
                    "use_filter_text", "Text Files", "FILE_VOLUME", "use_filter_volume", "Volume Files",
                    "BLANK1", "use_filter_blendid", "Blender IDs", "use_filter_asset_only", "category_",
                    "show_hidden",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_UL_dir", bases: &[
            "UIList",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_UL_dir", name: "draw_item",
                args: &[
                    "self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname",
                    "_index",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "direntry.is_property_readonly", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "direntry.name", icon: "", args: "(text=direntry.name, icon_value=icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- direntry", target: "name", text: "", icon: "", args: "(direntry, 'name', text='', emboss=False, icon_value=icon)" },
                ],
                checks: &[],
                assignments: &[
                    ("direntry", "item"), ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "name", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_bookmarks_volumes", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Volumes",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "TOOLS",
        bl_context: "",
        bl_category: "Bookmarks",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.editor_filebrowser",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'TOOLS'"), ("bl_category", "'Bookmarks'"),
            ("bl_label", "'Volumes'"), ("bl_translation_context", "i18n_contexts.editor_filebrowser"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_volumes", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "panel_poll_is_upper_region", "panel_poll_is_asset_browsing",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "panel_poll_is_upper_region(context.region) and (not panel_poll_is_asset_browsing(context))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_volumes", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.template_list",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "FILEBROWSER_UL_dir", text: "", icon: "", args: "('FILEBROWSER_UL_dir', 'system_folders', space, 'system_folders', space, 'system_folders_active', item_dyntip_propname='path', rows=1, maxrows=10)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "FILEBROWSER_UL_dir", "system_folders", "system_folders_active", "path",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_bookmarks_system", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "System",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "TOOLS",
        bl_context: "",
        bl_category: "Bookmarks",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'TOOLS'"), ("bl_category", "'Bookmarks'"),
            ("bl_label", "'System'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_system", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "panel_poll_is_upper_region", "panel_poll_is_asset_browsing",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "context.preferences.filepaths.show_system_bookmarks and panel_poll_is_upper_region(context.region) and (not panel_poll_is_asset_browsing(context))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_system", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.template_list",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "FILEBROWSER_UL_dir", text: "", icon: "", args: "('FILEBROWSER_UL_dir', 'system_bookmarks', space, 'system_bookmarks', space, 'system_bookmarks_active', item_dyntip_propname='path', rows=1, maxrows=10)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "FILEBROWSER_UL_dir", "system_bookmarks", "system_bookmarks_active", "path",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_bookmarks_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Bookmarks Specials",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Bookmarks Specials'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_bookmarks_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.bookmark_move", text: "Move to Top", icon: "TRIA_UP_BAR", args: "('file.bookmark_move', icon='TRIA_UP_BAR', text='Move to Top')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.bookmark_move", text: "Move to Bottom", icon: "TRIA_DOWN_BAR", args: "('file.bookmark_move', icon='TRIA_DOWN_BAR', text='Move to Bottom')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.bookmark_cleanup", text: "Delete Invalid Bookmarks", icon: "X", args: "('file.bookmark_cleanup', icon='X', text='Delete Invalid Bookmarks')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('file.bookmark_move', icon='TRIA_UP_BAR', text='Move to Top').direction", "'TOP'"),
                    ("layout.operator('file.bookmark_move', icon='TRIA_DOWN_BAR', text='Move to Bottom').direction", "'BOTTOM'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "file.bookmark_move", "TRIA_UP_BAR", "Move to Top", "TOP", "TRIA_DOWN_BAR",
                    "Move to Bottom", "BOTTOM", "file.bookmark_cleanup", "X", "Delete Invalid Bookmarks",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_bookmarks_favorites", bases: &[
            "FileBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Bookmarks",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "TOOLS",
        bl_context: "",
        bl_category: "Bookmarks",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'TOOLS'"), ("bl_category", "'Bookmarks'"),
            ("bl_label", "'Bookmarks'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_favorites", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "panel_poll_is_upper_region", "panel_poll_is_asset_browsing",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "panel_poll_is_upper_region(context.region) and (not panel_poll_is_asset_browsing(context))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_favorites", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "len", "row.template_list", "row.column", "col.operator", "col.operator",
                    "col.separator", "col.menu", "col.separator", "col.operator", "col.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "FILEBROWSER_UL_dir", text: "", icon: "", args: "('FILEBROWSER_UL_dir', 'bookmarks', space, 'bookmarks', space, 'bookmarks_active', item_dyntip_propname='path', rows=3 if num_rows < 2 else 5, maxrows=10)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "file.bookmark_add", text: "", icon: "ADD", args: "('file.bookmark_add', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "file.bookmark_delete", text: "", icon: "REMOVE", args: "('file.bookmark_delete', icon='REMOVE', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "col", target: "FILEBROWSER_MT_bookmarks_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('FILEBROWSER_MT_bookmarks_context_menu', icon='DOWNARROW_HLT', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "file.bookmark_move", text: "", icon: "TRIA_UP", args: "('file.bookmark_move', icon='TRIA_UP', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "file.bookmark_move", text: "", icon: "TRIA_DOWN", args: "('file.bookmark_move', icon='TRIA_DOWN', text='')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.bookmark_add", text: "", icon: "ADD", args: "('file.bookmark_add', icon='ADD')" },
                ],
                checks: &[
                    ("num_rows", "Lt 2"), ("num_rows", "Gt 1"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("row", "layout.row()"),
                    ("num_rows", "len(space.bookmarks)"), ("col", "row.column(align=True)"),
                    ("col.operator('file.bookmark_move', icon='TRIA_UP', text='').direction", "'UP'"),
                    ("col.operator('file.bookmark_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "FILEBROWSER_UL_dir", "bookmarks", "bookmarks_active", "path", "file.bookmark_add", "ADD",
                    "", "file.bookmark_delete", "REMOVE", "FILEBROWSER_MT_bookmarks_context_menu",
                    "DOWNARROW_HLT", "file.bookmark_move", "TRIA_UP", "UP", "TRIA_DOWN", "DOWN",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_bookmarks_recents_specials_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Recent Items Specials",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Recent Items Specials'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_bookmarks_recents_specials_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.reset_recent", text: "Clear Recent Items", icon: "X", args: "('file.reset_recent', icon='X', text='Clear Recent Items')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "file.reset_recent", "X", "Clear Recent Items",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_bookmarks_recents", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Recent",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "TOOLS",
        bl_context: "",
        bl_category: "Bookmarks",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'TOOLS'"), ("bl_category", "'Bookmarks'"),
            ("bl_label", "'Recent'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_recents", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "panel_poll_is_upper_region", "panel_poll_is_asset_browsing",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "context.preferences.filepaths.show_recent_locations and panel_poll_is_upper_region(context.region) and (not panel_poll_is_asset_browsing(context))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_bookmarks_recents", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.template_list", "row.column", "col.menu",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "FILEBROWSER_UL_dir", text: "", icon: "", args: "('FILEBROWSER_UL_dir', 'recent_folders', space, 'recent_folders', space, 'recent_folders_active', item_dyntip_propname='path', rows=1, maxrows=10)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "menu", receiver: "col", target: "FILEBROWSER_MT_bookmarks_recents_specials_menu", text: "", icon: "DOWNARROW_HLT", args: "('FILEBROWSER_MT_bookmarks_recents_specials_menu', icon='DOWNARROW_HLT', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("row", "layout.row()"),
                    ("col", "row.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "FILEBROWSER_UL_dir", "recent_folders", "recent_folders_active", "path",
                    "FILEBROWSER_MT_bookmarks_recents_specials_menu", "DOWNARROW_HLT", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_advanced_filter", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Advanced Filter",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "TOOLS",
        bl_context: "",
        bl_category: "Filter",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'TOOLS'"), ("bl_category", "'Filter'"),
            ("bl_label", "'Advanced Filter'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_advanced_filter", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "panel_poll_is_upper_region", "panel_poll_is_asset_browsing",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "context.space_data.params and context.space_data.params.use_library_browsing and panel_poll_is_upper_region(context.region) and (not panel_poll_is_asset_browsing(context))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_advanced_filter", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.separator", "layout.column", "col.prop", "dir",
                    "identifier.startswith", "col.row", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "use_filter_blendid", text: "", icon: "", args: "(params, 'use_filter_blendid')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "use_filter_asset_only", text: "", icon: "", args: "(params, 'use_filter_asset_only')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "filter_id.bl_rna.properties[identifier].icon", args: "(icon=filter_id.bl_rna.properties[identifier].icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- filter_id", target: "identifier", text: "", icon: "", args: "(filter_id, identifier, toggle=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("col", "layout.column(align=True)"), ("filter_id", "params.filter_id"),
                    ("for identifier", "dir(filter_id)"), ("row", "col.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "For",
                ],
                nested: &[],
                strings: &[
                    "use_filter_blendid", "use_filter_asset_only", "filter_",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_PT_directory_path", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Directory Path",
        bl_space_type: "FILE_BROWSER",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Attributes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_space_type", "'FILE_BROWSER'"), ("bl_region_type", "'UI'"), ("bl_label", "'Directory Path'"),
            ("bl_category", "'Attributes'"), ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_PT_directory_path", name: "is_header_visible",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("region.type", "Eq 'HEADER'"), ("region.height", "LtE 1"),
                ],
                assignments: &[
                    ("for region", "context.area.regions"),
                ],
                returns: &[
                    "False", "True",
                ],
                control_flow: &[
                    "For", "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "HEADER",
                ],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_directory_path", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "context.space_data.params",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "FILEBROWSER_PT_directory_path", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.grid_flow", "flow.row", "subrow.row", "subsubrow.operator",
                    "subsubrow.operator", "subsubrow.operator", "subsubrow.operator", "subrow.row",
                    "subsubrow.operator", "subrow.template_file_select_path", "flow.row", "subrow.row",
                    "subsubrow.prop", "subrow.row", "subsubrow.prop", "subsubrow.popover", "subrow.row",
                    "subsubrow.prop", "subsubrow.popover", "subrow.operator", "is_option_region_visible",
                ],
                layout: &[
                    LayoutNode { kind: "set:scale_x", receiver: "layout", target: "1.3", text: "", icon: "", args: "1.3" },
                    LayoutNode { kind: "set:scale_y", receiver: "layout", target: "1.3", text: "", icon: "", args: "1.3" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "grid_flow", receiver: "row", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=False, even_rows=False, align=False)" },
                    LayoutNode { kind: "row", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "subrow", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "subsubrow", target: "file.previous", text: "", icon: "BACK", args: "('file.previous', text='', icon='BACK')" },
                    LayoutNode { kind: "operator", receiver: "subsubrow", target: "file.next", text: "", icon: "FORWARD", args: "('file.next', text='', icon='FORWARD')" },
                    LayoutNode { kind: "operator", receiver: "subsubrow", target: "file.parent", text: "", icon: "FILE_PARENT", args: "('file.parent', text='', icon='FILE_PARENT')" },
                    LayoutNode { kind: "operator", receiver: "subsubrow", target: "file.refresh", text: "", icon: "FILE_REFRESH", args: "('file.refresh', text='', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "row", receiver: "subrow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "subsubrow", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "subsubrow", target: "file.directory_new", text: "", icon: "NEWFOLDER", args: "('file.directory_new', icon='NEWFOLDER', text='')" },
                    LayoutNode { kind: "template_file_select_path", receiver: "subrow", target: "params", text: "", icon: "", args: "(params)" },
                    LayoutNode { kind: "row", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "subrow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:scale_x", receiver: "subsubrow", target: "0.6", text: "", icon: "", args: "0.6" },
                    LayoutNode { kind: "prop", receiver: "subsubrow <- params", target: "filter_search", text: "", icon: "VIEWZOOM", args: "(params, 'filter_search', text='', icon='VIEWZOOM')" },
                    LayoutNode { kind: "row", receiver: "subrow", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "subsubrow <- params", target: "display_type", text: "", icon: "", args: "(params, 'display_type', expand=True, icon_only=True)" },
                    LayoutNode { kind: "popover", receiver: "subsubrow", target: "FILEBROWSER_PT_display", text: "", icon: "", args: "('FILEBROWSER_PT_display', text='')" },
                    LayoutNode { kind: "row", receiver: "subrow", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "subsubrow <- params", target: "use_filter", text: "", icon: "'FILTER_FILLED' if params.use_filter else 'FILTER'", args: "(params, 'use_filter', toggle=True, icon='FILTER_FILLED' if params.use_filter else 'FILTER', icon_only=True)" },
                    LayoutNode { kind: "popover", receiver: "subsubrow", target: "FILEBROWSER_PT_filter", text: "", icon: "", args: "('FILEBROWSER_PT_filter', text='')" },
                    LayoutNode { kind: "operator", receiver: "subrow", target: "screen.region_toggle", text: "", icon: "PREFERENCES", args: "('screen.region_toggle', text='', icon='PREFERENCES', depress=is_option_region_visible(context, space))" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("layout.scale_x", "1.3"), ("layout.scale_y", "1.3"), ("row", "layout.row()"),
                    ("flow", "row.grid_flow(row_major=True, columns=0, even_columns=False, even_rows=False, align=False)"),
                    ("subrow", "flow.row()"), ("subsubrow", "subrow.row(align=True)"),
                    ("subsubrow", "subrow.row()"), ("subsubrow.operator_context", "'EXEC_DEFAULT'"),
                    ("subsubrow.operator('file.directory_new', icon='NEWFOLDER', text='').confirm", "False"),
                    ("subrow", "flow.row()"), ("subsubrow", "subrow.row()"), ("subsubrow.scale_x", "0.6"),
                    ("subsubrow", "subrow.row(align=True)"), ("subsubrow", "subrow.row(align=True)"),
                    ("subrow.operator('screen.region_toggle', text='', icon='PREFERENCES', depress=is_option_region_visible(context, space)).region_type", "'TOOL_PROPS'"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp", "If",
                ],
                nested: &[],
                strings: &[
                    "file.previous", "", "BACK", "file.next", "FORWARD", "file.parent", "FILE_PARENT",
                    "file.refresh", "FILE_REFRESH", "EXEC_DEFAULT", "file.directory_new", "NEWFOLDER",
                    "filter_search", "VIEWZOOM", "display_type", "FILEBROWSER_PT_display", "use_filter",
                    "FILTER_FILLED", "FILTER", "FILEBROWSER_PT_filter", "screen.region_toggle", "PREFERENCES",
                    "TOOL_PROPS",
                ],
            },
        ],
    },
    ClassDef {
        name: "FileBrowserMenu", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FileBrowserMenu", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("space_data.type", "Eq 'FILE_BROWSER'"), ("space_data.browse_mode", "Eq 'FILES'"),
                ],
                assignments: &[
                    ("space_data", "context.space_data"),
                ],
                returns: &[
                    "space_data and space_data.type == 'FILE_BROWSER' and (space_data.browse_mode == 'FILES')",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "FILE_BROWSER", "FILES",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_editor_menus", bases: &[
            "FileBrowserMenu", "Menu",
        ],
        bl_idname: "FILEBROWSER_MT_editor_menus",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'FILEBROWSER_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_editor_menus", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "FILEBROWSER_MT_view", text: "", icon: "", args: "('FILEBROWSER_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "FILEBROWSER_MT_select", text: "", icon: "", args: "('FILEBROWSER_MT_select')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "FILEBROWSER_MT_view", "FILEBROWSER_MT_select",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_view", bases: &[
            "FileBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.operator", "layout.separator",
                    "layout.prop_menu_enum", "layout.prop_menu_enum", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_toolbar", text: "Source List", icon: "", args: "(st, 'show_region_toolbar', text='Source List')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "File Path", icon: "", args: "(st, 'show_region_ui', text='File Path')" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "show_hidden", text: "", icon: "", args: "(params, 'show_hidden')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.view_selected", text: "", icon: "", args: "('file.view_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "display_size_discrete", text: "", icon: "", args: "(params, 'display_size_discrete')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "recursion_level", text: "", icon: "", args: "(params, 'recursion_level')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("params", "st.params"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_region_toolbar", "Source List", "show_region_ui", "File Path", "show_hidden",
                    "file.view_selected", "display_size_discrete", "recursion_level", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_select", bases: &[
            "FileBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Select",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "All", icon: "", args: "('file.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "None", icon: "", args: "('file.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "Invert", icon: "", args: "('file.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_box", text: "", icon: "", args: "('file.select_box')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('file.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('file.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('file.select_all', text='Invert').action", "'INVERT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "file.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "file.select_box",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_context_menu", bases: &[
            "FileBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Files",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Files'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.menu",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.row", "sub.operator", "layout.operator",
                    "layout.separator", "layout.prop_menu_enum", "layout.prop_menu_enum",
                    "layout.prop_menu_enum", "layout.prop_menu_enum", "layout.separator", "layout.row",
                    "sub.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.previous", text: "Back", icon: "BACK", args: "('file.previous', text='Back', icon='BACK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.next", text: "Forward", icon: "FORWARD", args: "('file.next', text='Forward', icon='FORWARD')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.parent", text: "Go to Parent", icon: "FILE_PARENT", args: "('file.parent', text='Go to Parent', icon='FILE_PARENT')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.refresh", text: "Refresh", icon: "FILE_REFRESH", args: "('file.refresh', text='Refresh', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "FILEBROWSER_MT_operations_menu", text: "", icon: "", args: "('FILEBROWSER_MT_operations_menu')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.filenum", text: "Increase Number", icon: "ADD", args: "('file.filenum', text='Increase Number', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.filenum", text: "Decrease Number", icon: "REMOVE", args: "('file.filenum', text='Decrease Number', icon='REMOVE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.rename", text: "Rename", icon: "", args: "('file.rename', text='Rename')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "sub", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "file.directory_new", text: "New Folder", icon: "NEWFOLDER", args: "('file.directory_new', text='New Folder', icon='NEWFOLDER')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.bookmark_add", text: "Add Bookmark", icon: "", args: "('file.bookmark_add', text='Add Bookmark')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "display_type", text: "", icon: "", args: "(params, 'display_type')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "display_size_discrete", text: "", icon: "", args: "(params, 'display_size_discrete')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "recursion_level", text: "Recursions", icon: "", args: "(params, 'recursion_level', text='Recursions')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "sort_method", text: "", icon: "", args: "(params, 'sort_method')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "sub", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "file.delete", text: "Delete", icon: "TRASH", args: "('file.delete', text='Delete', icon='TRASH')" },
                ],
                checks: &[
                    ("params.display_type", "Eq 'THUMBNAIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("params", "st.params"),
                    ("layout.operator('file.filenum', text='Increase Number', icon='ADD').increment", "1"),
                    ("layout.operator('file.filenum', text='Decrease Number', icon='REMOVE').increment", "-1"),
                    ("sub", "layout.row()"), ("sub.operator_context", "'EXEC_DEFAULT'"),
                    ("sub.operator('file.directory_new', text='New Folder', icon='NEWFOLDER').confirm", "False"),
                    ("sub", "layout.row()"), ("sub.operator_context", "'EXEC_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "file.previous", "Back", "BACK", "file.next", "Forward", "FORWARD", "file.parent",
                    "Go to Parent", "FILE_PARENT", "file.refresh", "Refresh", "FILE_REFRESH",
                    "FILEBROWSER_MT_operations_menu", "file.filenum", "Increase Number", "ADD",
                    "Decrease Number", "REMOVE", "file.rename", "Rename", "EXEC_DEFAULT", "file.directory_new",
                    "New Folder", "NEWFOLDER", "file.bookmark_add", "Add Bookmark", "display_type",
                    "THUMBNAIL", "display_size_discrete", "recursion_level", "Recursions", "sort_method",
                    "file.delete", "Delete", "TRASH",
                ],
            },
        ],
    },
    ClassDef {
        name: "FILEBROWSER_MT_view_pie", bases: &[
            "Menu",
        ],
        bl_idname: "FILEBROWSER_MT_view_pie",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"), ("bl_idname", "'FILEBROWSER_MT_view_pie'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "FILEBROWSER_MT_view_pie", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.prop_enum", "pie.prop_enum", "pie.prop_enum",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- view.params", target: "display_type", text: "", icon: "", args: "(view.params, 'display_type', value='LIST_VERTICAL')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- view.params", target: "display_type", text: "", icon: "", args: "(view.params, 'display_type', value='LIST_HORIZONTAL')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- view.params", target: "display_type", text: "", icon: "", args: "(view.params, 'display_type', value='THUMBNAIL')" },
                ],
                checks: &[
                    ("view.browse_mode", "Eq 'FILES'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"), ("view", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "FILES", "display_type", "LIST_VERTICAL", "LIST_HORIZONTAL", "THUMBNAIL",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_display", bases: &[
            "asset_utils.AssetBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Display Settings",
        bl_space_type: "",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'HEADER'"), ("bl_label", "'Display Settings'"), ("bl_ui_units_x", "10"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.separator",
                    "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "display_type", text: "", icon: "", args: "(params, 'display_type', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "display_size", text: "Size", icon: "", args: "(params, 'display_size', text='Size')" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "list_display_size", text: "Preview Size", icon: "", args: "(params, 'list_display_size', text='Preview Size')" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "list_column_size", text: "Column Size", icon: "", args: "(params, 'list_column_size', text='Column Size')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "sort_method", text: "Sort By", icon: "", args: "(params, 'sort_method', text='Sort By', expand=True)" },
                ],
                checks: &[
                    ("params.display_type", "Eq 'THUMBNAIL'"), ("params.display_type", "Eq 'LIST_HORIZONTAL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "display_type", "THUMBNAIL", "display_size", "Size", "list_display_size", "Preview Size",
                    "LIST_HORIZONTAL", "list_column_size", "Column Size", "sort_method", "Sort By",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_filter", bases: &[
            "asset_utils.AssetBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Filter",
        bl_space_type: "",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "Filter",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'HEADER'"), ("bl_category", "'Filter'"), ("bl_label", "'Filter'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_filter", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "dir", "identifier.startswith", "identifier.startswith", "col.row",
                    "row.label", "row.prop", "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "filter_id.bl_rna.properties[identifier].icon", args: "(icon=filter_id.bl_rna.properties[identifier].icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- filter_id", target: "identifier", text: "", icon: "", args: "(filter_id, identifier, toggle=False)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "asset_access", text: "Access", icon: "", args: "(params, 'asset_access', text='Access')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("params", "space.params"),
                    ("experimental", "context.preferences.experimental"),
                    ("use_extended_browser", "experimental.use_extended_asset_browser"),
                    ("use_remote_asset_libraries", "experimental.use_remote_asset_libraries"),
                    ("col", "layout.column(align=True)"), ("filter_id", "params.filter_asset_id"),
                    ("for identifier", "dir(filter_id)"), ("row", "col.row()"), ("col", "layout.column()"),
                    ("col.use_property_split", "True"), ("col.use_property_decorate", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "For", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "filter_", "experimental_filter_", "asset_access", "Access",
                ],
            },
        ],
    },
    ClassDef {
        name: "AssetBrowserMenu", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "AssetBrowserMenu", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[
                    "bpy_extras.asset_utils: SpaceAssetInfo",
                ],
                calls: &[
                    "SpaceAssetInfo.is_asset_browser_poll",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "SpaceAssetInfo.is_asset_browser_poll(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_editor_menus", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "ASSETBROWSER_MT_editor_menus",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'ASSETBROWSER_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_editor_menus", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "ASSETBROWSER_MT_view", text: "", icon: "", args: "('ASSETBROWSER_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "ASSETBROWSER_MT_select", text: "", icon: "", args: "('ASSETBROWSER_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "ASSETBROWSER_MT_library", text: "", icon: "", args: "('ASSETBROWSER_MT_library')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "ASSETBROWSER_MT_catalog", text: "", icon: "", args: "('ASSETBROWSER_MT_catalog')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "ASSETBROWSER_MT_asset", text: "", icon: "", args: "('ASSETBROWSER_MT_asset')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ASSETBROWSER_MT_view", "ASSETBROWSER_MT_select", "ASSETBROWSER_MT_library",
                    "ASSETBROWSER_MT_catalog", "ASSETBROWSER_MT_asset",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_view", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.operator", "layout.separator",
                    "layout.prop_menu_enum", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_toolbar", text: "Source List", icon: "", args: "(st, 'show_region_toolbar', text='Source List')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_tool_props", text: "Asset Details", icon: "", args: "(st, 'show_region_tool_props', text='Asset Details')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.view_selected", text: "", icon: "", args: "('file.view_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "display_size_discrete", text: "", icon: "", args: "(params, 'display_size_discrete')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("params", "st.params"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_region_toolbar", "Source List", "show_region_tool_props", "Asset Details",
                    "file.view_selected", "display_size_discrete", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_select", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Select",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "All", icon: "", args: "('file.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "None", icon: "", args: "('file.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_all", text: "Invert", icon: "", args: "('file.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.select_box", text: "", icon: "", args: "('file.select_box')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('file.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('file.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('file.select_all', text='Invert').action", "'INVERT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "file.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "file.select_box",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_library", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Library",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Library'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_library", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.library_refresh", text: "Refresh", icon: "FILE_REFRESH", args: "('asset.library_refresh', text='Refresh', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.library_reload_listing", text: "Refresh Remote Listing", icon: "", args: "('asset.library_reload_listing', text='Refresh Remote Listing')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "asset.library_refresh", "Refresh", "FILE_REFRESH", "asset.library_reload_listing",
                    "Refresh Remote Listing",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_catalog", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Catalog",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Catalog'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_catalog", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.catalog_undo", text: "Undo", icon: "LOOP_BACK", args: "('asset.catalog_undo', text='Undo', icon='LOOP_BACK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.catalog_redo", text: "Redo", icon: "LOOP_FORWARDS", args: "('asset.catalog_redo', text='Redo', icon='LOOP_FORWARDS')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.catalogs_save", text: "", icon: "FILE_TICK", args: "('asset.catalogs_save', icon='FILE_TICK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.catalog_new", text: "", icon: "", args: "('asset.catalog_new')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator('asset.catalog_new').parent_path", "''"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "asset.catalog_undo", "Undo", "LOOP_BACK", "asset.catalog_redo", "Redo", "LOOP_FORWARDS",
                    "asset.catalogs_save", "FILE_TICK", "asset.catalog_new", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_asset", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Asset",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Asset'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_asset", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.operator", "col.operator", "layout.separator", "layout.column",
                    "col.operator", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "col", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "col", target: "asset.clear", text: "Clear Asset", icon: "", args: "('asset.clear', text='Clear Asset')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "asset.clear", text: "Clear Asset (Set Fake User)", icon: "", args: "('asset.clear', text='Clear Asset (Set Fake User)')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "col", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "col", target: "asset.external_asset_rename", text: "Rename Asset...", icon: "", args: "('asset.external_asset_rename', text='Rename Asset...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.open_containing_blend_file", text: "", icon: "FILE_BLEND", args: "('asset.open_containing_blend_file', icon='FILE_BLEND')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.browse_containing_blend_file", text: "", icon: "", args: "('asset.browse_containing_blend_file')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column()"),
                    ("col.operator_context", "'EXEC_DEFAULT'"),
                    ("col.operator('asset.clear', text='Clear Asset').set_fake_user", "False"),
                    ("col.operator('asset.clear', text='Clear Asset (Set Fake User)').set_fake_user", "True"),
                    ("col", "layout.column()"), ("col.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "EXEC_DEFAULT", "asset.clear", "Clear Asset", "Clear Asset (Set Fake User)",
                    "INVOKE_REGION_WIN", "asset.external_asset_rename", "Rename Asset...",
                    "asset.open_containing_blend_file", "FILE_BLEND", "asset.browse_containing_blend_file",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_asset_rename", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Rename Asset",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Rename Asset'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_asset_rename", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.external_asset_rename", text: "Rename Asset...", icon: "", args: "('asset.external_asset_rename', text='Rename Asset...')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "asset.external_asset_rename", "Rename Asset...",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_import_settings", bases: &[
            "asset_utils.AssetBrowserPanel", "Panel",
        ],
        bl_idname: "ASSETBROWSER_PT_import_settings",
        bl_label: "Import Settings",
        bl_space_type: "",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_idname", "'ASSETBROWSER_PT_import_settings'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Import Settings'"), ("bl_options", "{'HIDE_HEADER'}"), ("bl_ui_units_x", "15"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_import_settings", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- params", target: "import_method", text: "Import Method", icon: "", args: "(params, 'import_method', text='Import Method')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Instance Collections')" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "instance_collections_on_link", text: "When Linking", icon: "", args: "(params, 'instance_collections_on_link', text='When Linking')" },
                    LayoutNode { kind: "prop", receiver: "col <- params", target: "instance_collections_on_append", text: "When Appending", icon: "", args: "(params, 'instance_collections_on_append', text='When Appending')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("params", "context.space_data.params"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column(heading='Instance Collections')"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "import_method", "Import Method", "Instance Collections", "instance_collections_on_link",
                    "When Linking", "instance_collections_on_append", "When Appending",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_metadata", bases: &[
            "asset_utils.AssetBrowserPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Asset Metadata",
        bl_space_type: "",
        bl_region_type: "TOOL_PROPS",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_region_type", "'TOOL_PROPS'"), ("bl_label", "'Asset Metadata'"),
            ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_metadata", name: "metadata_prop",
                args: &[
                    "layout", "asset_metadata", "propname", "initial_visible_lines: int=1",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "\n        Only display properties that are either set or can be modified (i.e. the\n        asset is in the current file). Empty, non-editable fields are not really useful.\n        ",
                imports: &[],
                calls: &[
                    "getattr", "asset_metadata.is_property_readonly", "asset_metadata.is_property_readonly",
                    "layout.split", "split.row", "sub.label", "split.label_multiline", "getattr",
                    "layout.textbox",
                ],
                layout: &[
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                    LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "sub", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "sub", target: "", text: "ui_name", icon: "", args: "(text=ui_name)" },
                    LayoutNode { kind: "label_multiline", receiver: "split", target: "", text: "getattr(asset_metadata, propname)", icon: "", args: "(text=getattr(asset_metadata, propname))" },
                    LayoutNode { kind: "textbox", receiver: "layout", target: "", text: "", icon: "", args: "(asset_metadata, propname, placeholder=ui_name, initial_visible_lines=initial_visible_lines)" },
                ],
                checks: &[],
                assignments: &[
                    ("ui_name", "asset_metadata.rna_type.properties[propname].name"),
                    ("split", "layout.split(factor=layout.property_split_factor)"), ("sub", "split.row()"),
                    ("sub.alignment", "'RIGHT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "RIGHT",
                ],
            },
            MethodDef {
                owner: "ASSETBROWSER_PT_metadata", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "bool", "layout.prop", "layout.column", "col.label", "col.prop",
                    "col.prop", "layout.prop", "layout.row", "row.prop", "row.menu", "layout.column",
                    "col.label", "col.prop", "col.prop", "layout.row", "row.prop", "row.operator",
                    "self.metadata_prop", "self.metadata_prop", "self.metadata_prop", "self.metadata_prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "No active asset", icon: "STATUS_INFO", args: "(text='No active asset', icon='STATUS_INFO')" },
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- asset.local_id", target: "name", text: "", icon: "", args: "(asset.local_id, 'name')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Asset Catalog:", icon: "", args: "(text='Asset Catalog:')" },
                    LayoutNode { kind: "prop", receiver: "col <- asset.local_id.asset_data", target: "catalog_id", text: "UUID", icon: "", args: "(asset.local_id.asset_data, 'catalog_id', text='UUID')" },
                    LayoutNode { kind: "prop", receiver: "col <- asset.local_id.asset_data", target: "catalog_simple_name", text: "Simple Name", icon: "", args: "(asset.local_id.asset_data, 'catalog_simple_name', text='Simple Name')" },
                    LayoutNode { kind: "prop", receiver: "layout <- asset", target: "name", text: "", icon: "", args: "(asset, 'name')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- asset", target: "name", text: "", icon: "", args: "(asset, 'name')" },
                    LayoutNode { kind: "menu", receiver: "row", target: "ASSETBROWSER_MT_asset_rename", text: "", icon: "DOWNARROW_HLT", args: "('ASSETBROWSER_MT_asset_rename', text='', icon='DOWNARROW_HLT')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Asset Catalog:", icon: "", args: "(text='Asset Catalog:')" },
                    LayoutNode { kind: "prop", receiver: "col <- asset.metadata", target: "catalog_id", text: "UUID", icon: "", args: "(asset.metadata, 'catalog_id', text='UUID')" },
                    LayoutNode { kind: "prop", receiver: "col <- asset.metadata", target: "catalog_simple_name", text: "Simple Name", icon: "", args: "(asset.metadata, 'catalog_simple_name', text='Simple Name')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- wm", target: "asset_path_dummy", text: "Source", icon: "'CURRENT_FILE' if is_local_asset else 'NONE'", args: "(wm, 'asset_path_dummy', text='Source', icon='CURRENT_FILE' if is_local_asset else 'NONE')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "asset.open_containing_blend_file", text: "", icon: "FILE_BLEND", args: "('asset.open_containing_blend_file', text='', icon='FILE_BLEND')" },
                ],
                checks: &[
                    ("asset", "Is None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("wm", "context.window_manager"), ("asset", "context.asset"),
                    ("prefs", "context.preferences"),
                    ("show_asset_debug_info", "prefs.view.show_developer_ui and prefs.experimental.show_asset_debug_info"),
                    ("is_local_asset", "bool(asset.local_id)"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("col", "layout.column(align=True)"),
                    ("row", "layout.row(align=True)"), ("col", "layout.column(align=True)"),
                    ("col.enabled", "False"), ("row", "layout.row(align=True)"),
                    ("metadata", "asset.metadata"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "No active asset", "STATUS_INFO", "name", "Asset Catalog:", "catalog_id", "UUID",
                    "catalog_simple_name", "Simple Name", "ASSETBROWSER_MT_asset_rename", "", "DOWNARROW_HLT",
                    "asset_path_dummy", "Source", "CURRENT_FILE", "NONE", "asset.open_containing_blend_file",
                    "FILE_BLEND", "description", "license", "copyright", "author",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_import", bases: &[
            "asset_utils.AssetMetaDataPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Import",
        bl_space_type: "",
        bl_region_type: "TOOL_PROPS",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_region_type", "'TOOL_PROPS'"), ("bl_label", "'Import'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_import", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "asset_utils.AssetMetaDataPanel.poll", "metadata.is_property_readonly",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("metadata", "context.asset.metadata"),
                    ("is_editable", "not metadata.is_property_readonly('use_preferred_import_method')"),
                ],
                returns: &[
                    "False", "is_editable or metadata.use_preferred_import_method",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "use_preferred_import_method",
                ],
            },
            MethodDef {
                owner: "ASSETBROWSER_PT_import", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "metadata.is_property_readonly", "layout.prop", "layout.row", "row.prop", "row.row",
                    "sub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- metadata", target: "preferred_import_method", text: "heading", icon: "", args: "(metadata, 'preferred_import_method', text=heading)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True, heading=heading)" },
                    LayoutNode { kind: "prop", receiver: "row <- metadata", target: "use_preferred_import_method", text: "", icon: "", args: "(metadata, 'use_preferred_import_method', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "metadata.use_preferred_import_method", text: "", icon: "", args: "metadata.use_preferred_import_method" },
                    LayoutNode { kind: "prop", receiver: "sub <- metadata", target: "preferred_import_method", text: "", icon: "", args: "(metadata, 'preferred_import_method', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("metadata", "context.asset.metadata"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("heading", "'Preferred Method'"), ("row", "layout.row(align=True, heading=heading)"),
                    ("sub", "row.row(align=True)"), ("sub.active", "metadata.use_preferred_import_method"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "Preferred Method", "use_preferred_import_method", "preferred_import_method", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_metadata_preview", bases: &[
            "asset_utils.AssetMetaDataPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Preview",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Preview'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_metadata_preview", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.box", "box.template_icon", "row.column", "col.operator",
                    "col.separator", "col.operator", "col.menu",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "box", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_icon", receiver: "box", target: "", text: "", icon: "", args: "(icon_value=active_file.preview_icon_id, scale=5.0)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "ed.lib_id_load_custom_preview", text: "", icon: "FILEBROWSER", args: "('ed.lib_id_load_custom_preview', icon='FILEBROWSER', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "ed.lib_id_generate_preview", text: "", icon: "FILE_REFRESH", args: "('ed.lib_id_generate_preview', icon='FILE_REFRESH', text='')" },
                    LayoutNode { kind: "menu", receiver: "col", target: "ASSETBROWSER_MT_metadata_preview_menu", text: "", icon: "DOWNARROW_HLT", args: "('ASSETBROWSER_MT_metadata_preview_menu', icon='DOWNARROW_HLT', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("active_file", "context.active_file"), ("row", "layout.row()"),
                    ("box", "row.box()"), ("col", "row.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ed.lib_id_load_custom_preview", "FILEBROWSER", "", "ed.lib_id_generate_preview",
                    "FILE_REFRESH", "ASSETBROWSER_MT_metadata_preview_menu", "DOWNARROW_HLT",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_metadata_preview_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Preview",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Preview'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_metadata_preview_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.lib_id_generate_preview_from_object", text: "Render Active Object", icon: "", args: "('ed.lib_id_generate_preview_from_object', text='Render Active Object')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.screenshot_preview", text: "", icon: "", args: "('asset.screenshot_preview')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.lib_id_remove_preview", text: "", icon: "X", args: "('ed.lib_id_remove_preview', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ed.lib_id_generate_preview_from_object", "Render Active Object",
                    "asset.screenshot_preview", "ed.lib_id_remove_preview", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_PT_metadata_tags", bases: &[
            "asset_utils.AssetMetaDataPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Tags",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Tags'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_PT_metadata_tags", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.template_list", "row.column", "col.operator", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "ASSETBROWSER_UL_metadata_tags", text: "", icon: "", args: "('ASSETBROWSER_UL_metadata_tags', 'asset_tags', asset_metadata, 'tags', asset_metadata, 'active_tag', rows=4)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "asset.tag_add", text: "", icon: "ADD", args: "('asset.tag_add', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "asset.tag_remove", text: "", icon: "REMOVE", args: "('asset.tag_remove', icon='REMOVE', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("active_asset", "context.asset"),
                    ("asset_metadata", "active_asset.metadata"), ("row", "layout.row()"),
                    ("col", "row.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ASSETBROWSER_UL_metadata_tags", "asset_tags", "tags", "active_tag", "asset.tag_add",
                    "ADD", "", "asset.tag_remove", "REMOVE",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_UL_metadata_tags", bases: &[
            "UIList",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_UL_metadata_tags", name: "draw_item",
                args: &[
                    "self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname",
                    "_index",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "tag.is_property_readonly", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "tag.name", icon: "", args: "(text=tag.name, icon_value=icon, translate=False)" },
                    LayoutNode { kind: "prop", receiver: "row <- tag", target: "name", text: "", icon: "", args: "(tag, 'name', text='', emboss=False, icon_value=icon)" },
                ],
                checks: &[],
                assignments: &[
                    ("tag", "item"), ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "name", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "ASSETBROWSER_MT_context_menu", bases: &[
            "AssetBrowserMenu", "Menu",
        ],
        bl_idname: "",
        bl_label: "Assets",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Assets'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ASSETBROWSER_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "bpy.ops.asset.assets_download.poll", "layout.operator", "layout.separator",
                    "layout.column", "sub.operator", "sub.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.row", "bool", "row.operator", "layout.separator",
                    "layout.prop_menu_enum", "layout.prop_menu_enum",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.assets_download", text: "", icon: "DOWNLOAD", args: "('asset.assets_download', icon='DOWNLOAD')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "sub", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "asset.clear", text: "Clear Asset", icon: "", args: "('asset.clear', text='Clear Asset')" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "asset.clear", text: "Clear Asset (Set Fake User)", icon: "", args: "('asset.clear', text='Clear Asset (Set Fake User)')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.open_containing_blend_file", text: "", icon: "FILE_BLEND", args: "('asset.open_containing_blend_file', icon='FILE_BLEND')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.browse_containing_blend_file", text: "", icon: "", args: "('asset.browse_containing_blend_file')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.library_refresh", text: "", icon: "FILE_REFRESH", args: "('asset.library_refresh', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.library_reload_listing", text: "Refresh Remote Listing", icon: "", args: "('asset.library_reload_listing', text='Refresh Remote Listing')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "bool(extension_id)", text: "", icon: "", args: "bool(extension_id)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "extensions.userpref_show_package", text: "View Extension...", icon: "EXTENSION", args: "('extensions.userpref_show_package', text='View Extension...', icon='EXTENSION')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "display_size_discrete", text: "", icon: "", args: "(params, 'display_size_discrete')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- params", target: "sort_method", text: "", icon: "", args: "(params, 'sort_method')" },
                ],
                checks: &[
                    ("params.display_type", "Eq 'THUMBNAIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("params", "st.params"),
                    ("sub", "layout.column()"), ("sub.operator_context", "'EXEC_DEFAULT'"),
                    ("sub.operator('asset.clear', text='Clear Asset').set_fake_user", "False"),
                    ("sub.operator('asset.clear', text='Clear Asset (Set Fake User)').set_fake_user", "True"),
                    ("active_asset", "context.asset"),
                    ("user_library", "active_asset.owner_asset_library.user_library if active_asset else None"),
                    ("extension_id", "user_library.extension_id if user_library else ''"),
                    ("row", "layout.row()"), ("row.enabled", "bool(extension_id)"),
                    ("row.operator('extensions.userpref_show_package', text='View Extension...', icon='EXTENSION').extension_id", "extension_id"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "asset.assets_download", "DOWNLOAD", "EXEC_DEFAULT", "asset.clear", "Clear Asset",
                    "Clear Asset (Set Fake User)", "asset.open_containing_blend_file", "FILE_BLEND",
                    "asset.browse_containing_blend_file", "asset.library_refresh", "FILE_REFRESH",
                    "asset.library_reload_listing", "Refresh Remote Listing", "",
                    "extensions.userpref_show_package", "View Extension...", "EXTENSION", "THUMBNAIL",
                    "display_size_discrete", "sort_method",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "panel_poll_is_upper_region",
        args: &[
            "region",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[],
        layout: &[],
        checks: &[
            ("region.alignment", "In {'LEFT', 'RIGHT'}"),
        ],
        assignments: &[],
        returns: &[
            "region.alignment in {'LEFT', 'RIGHT'}",
        ],
        control_flow: &[],
        nested: &[],
        strings: &[
            "LEFT", "RIGHT",
        ],
    },
    MethodDef {
        owner: "", name: "panel_poll_is_asset_browsing",
        args: &[
            "context",
        ],
        decorators: &[],
        doc: "",
        imports: &[
            "bpy_extras.asset_utils: SpaceAssetInfo",
        ],
        calls: &[
            "SpaceAssetInfo.is_asset_browser_poll",
        ],
        layout: &[],
        checks: &[],
        assignments: &[],
        returns: &[
            "SpaceAssetInfo.is_asset_browser_poll(context)",
        ],
        control_flow: &[],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "is_option_region_visible",
        args: &[
            "context", "space",
        ],
        decorators: &[],
        doc: "",
        imports: &[
            "bpy_extras.asset_utils: SpaceAssetInfo",
        ],
        calls: &[
            "SpaceAssetInfo.is_asset_browser",
        ],
        layout: &[],
        checks: &[
            ("region.type", "Eq 'TOOL_PROPS'"), ("region.width", "LtE 1"),
        ],
        assignments: &[
            ("for region", "context.area.regions"),
        ],
        returns: &[
            "False", "False", "True",
        ],
        control_flow: &[
            "If", "For", "BoolOp",
        ],
        nested: &[],
        strings: &[
            "TOOL_PROPS",
        ],
    },
    MethodDef {
        owner: "", name: "asset_path_str_get",
        args: &[
            "_self",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[],
        layout: &[],
        checks: &[
            ("asset", "Is None"),
        ],
        assignments: &[
            ("asset", "bpy.context.asset"),
        ],
        returns: &[
            "''", "'Current File'", "asset.full_library_path",
        ],
        control_flow: &[
            "If",
        ],
        nested: &[],
        strings: &[
            "", "Current File",
        ],
    },
    MethodDef {
        owner: "", name: "register_props",
        args: &[],
        decorators: &[],
        doc: "",
        imports: &[
            "bpy.props: StringProperty", "bpy.types: WindowManager",
        ],
        calls: &[
            "StringProperty",
        ],
        layout: &[],
        checks: &[],
        assignments: &[
            ("WindowManager.asset_path_dummy", "StringProperty(name='Asset Blend Path', description='Full path to the Blender file containing the active asset', get=asset_path_str_get)"),
        ],
        returns: &[],
        control_flow: &[],
        nested: &[],
        strings: &[
            "Asset Blend Path", "Full path to the Blender file containing the active asset",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 37);
        assert_eq!(REGISTERED_CLASSES.len(), 34);
        assert_eq!(FUNCTIONS.len(), 5);
        assert_eq!(CLASSES[0].name, "FILEBROWSER_HT_header");
        assert!(is_registered("FILEBROWSER_HT_header"));
        assert!(!is_registered("FileBrowserPanel"));
        assert_eq!(layout_node_count(), 304);
        assert!(layout_operator_targets().contains(&"screen.region_toggle"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("FILEBROWSER_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "FILE_BROWSER");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("FILEBROWSER_HT_header").is_some());
        assert!(!classes_in_space("FILE_BROWSER").is_empty());
    }

    #[test]
    fn region_and_asset_logic() {
        assert!(panel_poll_is_upper_region("LEFT"));
        assert!(panel_poll_is_upper_region("RIGHT"));
        assert!(!panel_poll_is_upper_region("TOP"));
        assert!(is_option_region_visible(true, false, Some(200)));
        assert!(!is_option_region_visible(false, false, Some(200)));
        assert!(!is_option_region_visible(true, true, Some(1)));
        assert!(is_option_region_visible(false, true, None));
        assert_eq!(asset_path_str(false, false, "/lib/x.blend"), "");
        assert_eq!(asset_path_str(true, true, "/lib/x.blend"), "Current File");
        assert_eq!(asset_path_str(true, false, "/lib/x.blend"), "/lib/x.blend");
    }
}
