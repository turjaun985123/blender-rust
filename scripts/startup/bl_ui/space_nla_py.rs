//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_nla.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_nla.py";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy NLA strip/track/action objects not modelled";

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


/// The absolute-time snapping toggle is hidden for marker snapping.
pub fn snapping_shows_absolute(snap_anim_element: &str) -> bool {
    snap_anim_element != "MARKER"
}

/// The action panel polls only for an active clip strip with an action.
pub fn action_panel_poll(has_strip: bool, strip_type: &str, has_action: bool) -> bool {
    has_strip && strip_type == "CLIP" && has_action
}

/// Editor menus drawn in the header, in order; the marker menu is gated on
/// marker visibility.
pub fn editor_menus(show_markers: bool) -> Vec<&'static str> {
    let mut out = vec!["NLA_MT_view", "NLA_MT_select"];
    if show_markers {
        out.push("NLA_MT_marker");
    }
    out.extend(["NLA_MT_add", "NLA_MT_tracks", "NLA_MT_strips"]);
    out
}

pub const IMPORTS: &[&str] = &[
    "bpy.types: Header, Menu, Panel", "bpy.app.translations: contexts as i18n_contexts",
    "bl_ui.space_dopesheet: DopesheetFilterPopoverBase, DopesheetActionPanelBase, dopesheet_filter",
    "bl_ui.space_time: playback_controls",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "NLA_HT_header", "NLA_HT_playback_controls", "NLA_MT_editor_menus", "NLA_MT_view", "NLA_MT_select",
    "NLA_MT_marker", "NLA_MT_marker_select", "NLA_MT_add", "NLA_MT_tracks", "NLA_MT_strips",
    "NLA_MT_strips_transform", "NLA_MT_snap_pie", "NLA_MT_view_pie", "NLA_MT_context_menu",
    "NLA_MT_channel_context_menu", "NLA_PT_filters", "NLA_PT_action", "NLA_PT_snapping",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "NLA_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NLA_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NLA_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "NLA_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "dopesheet_filter", "layout.popover", "layout.row", "row.prop",
                    "row.row", "sub.popover",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "NLA_PT_filters", text: "", icon: "FILTER", args: "(panel='NLA_PT_filters', text='', icon='FILTER')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_anim", text: "", icon: "", args: "(tool_settings, 'use_snap_anim', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "NLA_PT_snapping", text: "", icon: "", args: "(panel='NLA_PT_snapping', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("row", "layout.row(align=True)"),
                    ("tool_settings", "context.tool_settings"), ("sub", "row.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "NLA_PT_filters", "", "FILTER", "use_snap_anim", "NLA_PT_snapping",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_HT_playback_controls", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NLA_EDITOR",
        bl_region_type: "FOOTER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NLA_EDITOR'"), ("bl_region_type", "'FOOTER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_HT_playback_controls", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "playback_controls",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NLA_PT_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Snapping",
        bl_space_type: "NLA_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NLA_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_PT_snapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Snap To", icon: "", args: "(text='Snap To')" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "snap_anim_element", text: "", icon: "", args: "(tool_settings, 'snap_anim_element', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "use_snap_time_absolute", text: "", icon: "", args: "(tool_settings, 'use_snap_time_absolute')" },
                ],
                checks: &[
                    ("tool_settings.snap_anim_element", "NotEq 'MARKER'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column()"),
                    ("tool_settings", "context.tool_settings"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "Snap To", "snap_anim_element", "MARKER", "use_snap_time_absolute",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_PT_filters", bases: &[
            "DopesheetFilterPopoverBase", "Panel",
        ],
        bl_idname: "",
        bl_label: "Filters",
        bl_space_type: "NLA_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NLA_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Filters'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_PT_filters", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "DopesheetFilterPopoverBase.draw_generic_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_search_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_standard_filters",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NLA_PT_action", bases: &[
            "DopesheetActionPanelBase", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NLA_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "Strip",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'NLA_EDITOR'"), ("bl_category", "'Strip'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_PT_action", name: "poll",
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
                    ("strip.type", "Eq 'CLIP'"),
                ],
                assignments: &[
                    ("strip", "context.active_nla_strip"),
                ],
                returns: &[
                    "strip and strip.type == 'CLIP' and strip.action",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "CLIP",
                ],
            },
            MethodDef {
                owner: "NLA_PT_action", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.draw_generic_panel",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("action", "context.active_nla_strip.action"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "NLA_MT_editor_menus",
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
            ("bl_idname", "'NLA_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_view", text: "", icon: "", args: "('NLA_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_select", text: "", icon: "", args: "('NLA_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_marker", text: "", icon: "", args: "('NLA_MT_marker')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_add", text: "", icon: "", args: "('NLA_MT_add')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_tracks", text: "", icon: "", args: "('NLA_MT_tracks')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_strips", text: "", icon: "", args: "('NLA_MT_strips')" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "NLA_MT_view", "NLA_MT_select", "NLA_MT_marker", "NLA_MT_add", "NLA_MT_tracks",
                    "NLA_MT_strips",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_view", bases: &[
            "Menu",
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
                owner: "NLA_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.prop", "layout.prop", "layout.separator",
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "", icon: "", args: "(st, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_hud", text: "", icon: "", args: "(st, 'show_region_hud')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_channels", text: "", icon: "", args: "(st, 'show_region_channels')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_footer", text: "Playback Controls", icon: "", args: "(st, 'show_region_footer', text='Playback Controls')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.view_selected", text: "", icon: "", args: "('nla.view_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.view_all", text: "", icon: "", args: "('nla.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Preview Range", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Scene Range", icon: "", args: "('anim.scene_range_frame', text='Frame Scene Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.view_frame", text: "", icon: "", args: "('nla.view_frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_realtime_update", text: "", icon: "", args: "(st, 'use_realtime_update')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_strip_curves", text: "", icon: "", args: "(st, 'show_strip_curves')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_markers", text: "", icon: "", args: "(st, 'show_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_local_markers", text: "", icon: "", args: "(st, 'show_local_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_seconds", text: "", icon: "", args: "(st, 'show_seconds')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_locked_time", text: "", icon: "", args: "(st, 'show_locked_time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_set", text: "", icon: "", args: "('anim.previewrange_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_clear", text: "", icon: "", args: "('anim.previewrange_clear')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.previewrange_set", text: "", icon: "", args: "('nla.previewrange_set')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "show_region_ui", "show_region_hud", "show_region_channels", "show_region_footer",
                    "Playback Controls", "nla.view_selected", "nla.view_all", "anim.scene_range_frame",
                    "Frame Preview Range", "Frame Scene Range", "nla.view_frame", "use_realtime_update",
                    "show_strip_curves", "show_markers", "show_local_markers", "show_seconds",
                    "show_locked_time", "anim.previewrange_set", "anim.previewrange_clear",
                    "nla.previewrange_set", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_select", bases: &[
            "Menu",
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
                owner: "NLA_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_all", text: "All", icon: "", args: "('nla.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_all", text: "None", icon: "", args: "('nla.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_all", text: "Invert", icon: "", args: "('nla.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_box", text: "", icon: "", args: "('nla.select_box')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_box", text: "Box Select (Axis Range)", icon: "", args: "('nla.select_box', text='Box Select (Axis Range)')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_leftright", text: "Before Current Frame", icon: "", args: "('nla.select_leftright', text='Before Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.select_leftright", text: "After Current Frame", icon: "", args: "('nla.select_leftright', text='After Current Frame')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('nla.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('nla.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('nla.select_all', text='Invert').action", "'INVERT'"),
                    ("layout.operator('nla.select_box').axis_range", "False"),
                    ("layout.operator('nla.select_box', text='Box Select (Axis Range)').axis_range", "True"),
                    ("props", "layout.operator('nla.select_leftright', text='Before Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'LEFT'"),
                    ("props", "layout.operator('nla.select_leftright', text='After Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'RIGHT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "nla.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "nla.select_box", "Box Select (Axis Range)", "nla.select_leftright",
                    "Before Current Frame", "LEFT", "After Current Frame", "RIGHT",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_marker", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Marker",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Marker'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_marker", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_time: marker_menu_generic",
                ],
                calls: &[
                    "marker_menu_generic",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_marker_select", bases: &[
            "Menu",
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
                owner: "NLA_MT_marker_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "marker.select_all", text: "All", icon: "", args: "('marker.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "marker.select_all", text: "None", icon: "", args: "('marker.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "marker.select_all", text: "Invert", icon: "", args: "('marker.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "marker.select_leftright", text: "Before Current Frame", icon: "", args: "('marker.select_leftright', text='Before Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "marker.select_leftright", text: "After Current Frame", icon: "", args: "('marker.select_leftright', text='After Current Frame')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('marker.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('marker.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('marker.select_all', text='Invert').action", "'INVERT'"),
                    ("layout.operator('marker.select_leftright', text='Before Current Frame').mode", "'LEFT'"),
                    ("layout.operator('marker.select_leftright', text='After Current Frame').mode", "'RIGHT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "marker.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "marker.select_leftright", "Before Current Frame", "LEFT", "After Current Frame", "RIGHT",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_add", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Add",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Add'"), ("bl_translation_context", "i18n_contexts.operator_default"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_add", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.actionclip_add", text: "Action", icon: "", args: "('nla.actionclip_add', text='Action')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.transition_add", text: "Transition", icon: "", args: "('nla.transition_add', text='Transition')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.soundclip_add", text: "Sound", icon: "", args: "('nla.soundclip_add', text='Sound')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.selected_objects_add", text: "Selected Objects", icon: "", args: "('nla.selected_objects_add', text='Selected Objects')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "nla.actionclip_add", "Action", "nla.transition_add", "Transition", "nla.soundclip_add",
                    "Sound", "nla.selected_objects_add", "Selected Objects",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_tracks", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Track",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.id_action",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Track'"), ("bl_translation_context", "i18n_contexts.id_action"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_tracks", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_add", text: "Add", icon: "", args: "('nla.tracks_add', text='Add')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_add", text: "Add Above Selected", icon: "", args: "('nla.tracks_add', text='Add Above Selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_move", text: "Move", icon: "", args: "('anim.channels_move', 'direction', text='Move')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_clean_empty", text: "", icon: "", args: "('anim.channels_clean_empty')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_delete", text: "Delete", icon: "X", args: "('nla.tracks_delete', text='Delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('nla.tracks_add', text='Add').above_selected", "False"),
                    ("layout.operator('nla.tracks_add', text='Add Above Selected').above_selected", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "nla.tracks_add", "Add", "Add Above Selected", "anim.channels_move", "direction", "Move",
                    "anim.channels_clean_empty", "nla.tracks_delete", "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_strips", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Strip",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Strip'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_strips", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.operator_menu_enum", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_strips_transform", text: "Transform", icon: "", args: "('NLA_MT_strips_transform', text='Transform')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "nla.snap", text: "Snap", icon: "", args: "('nla.snap', 'type', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.split", text: "Split", icon: "", args: "('nla.split', text='Split')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.duplicate", text: "Duplicate", icon: "DUPLICATE", args: "('nla.duplicate', text='Duplicate', icon='DUPLICATE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.duplicate", text: "Duplicate Linked", icon: "", args: "('nla.duplicate', text='Duplicate Linked')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.meta_add", text: "Make Meta", icon: "", args: "('nla.meta_add', text='Make Meta')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.meta_remove", text: "Remove Meta", icon: "", args: "('nla.meta_remove', text='Remove Meta')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.mute_toggle", text: "", icon: "", args: "('nla.mute_toggle')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.bake", text: "Bake Action", icon: "", args: "('nla.bake', text='Bake Action')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.apply_scale", text: "", icon: "", args: "('nla.apply_scale')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.clear_scale", text: "", icon: "", args: "('nla.clear_scale')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.action_sync_length", text: "", icon: "", args: "('nla.action_sync_length')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.make_single_user", text: "", icon: "", args: "('nla.make_single_user')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_exit", text: "Stop Editing Stashed Action", icon: "", args: "('nla.tweakmode_exit', text='Stop Editing Stashed Action')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_exit", text: "Stop Tweaking Strip Actions", icon: "", args: "('nla.tweakmode_exit', text='Stop Tweaking Strip Actions')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Editing Stashed Action", icon: "", args: "('nla.tweakmode_enter', text='Start Editing Stashed Action')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Tweaking Strip Actions (Full Stack)", icon: "", args: "('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Full Stack)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Tweaking Strip Actions (Lower Stack)", icon: "", args: "('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Lower Stack)')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.delete", text: "Delete", icon: "X", args: "('nla.delete', text='Delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("scene", "context.scene"),
                    ("layout.operator('nla.duplicate', text='Duplicate', icon='DUPLICATE').linked", "False"),
                    ("layout.operator('nla.duplicate', text='Duplicate Linked').linked", "True"),
                    ("layout.operator('nla.action_sync_length').active", "False"),
                    ("layout.operator('nla.tweakmode_exit', text='Stop Editing Stashed Action').isolate_action", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Editing Stashed Action').isolate_action", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Full Stack)').use_upper_stack_evaluation", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Lower Stack)').use_upper_stack_evaluation", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "NLA_MT_strips_transform", "Transform", "nla.snap", "type", "Snap", "nla.split", "Split",
                    "nla.duplicate", "Duplicate", "DUPLICATE", "Duplicate Linked", "nla.meta_add", "Make Meta",
                    "nla.meta_remove", "Remove Meta", "nla.mute_toggle", "nla.bake", "Bake Action",
                    "nla.apply_scale", "nla.clear_scale", "nla.action_sync_length", "nla.make_single_user",
                    "nla.tweakmode_exit", "Stop Editing Stashed Action", "Stop Tweaking Strip Actions",
                    "nla.tweakmode_enter", "Start Editing Stashed Action",
                    "Start Tweaking Strip Actions (Full Stack)", "Start Tweaking Strip Actions (Lower Stack)",
                    "nla.delete", "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_strips_transform", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Transform",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Transform'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_strips_transform", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.translate", text: "Move", icon: "", args: "('transform.translate', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Extend", icon: "", args: "('transform.transform', text='Extend')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Scale", icon: "", args: "('transform.transform', text='Scale')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.swap", text: "Swap", icon: "", args: "('nla.swap', text='Swap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.move_up", text: "Move Up", icon: "", args: "('nla.move_up', text='Move Up')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.move_down", text: "Move Down", icon: "", args: "('nla.move_down', text='Move Down')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('transform.transform', text='Extend').mode", "'TIME_EXTEND'"),
                    ("layout.operator('transform.transform', text='Scale').mode", "'TIME_SCALE'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "transform.translate", "Move", "transform.transform", "Extend", "TIME_EXTEND", "Scale",
                    "TIME_SCALE", "nla.swap", "Swap", "nla.move_up", "Move Up", "nla.move_down", "Move Down",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_snap_pie", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Snap",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Snap'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_snap_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.snap", text: "Selection to Current Frame", icon: "", args: "('nla.snap', text='Selection to Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.snap", text: "Selection to Nearest Frame", icon: "", args: "('nla.snap', text='Selection to Nearest Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.snap", text: "Selection to Nearest Second", icon: "", args: "('nla.snap', text='Selection to Nearest Second')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.snap", text: "Selection to Nearest Marker", icon: "", args: "('nla.snap', text='Selection to Nearest Marker')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("pie.operator('nla.snap', text='Selection to Current Frame').type", "'CFRA'"),
                    ("pie.operator('nla.snap', text='Selection to Nearest Frame').type", "'NEAREST_FRAME'"),
                    ("pie.operator('nla.snap', text='Selection to Nearest Second').type", "'NEAREST_SECOND'"),
                    ("pie.operator('nla.snap', text='Selection to Nearest Marker').type", "'NEAREST_MARKER'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "nla.snap", "Selection to Current Frame", "CFRA", "Selection to Nearest Frame",
                    "NEAREST_FRAME", "Selection to Nearest Second", "NEAREST_SECOND",
                    "Selection to Nearest Marker", "NEAREST_MARKER",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_view_pie", bases: &[
            "Menu",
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
                owner: "NLA_MT_view_pie", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator",
                    "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.view_all", text: "", icon: "", args: "('nla.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.view_selected", text: "", icon: "ZOOM_SELECTED", args: "('nla.view_selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "nla.view_frame", text: "", icon: "", args: "('nla.view_frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "anim.scene_range_frame", text: "Frame Preview Range", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "anim.scene_range_frame", text: "Frame Scene Range", icon: "", args: "('anim.scene_range_frame', text='Frame Scene Range')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "nla.view_all", "nla.view_selected", "ZOOM_SELECTED", "nla.view_frame",
                    "anim.scene_range_frame", "Frame Preview Range", "Frame Scene Range",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "NLA",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'NLA'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_exit", text: "Stop Editing Stashed Action", icon: "", args: "('nla.tweakmode_exit', text='Stop Editing Stashed Action')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_exit", text: "Stop Tweaking Strip Actions", icon: "", args: "('nla.tweakmode_exit', text='Stop Tweaking Strip Actions')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Editing Stashed Action", icon: "", args: "('nla.tweakmode_enter', text='Start Editing Stashed Action')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Tweaking Strip Actions (Full Stack)", icon: "", args: "('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Full Stack)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tweakmode_enter", text: "Start Tweaking Strip Actions (Lower Stack)", icon: "", args: "('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Lower Stack)')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.duplicate_move", text: "", icon: "DUPLICATE", args: "('nla.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.duplicate_linked_move", text: "", icon: "", args: "('nla.duplicate_linked_move')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename Active Strip...", icon: "", args: "('wm.call_panel', text='Rename Active Strip...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.meta_add", text: "", icon: "", args: "('nla.meta_add')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.meta_remove", text: "", icon: "", args: "('nla.meta_remove')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.swap", text: "", icon: "", args: "('nla.swap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "nla.snap", text: "Snap", icon: "", args: "('nla.snap', 'type', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.split", text: "", icon: "", args: "('nla.split')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.delete", text: "", icon: "X", args: "('nla.delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("scene", "context.scene"),
                    ("layout.operator('nla.tweakmode_exit', text='Stop Editing Stashed Action').isolate_action", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Editing Stashed Action').isolate_action", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Full Stack)').use_upper_stack_evaluation", "True"),
                    ("layout.operator('nla.tweakmode_enter', text='Start Tweaking Strip Actions (Lower Stack)').use_upper_stack_evaluation", "False"),
                    ("props", "layout.operator('wm.call_panel', text='Rename Active Strip...')"),
                    ("props.name", "'TOPBAR_PT_name'"), ("props.keep_open", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "nla.tweakmode_exit", "Stop Editing Stashed Action", "Stop Tweaking Strip Actions",
                    "nla.tweakmode_enter", "Start Editing Stashed Action",
                    "Start Tweaking Strip Actions (Full Stack)", "Start Tweaking Strip Actions (Lower Stack)",
                    "nla.duplicate_move", "DUPLICATE", "nla.duplicate_linked_move", "wm.call_panel",
                    "Rename Active Strip...", "TOPBAR_PT_name", "nla.meta_add", "nla.meta_remove", "nla.swap",
                    "nla.snap", "type", "Snap", "nla.split", "nla.delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "NLA_MT_channel_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "NLA Tracks",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'NLA Tracks'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NLA_MT_channel_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_add", text: "Add Track", icon: "", args: "('nla.tracks_add', text='Add Track')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_add", text: "Add Track Above Selected", icon: "", args: "('nla.tracks_add', text='Add Track Above Selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_move", text: "Track Ordering", icon: "", args: "('anim.channels_move', 'direction', text='Track Ordering')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_clean_empty", text: "", icon: "", args: "('anim.channels_clean_empty')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "nla.tracks_delete", text: "", icon: "X", args: "('nla.tracks_delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('nla.tracks_add', text='Add Track').above_selected", "False"),
                    ("layout.operator('nla.tracks_add', text='Add Track Above Selected').above_selected", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "nla.tracks_add", "Add Track", "Add Track Above Selected", "anim.channels_move",
                    "direction", "Track Ordering", "anim.channels_clean_empty", "nla.tracks_delete", "X",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 18);
        assert_eq!(REGISTERED_CLASSES.len(), 18);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "NLA_HT_header");
        assert!(is_registered("NLA_HT_header"));
        assert_eq!(layout_node_count(), 146);
        assert!(layout_operator_targets().contains(&"nla.view_selected"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("NLA_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "NLA_EDITOR");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("NLA_HT_header").is_some());
        assert!(!classes_in_space("NLA_EDITOR").is_empty());
    }

    #[test]
    fn nla_logic() {
        assert!(!snapping_shows_absolute("MARKER"));
        assert!(snapping_shows_absolute("FRAME"));
        assert!(action_panel_poll(true, "CLIP", true));
        assert!(!action_panel_poll(true, "SOUND", true));
        assert!(!action_panel_poll(false, "CLIP", true));
        assert_eq!(editor_menus(false).len(), 5);
        assert!(editor_menus(true).contains(&"NLA_MT_marker"));
    }
}
