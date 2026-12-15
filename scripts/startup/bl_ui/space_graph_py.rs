//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_graph.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_graph.py";
pub const ORIGINAL_LINES: u32 = 622;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy F-curve/driver objects not modelled";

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


/// Sections drawn by the drivers-editor footer, in order. Nothing is drawn
/// without an editable F-curve carrying a driver.
pub fn driver_footer_sections(
    has_fcurve: bool,
    has_driver: bool,
    variable_count: usize,
    driver_type: &str,
    has_expression: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !has_fcurve || !has_driver {
        return out;
    }
    out.push("driver");
    if variable_count > 0 {
        out.push("variables");
    }
    if driver_type == "SCRIPTED" && has_expression {
        out.push("expression");
    }
    out
}

/// Footer heading naming the driven data path.
pub fn driver_footer_label(id_name: &str, data_path: &str) -> String {
    format!("Driver: {id_name} ({data_path})")
}

pub const IMPORTS: &[&str] = &[
    "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: pgettext_iface as iface_, contexts as i18n_contexts",
    "bl_ui.space_dopesheet: DopesheetFilterPopoverBase, dopesheet_filter",
    "bl_ui.space_time: playback_controls",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "GRAPH_HT_header", "GRAPH_HT_playback_controls", "GRAPH_PT_proportional_edit", "GRAPH_MT_editor_menus",
    "GRAPH_MT_view", "GRAPH_MT_select", "GRAPH_MT_marker", "GRAPH_MT_channel", "GRAPH_MT_key",
    "GRAPH_MT_key_density", "GRAPH_MT_key_transform", "GRAPH_MT_key_snap", "GRAPH_MT_key_smoothing",
    "GRAPH_MT_key_blending", "GRAPH_MT_delete", "GRAPH_MT_context_menu", "GRAPH_MT_pivot_pie",
    "GRAPH_MT_snap_pie", "GRAPH_MT_view_pie", "GRAPH_PT_filters", "GRAPH_PT_snapping",
    "GRAPH_PT_driver_snapping",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "GRAPH_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "GRAPH_MT_editor_menus.draw_collapsible", "layout.row",
                    "row.prop", "row.row", "sub.prop", "layout.separator_spacer", "dopesheet_filter",
                    "layout.row", "row.operator", "row.operator", "layout.popover", "layout.prop",
                    "layout.row", "row.prop", "row.row", "sub.popover", "row.prop", "row.row", "sub.popover",
                    "layout.row", "row.prop", "row.row", "sub.prop_with_popover",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "use_normalization", text: "Normalize", icon: "NORMALIZE_FCURVES", args: "(st, 'use_normalization', icon='NORMALIZE_FCURVES', text='Normalize', toggle=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "st.use_normalization", text: "", icon: "", args: "st.use_normalization" },
                    LayoutNode { kind: "prop", receiver: "sub <- st", target: "use_auto_normalization", text: "", icon: "FILE_REFRESH", args: "(st, 'use_auto_normalization', icon='FILE_REFRESH', text='', toggle=True)" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "graph.ghost_curves_clear", text: "", icon: "X", args: "('graph.ghost_curves_clear', text='', icon='X')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "graph.ghost_curves_create", text: "", icon: "FCURVE_SNAPSHOT", args: "('graph.ghost_curves_create', text='', icon='FCURVE_SNAPSHOT')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "GRAPH_PT_filters", text: "", icon: "FILTER", args: "(panel='GRAPH_PT_filters', text='', icon='FILTER')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "pivot_point", text: "", icon: "", args: "(st, 'pivot_point', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_driver", text: "", icon: "", args: "(tool_settings, 'use_snap_driver', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "GRAPH_PT_driver_snapping", text: "", icon: "", args: "(panel='GRAPH_PT_driver_snapping', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_anim", text: "", icon: "", args: "(tool_settings, 'use_snap_anim', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "GRAPH_PT_snapping", text: "", icon: "", args: "(panel='GRAPH_PT_snapping', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_proportional_fcurve", text: "", icon: "", args: "(tool_settings, 'use_proportional_fcurve', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "tool_settings.use_proportional_fcurve", text: "", icon: "", args: "tool_settings.use_proportional_fcurve" },
                    LayoutNode { kind: "prop_with_popover", receiver: "sub <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', text='', icon_only=True, panel='GRAPH_PT_proportional_edit')" },
                ],
                checks: &[
                    ("context.space_data.mode", "Eq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("st", "context.space_data"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub.active", "st.use_normalization"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "tool_settings.use_proportional_fcurve"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "use_normalization", "NORMALIZE_FCURVES", "Normalize", "use_auto_normalization",
                    "FILE_REFRESH", "", "graph.ghost_curves_clear", "X", "graph.ghost_curves_create",
                    "FCURVE_SNAPSHOT", "GRAPH_PT_filters", "FILTER", "pivot_point", "DRIVERS",
                    "use_snap_driver", "GRAPH_PT_driver_snapping", "use_snap_anim", "GRAPH_PT_snapping",
                    "use_proportional_fcurve", "proportional_edit_falloff", "GRAPH_PT_proportional_edit",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_HT_playback_controls", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "FOOTER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"), ("bl_region_type", "'FOOTER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_HT_playback_controls", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "drivers_editor_footer", "playback_controls",
                ],
                layout: &[],
                checks: &[
                    ("context.space_data.mode", "Eq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("is_drivers_editor", "context.space_data.mode == 'DRIVERS'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "DRIVERS",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_PT_proportional_edit", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Proportional Editing",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Proportional Editing'"), ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_PT_proportional_edit", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "tool_settings.use_proportional_fcurve", text: "", icon: "", args: "tool_settings.use_proportional_fcurve" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_size", text: "", icon: "", args: "(tool_settings, 'proportional_size')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("col", "layout.column()"), ("col.active", "tool_settings.use_proportional_fcurve"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "proportional_edit_falloff", "proportional_size",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_PT_filters", bases: &[
            "DopesheetFilterPopoverBase", "Panel",
        ],
        bl_idname: "",
        bl_label: "Filters",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Filters'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_PT_filters", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "DopesheetFilterPopoverBase.draw_generic_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_search_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_standard_filters", "layout.separator", "layout.column",
                    "col.label", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Drivers:", icon: "", args: "(text='Drivers:')" },
                    LayoutNode { kind: "prop", receiver: "col <- st.dopesheet", target: "show_driver_fallback_as_error", text: "", icon: "", args: "(st.dopesheet, 'show_driver_fallback_as_error')" },
                ],
                checks: &[
                    ("st.mode", "Eq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "DRIVERS", "Drivers:", "show_driver_fallback_as_error",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_PT_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Snapping",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_PT_snapping", name: "draw",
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
        name: "GRAPH_PT_driver_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Snapping",
        bl_space_type: "GRAPH_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'GRAPH_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_PT_driver_snapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "use_snap_driver_absolute", text: "", icon: "", args: "(tool_settings, 'use_snap_driver_absolute')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column()"),
                    ("tool_settings", "context.tool_settings"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_snap_driver_absolute",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "GRAPH_MT_editor_menus",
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
            ("bl_idname", "'GRAPH_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_view", text: "", icon: "", args: "('GRAPH_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_select", text: "", icon: "", args: "('GRAPH_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_marker", text: "", icon: "", args: "('GRAPH_MT_marker')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_channel", text: "", icon: "", args: "('GRAPH_MT_channel')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key", text: "", icon: "", args: "('GRAPH_MT_key')" },
                ],
                checks: &[
                    ("st.mode", "NotEq 'DRIVERS'"),
                ],
                assignments: &[
                    ("st", "context.space_data"), ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "GRAPH_MT_view", "GRAPH_MT_select", "DRIVERS", "GRAPH_MT_marker", "GRAPH_MT_channel",
                    "GRAPH_MT_key",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_view", bases: &[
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
                owner: "GRAPH_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.prop", "layout.prop",
                    "layout.prop", "layout.prop", "layout.separator", "layout.prop", "layout.prop",
                    "layout.prop", "layout.prop", "layout.separator", "layout.prop", "layout.prop",
                    "layout.prop", "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "", icon: "", args: "(st, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_hud", text: "", icon: "", args: "(st, 'show_region_hud')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_channels", text: "", icon: "", args: "(st, 'show_region_channels')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_footer", text: "Playback Controls", icon: "", args: "(st, 'show_region_footer', text='Playback Controls')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.view_selected", text: "", icon: "", args: "('graph.view_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.view_all", text: "", icon: "", args: "('graph.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.local_view", text: "", icon: "", args: "('graph.local_view')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Preview Range", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Scene Range", icon: "", args: "('anim.scene_range_frame', text='Frame Scene Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.view_frame", text: "", icon: "", args: "('graph.view_frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_realtime_update", text: "", icon: "", args: "(st, 'use_realtime_update')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_sliders", text: "", icon: "", args: "(st, 'show_sliders')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_auto_merge_keyframes", text: "", icon: "", args: "(st, 'use_auto_merge_keyframes')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_auto_lock_translation_axis", text: "", icon: "", args: "(st, 'use_auto_lock_translation_axis')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_markers", text: "", icon: "", args: "(st, 'show_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_cursor", text: "", icon: "", args: "(st, 'show_cursor')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_seconds", text: "", icon: "", args: "(st, 'show_seconds')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_locked_time", text: "", icon: "", args: "(st, 'show_locked_time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_extrapolation", text: "", icon: "", args: "(st, 'show_extrapolation')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_handles", text: "", icon: "", args: "(st, 'show_handles')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_only_selected_keyframe_handles", text: "", icon: "", args: "(st, 'use_only_selected_keyframe_handles')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_set", text: "", icon: "", args: "('anim.previewrange_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_clear", text: "", icon: "", args: "('anim.previewrange_clear')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.previewrange_set", text: "", icon: "", args: "('graph.previewrange_set')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_enum", text: "Toggle Dope Sheet", icon: "", args: "('wm.context_set_enum', text='Toggle Dope Sheet')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("st.mode", "NotEq 'DRIVERS'"), ("st.mode", "NotEq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("props", "layout.operator('wm.context_set_enum', text='Toggle Dope Sheet')"),
                    ("props.data_path", "'area.type'"), ("props.value", "'DOPESHEET_EDITOR'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "show_region_ui", "show_region_hud", "show_region_channels", "DRIVERS",
                    "show_region_footer", "Playback Controls", "graph.view_selected", "graph.view_all",
                    "graph.local_view", "anim.scene_range_frame", "Frame Preview Range", "Frame Scene Range",
                    "graph.view_frame", "use_realtime_update", "show_sliders", "use_auto_merge_keyframes",
                    "use_auto_lock_translation_axis", "show_markers", "show_cursor", "show_seconds",
                    "show_locked_time", "show_extrapolation", "show_handles",
                    "use_only_selected_keyframe_handles", "anim.previewrange_set", "anim.previewrange_clear",
                    "graph.previewrange_set", "wm.context_set_enum", "Toggle Dope Sheet", "area.type",
                    "DOPESHEET_EDITOR", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_select", bases: &[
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
                owner: "GRAPH_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_all", text: "All", icon: "", args: "('graph.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_all", text: "None", icon: "", args: "('graph.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_all", text: "Invert", icon: "", args: "('graph.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_box", text: "Box Select (Include Handles)", icon: "", args: "('graph.select_box', text='Box Select (Include Handles)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_box", text: "Box Select (Axis Range)", icon: "", args: "('graph.select_box', text='Box Select (Axis Range)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_box", text: "", icon: "", args: "('graph.select_box')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_circle", text: "", icon: "", args: "('graph.select_circle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.select_lasso", text: "", icon: "", args: "('graph.select_lasso', 'mode')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_more", text: "More", icon: "", args: "('graph.select_more', text='More')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_less", text: "Less", icon: "", args: "('graph.select_less', text='Less')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_linked", text: "", icon: "", args: "('graph.select_linked')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_column", text: "Columns on Selected Keys", icon: "", args: "('graph.select_column', text='Columns on Selected Keys')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_column", text: "Column on Current Frame", icon: "", args: "('graph.select_column', text='Column on Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_column", text: "Columns on Selected Markers", icon: "", args: "('graph.select_column', text='Columns on Selected Markers')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_column", text: "Between Selected Markers", icon: "", args: "('graph.select_column', text='Between Selected Markers')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_leftright", text: "Before Current Frame", icon: "", args: "('graph.select_leftright', text='Before Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_leftright", text: "After Current Frame", icon: "", args: "('graph.select_leftright', text='After Current Frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_key_handles", text: "Select Handles", icon: "", args: "('graph.select_key_handles', text='Select Handles')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.select_key_handles", text: "Select Key", icon: "", args: "('graph.select_key_handles', text='Select Key')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('graph.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('graph.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('graph.select_all', text='Invert').action", "'INVERT'"),
                    ("props", "layout.operator('graph.select_box', text='Box Select (Axis Range)')"),
                    ("props.axis_range", "True"), ("props", "layout.operator('graph.select_box')"),
                    ("props.include_handles", "False"),
                    ("layout.operator('graph.select_column', text='Columns on Selected Keys').mode", "'KEYS'"),
                    ("layout.operator('graph.select_column', text='Column on Current Frame').mode", "'CFRA'"),
                    ("layout.operator('graph.select_column', text='Columns on Selected Markers').mode", "'MARKERS_COLUMN'"),
                    ("layout.operator('graph.select_column', text='Between Selected Markers').mode", "'MARKERS_BETWEEN'"),
                    ("props", "layout.operator('graph.select_leftright', text='Before Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'LEFT'"),
                    ("props", "layout.operator('graph.select_leftright', text='After Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'RIGHT'"),
                    ("props", "layout.operator('graph.select_key_handles', text='Select Handles')"),
                    ("props.left_handle_action", "'SELECT'"), ("props.right_handle_action", "'SELECT'"),
                    ("props.key_action", "'KEEP'"),
                    ("props", "layout.operator('graph.select_key_handles', text='Select Key')"),
                    ("props.left_handle_action", "'DESELECT'"), ("props.right_handle_action", "'DESELECT'"),
                    ("props.key_action", "'SELECT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "graph.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "graph.select_box", "Box Select (Include Handles)", "Box Select (Axis Range)",
                    "graph.select_circle", "graph.select_lasso", "mode", "graph.select_more", "More",
                    "graph.select_less", "Less", "graph.select_linked", "graph.select_column",
                    "Columns on Selected Keys", "KEYS", "Column on Current Frame", "CFRA",
                    "Columns on Selected Markers", "MARKERS_COLUMN", "Between Selected Markers",
                    "MARKERS_BETWEEN", "graph.select_leftright", "Before Current Frame", "LEFT",
                    "After Current Frame", "RIGHT", "graph.select_key_handles", "Select Handles", "KEEP",
                    "Select Key",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_marker", bases: &[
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
                owner: "GRAPH_MT_marker", name: "draw",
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
        name: "GRAPH_MT_channel", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Channel",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Channel'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_channel", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator",
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_CHANNELS'", text: "", icon: "", args: "'INVOKE_REGION_CHANNELS'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_view_selected", text: "", icon: "", args: "('anim.channels_view_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_group", text: "Group Channels...", icon: "", args: "('anim.channels_group', text='Group Channels...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_ungroup", text: "", icon: "", args: "('anim.channels_ungroup')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_setting_toggle", text: "", icon: "", args: "('anim.channels_setting_toggle', 'type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_setting_enable", text: "", icon: "", args: "('anim.channels_setting_enable', 'type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_setting_disable", text: "", icon: "", args: "('anim.channels_setting_disable', 'type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_editable_toggle", text: "", icon: "", args: "('anim.channels_editable_toggle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.extrapolation_type", text: "Extrapolation Mode", icon: "", args: "('graph.extrapolation_type', 'type', text='Extrapolation Mode')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "operator_context", text: "", icon: "", args: "operator_context" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.fmodifier_add", text: "", icon: "", args: "('graph.fmodifier_add', 'type')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.fmodifier_delete", text: "Delete F-Curve Modifiers", icon: "", args: "('graph.fmodifier_delete', text='Delete F-Curve Modifiers')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.hide", text: "Hide Selected Curves", icon: "", args: "('graph.hide', text='Hide Selected Curves')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.hide", text: "Hide Unselected Curves", icon: "", args: "('graph.hide', text='Hide Unselected Curves')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.reveal", text: "", icon: "", args: "('graph.reveal')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_expand", text: "", icon: "", args: "('anim.channels_expand')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_collapse", text: "", icon: "", args: "('anim.channels_collapse')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_move", text: "Move Channels", icon: "", args: "('anim.channels_move', 'direction', text='Move Channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_fcurves_enable", text: "", icon: "", args: "('anim.channels_fcurves_enable')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.keys_to_samples", text: "", icon: "", args: "('graph.keys_to_samples')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.samples_to_keys", text: "", icon: "", args: "('graph.samples_to_keys')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.sound_to_samples", text: "", icon: "", args: "('graph.sound_to_samples')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_bake", text: "", icon: "", args: "('anim.channels_bake')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.euler_filter", text: "Discontinuity (Euler) Filter", icon: "", args: "('graph.euler_filter', text='Discontinuity (Euler) Filter')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.driver_delete_invalid", text: "", icon: "", args: "('graph.driver_delete_invalid')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_delete", text: "", icon: "X", args: "('anim.channels_delete', icon='X')" },
                ],
                checks: &[
                    ("context.space_data.mode", "Eq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("operator_context", "layout.operator_context"),
                    ("layout.operator_context", "'INVOKE_REGION_CHANNELS'"),
                    ("layout.operator_context", "operator_context"),
                    ("layout.operator_menu_enum('graph.fmodifier_add', 'type').only_active", "False"),
                    ("layout.operator('graph.hide', text='Hide Selected Curves').unselected", "False"),
                    ("layout.operator('graph.hide', text='Hide Unselected Curves').unselected", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_CHANNELS", "anim.channels_view_selected", "anim.channels_group",
                    "Group Channels...", "anim.channels_ungroup", "anim.channels_setting_toggle", "type",
                    "anim.channels_setting_enable", "anim.channels_setting_disable",
                    "anim.channels_editable_toggle", "graph.extrapolation_type", "Extrapolation Mode",
                    "graph.fmodifier_add", "graph.fmodifier_delete", "Delete F-Curve Modifiers", "graph.hide",
                    "Hide Selected Curves", "Hide Unselected Curves", "graph.reveal", "anim.channels_expand",
                    "anim.channels_collapse", "anim.channels_move", "direction", "Move Channels",
                    "anim.channels_fcurves_enable", "graph.keys_to_samples", "graph.samples_to_keys",
                    "graph.sound_to_samples", "anim.channels_bake", "graph.euler_filter",
                    "Discontinuity (Euler) Filter", "DRIVERS", "graph.driver_delete_invalid",
                    "anim.channels_delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key_density", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Density",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Density'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_key_density", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "_bl_ui_utils.layout: operator_context",
                ],
                calls: &[
                    "layout.operator", "operator_context", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.decimate", text: "Decimate (Ratio)", icon: "", args: "('graph.decimate', text='Decimate (Ratio)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.decimate", text: "Decimate (Allowed Change)", icon: "", args: "('graph.decimate', text='Decimate (Allowed Change)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.bake_keys", text: "", icon: "", args: "('graph.bake_keys')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.clean", text: "", icon: "", args: "('graph.clean')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('graph.decimate', text='Decimate (Ratio)').mode", "'RATIO'"),
                    ("layout.operator('graph.decimate', text='Decimate (Allowed Change)').mode", "'ERROR'"),
                    ("layout.operator('graph.clean').channels", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "With",
                ],
                nested: &[],
                strings: &[
                    "graph.decimate", "Decimate (Ratio)", "RATIO", "EXEC_REGION_WIN",
                    "Decimate (Allowed Change)", "ERROR", "graph.bake_keys", "graph.clean",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key_blending", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Blend",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Blend'"), ("bl_translation_context", "i18n_contexts.operator_default"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_key_blending", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.breakdown", text: "Breakdown", icon: "", args: "('graph.breakdown', text='Breakdown')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.blend_to_neighbor", text: "Blend to Neighbor", icon: "", args: "('graph.blend_to_neighbor', text='Blend to Neighbor')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.blend_to_default", text: "Blend to Default Value", icon: "", args: "('graph.blend_to_default', text='Blend to Default Value')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.ease", text: "Ease", icon: "", args: "('graph.ease', text='Ease')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.blend_offset", text: "Blend Offset", icon: "", args: "('graph.blend_offset', text='Blend Offset')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.blend_to_ease", text: "Blend to Ease", icon: "", args: "('graph.blend_to_ease', text='Blend to Ease')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.match_slope", text: "Match Slope", icon: "", args: "('graph.match_slope', text='Match Slope')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.push_pull", text: "Push Pull", icon: "", args: "('graph.push_pull', text='Push Pull')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.shear", text: "Shear Keys", icon: "", args: "('graph.shear', text='Shear Keys')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.scale_average", text: "Scale Average", icon: "", args: "('graph.scale_average', text='Scale Average')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.scale_from_neighbor", text: "Scale from Neighbor", icon: "", args: "('graph.scale_from_neighbor', text='Scale from Neighbor')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.time_offset", text: "Time Offset", icon: "", args: "('graph.time_offset', text='Time Offset')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "graph.breakdown", "Breakdown", "graph.blend_to_neighbor",
                    "Blend to Neighbor", "graph.blend_to_default", "Blend to Default Value", "graph.ease",
                    "Ease", "graph.blend_offset", "Blend Offset", "graph.blend_to_ease", "Blend to Ease",
                    "graph.match_slope", "Match Slope", "graph.push_pull", "Push Pull", "graph.shear",
                    "Shear Keys", "graph.scale_average", "Scale Average", "graph.scale_from_neighbor",
                    "Scale from Neighbor", "graph.time_offset", "Time Offset",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key_smoothing", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Smooth",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Smooth'"), ("bl_translation_context", "i18n_contexts.operator_default"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_key_smoothing", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.gaussian_smooth", text: "Smooth (Gaussian)", icon: "", args: "('graph.gaussian_smooth', text='Smooth (Gaussian)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.smooth", text: "Smooth (Legacy)", icon: "", args: "('graph.smooth', text='Smooth (Legacy)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.butterworth_smooth", text: "", icon: "", args: "('graph.butterworth_smooth')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "graph.gaussian_smooth", "Smooth (Gaussian)", "graph.smooth",
                    "Smooth (Legacy)", "graph.butterworth_smooth",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Key",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Key'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_key", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.operator_menu_enum", "layout.menu", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator_menu_enum", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.separator", "layout.menu", "layout.menu",
                    "layout.menu", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key_transform", text: "Transform", icon: "", args: "('GRAPH_MT_key_transform', text='Transform')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.mirror", text: "Mirror", icon: "", args: "('graph.mirror', 'type', text='Mirror')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key_snap", text: "Snap", icon: "", args: "('GRAPH_MT_key_snap', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.frame_jump", text: "Jump to Selected", icon: "", args: "('graph.frame_jump', text='Jump to Selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.copy", text: "Copy", icon: "COPYDOWN", args: "('graph.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.paste", text: "Paste", icon: "PASTEDOWN", args: "('graph.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.paste", text: "Paste Flipped", icon: "PASTEFLIPDOWN", args: "('graph.paste', text='Paste Flipped', icon='PASTEFLIPDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.keyframe_insert", text: "Insert Keyframes", icon: "", args: "('graph.keyframe_insert', 'type', text='Insert Keyframes')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.duplicate_move", text: "", icon: "DUPLICATE", args: "('graph.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.handle_type", text: "Handle Type", icon: "", args: "('graph.handle_type', 'type', text='Handle Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.interpolation_type", text: "Interpolation Mode", icon: "", args: "('graph.interpolation_type', 'type', text='Interpolation Mode')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.easing_type", text: "Easing Type", icon: "", args: "('graph.easing_type', 'type', text='Easing Type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key_density", text: "", icon: "", args: "('GRAPH_MT_key_density')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key_blending", text: "", icon: "", args: "('GRAPH_MT_key_blending')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "GRAPH_MT_key_smoothing", text: "", icon: "", args: "('GRAPH_MT_key_smoothing')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.delete", text: "Delete", icon: "X", args: "('graph.delete', text='Delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('graph.paste', text='Paste Flipped', icon='PASTEFLIPDOWN').flipped", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "GRAPH_MT_key_transform", "Transform", "graph.mirror", "type", "Mirror",
                    "GRAPH_MT_key_snap", "Snap", "graph.frame_jump", "Jump to Selected", "graph.copy", "Copy",
                    "COPYDOWN", "graph.paste", "Paste", "PASTEDOWN", "Paste Flipped", "PASTEFLIPDOWN",
                    "graph.keyframe_insert", "Insert Keyframes", "graph.duplicate_move", "DUPLICATE",
                    "graph.handle_type", "Handle Type", "graph.interpolation_type", "Interpolation Mode",
                    "graph.easing_type", "Easing Type", "GRAPH_MT_key_density", "GRAPH_MT_key_blending",
                    "GRAPH_MT_key_smoothing", "graph.delete", "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key_transform", bases: &[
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
                owner: "GRAPH_MT_key_transform", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.translate", text: "Move", icon: "", args: "('transform.translate', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Extend", icon: "", args: "('transform.transform', text='Extend')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.rotate", text: "Rotate", icon: "", args: "('transform.rotate', text='Rotate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.resize", text: "Scale", icon: "", args: "('transform.resize', text='Scale')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('transform.transform', text='Extend').mode", "'TIME_EXTEND'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "transform.translate", "Move", "transform.transform", "Extend", "TIME_EXTEND",
                    "transform.rotate", "Rotate", "transform.resize", "Scale",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_key_snap", bases: &[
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
                owner: "GRAPH_MT_key_snap", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Selection to Current Frame", icon: "", args: "('graph.snap', text='Selection to Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Selection to Cursor Value", icon: "", args: "('graph.snap', text='Selection to Cursor Value')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Selection to Nearest Frame", icon: "", args: "('graph.snap', text='Selection to Nearest Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Selection to Nearest Second", icon: "", args: "('graph.snap', text='Selection to Nearest Second')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Selection to Nearest Marker", icon: "", args: "('graph.snap', text='Selection to Nearest Marker')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap", text: "Flatten Handles", icon: "", args: "('graph.snap', text='Flatten Handles')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.equalize_handles", text: "Equalize Handles", icon: "", args: "('graph.equalize_handles', text='Equalize Handles')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.frame_jump", text: "Cursor to Selection", icon: "", args: "('graph.frame_jump', text='Cursor to Selection')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.snap_cursor_value", text: "Cursor Value to Selection", icon: "", args: "('graph.snap_cursor_value', text='Cursor Value to Selection')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('graph.snap', text='Selection to Current Frame').type", "'CFRA'"),
                    ("layout.operator('graph.snap', text='Selection to Cursor Value').type", "'VALUE'"),
                    ("layout.operator('graph.snap', text='Selection to Nearest Frame').type", "'NEAREST_FRAME'"),
                    ("layout.operator('graph.snap', text='Selection to Nearest Second').type", "'NEAREST_SECOND'"),
                    ("layout.operator('graph.snap', text='Selection to Nearest Marker').type", "'NEAREST_MARKER'"),
                    ("layout.operator('graph.snap', text='Flatten Handles').type", "'HORIZONTAL'"),
                    ("layout.operator('graph.equalize_handles', text='Equalize Handles').side", "'BOTH'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "graph.snap", "Selection to Current Frame", "CFRA", "Selection to Cursor Value", "VALUE",
                    "Selection to Nearest Frame", "NEAREST_FRAME", "Selection to Nearest Second",
                    "NEAREST_SECOND", "Selection to Nearest Marker", "NEAREST_MARKER", "Flatten Handles",
                    "HORIZONTAL", "graph.equalize_handles", "Equalize Handles", "BOTH", "graph.frame_jump",
                    "Cursor to Selection", "graph.snap_cursor_value", "Cursor Value to Selection",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_view_pie", bases: &[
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
                owner: "GRAPH_MT_view_pie", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.view_all", text: "", icon: "", args: "('graph.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.view_selected", text: "", icon: "ZOOM_SELECTED", args: "('graph.view_selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.view_frame", text: "", icon: "", args: "('graph.view_frame')" },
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
                    "graph.view_all", "graph.view_selected", "ZOOM_SELECTED", "graph.view_frame",
                    "anim.scene_range_frame", "Frame Preview Range", "Frame Scene Range",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_delete", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Delete",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Delete'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_delete", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.delete", text: "", icon: "X", args: "('graph.delete', icon='X')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.clean", text: "", icon: "", args: "('graph.clean')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.clean", text: "Clean Channels", icon: "", args: "('graph.clean', text='Clean Channels')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator('graph.clean').channels", "False"),
                    ("layout.operator('graph.clean', text='Clean Channels').channels", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "graph.delete", "X", "graph.clean", "Clean Channels",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "F-Curve",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'F-Curve'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.separator",
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.separator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.copy", text: "Copy", icon: "COPYDOWN", args: "('graph.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.paste", text: "Paste", icon: "PASTEDOWN", args: "('graph.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.paste", text: "Paste Flipped", icon: "PASTEFLIPDOWN", args: "('graph.paste', text='Paste Flipped', icon='PASTEFLIPDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.keyframe_insert", text: "", icon: "", args: "('graph.keyframe_insert')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.duplicate_move", text: "", icon: "DUPLICATE", args: "('graph.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.handle_type", text: "Handle Type", icon: "", args: "('graph.handle_type', 'type', text='Handle Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.interpolation_type", text: "Interpolation Mode", icon: "", args: "('graph.interpolation_type', 'type', text='Interpolation Mode')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.easing_type", text: "Easing Type", icon: "", args: "('graph.easing_type', 'type', text='Easing Type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.mirror", text: "Mirror", icon: "", args: "('graph.mirror', 'type', text='Mirror')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.snap", text: "Snap", icon: "", args: "('graph.snap', 'type', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.delete", text: "", icon: "X", args: "('graph.delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator('graph.paste', text='Paste Flipped', icon='PASTEFLIPDOWN').flipped", "True"),
                    ("layout.operator('graph.keyframe_insert').type", "'SEL'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "graph.copy", "Copy", "COPYDOWN", "graph.paste", "Paste", "PASTEDOWN",
                    "Paste Flipped", "PASTEFLIPDOWN", "graph.keyframe_insert", "SEL", "graph.duplicate_move",
                    "DUPLICATE", "graph.handle_type", "type", "Handle Type", "graph.interpolation_type",
                    "Interpolation Mode", "graph.easing_type", "Easing Type", "graph.mirror", "Mirror",
                    "graph.snap", "Snap", "EXEC_REGION_WIN", "graph.delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_pivot_pie", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Pivot Point",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Pivot Point'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GRAPH_MT_pivot_pie", name: "draw",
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
                    LayoutNode { kind: "prop_enum", receiver: "pie <- context.space_data", target: "pivot_point", text: "", icon: "", args: "(context.space_data, 'pivot_point', value='BOUNDING_BOX_CENTER')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- context.space_data", target: "pivot_point", text: "", icon: "", args: "(context.space_data, 'pivot_point', value='CURSOR')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- context.space_data", target: "pivot_point", text: "", icon: "", args: "(context.space_data, 'pivot_point', value='INDIVIDUAL_ORIGINS')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "pivot_point", "BOUNDING_BOX_CENTER", "CURSOR", "INDIVIDUAL_ORIGINS",
                ],
            },
        ],
    },
    ClassDef {
        name: "GRAPH_MT_snap_pie", bases: &[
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
                owner: "GRAPH_MT_snap_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator",
                    "pie.operator", "pie.operator", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Selection to Current Frame", icon: "", args: "('graph.snap', text='Selection to Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Selection to Cursor Value", icon: "", args: "('graph.snap', text='Selection to Cursor Value')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Selection to Nearest Frame", icon: "", args: "('graph.snap', text='Selection to Nearest Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Selection to Nearest Second", icon: "", args: "('graph.snap', text='Selection to Nearest Second')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Selection to Nearest Marker", icon: "", args: "('graph.snap', text='Selection to Nearest Marker')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap", text: "Flatten Handles", icon: "", args: "('graph.snap', text='Flatten Handles')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.frame_jump", text: "Cursor to Selection", icon: "", args: "('graph.frame_jump', text='Cursor to Selection')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "graph.snap_cursor_value", text: "Cursor Value to Selection", icon: "", args: "('graph.snap_cursor_value', text='Cursor Value to Selection')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("pie.operator('graph.snap', text='Selection to Current Frame').type", "'CFRA'"),
                    ("pie.operator('graph.snap', text='Selection to Cursor Value').type", "'VALUE'"),
                    ("pie.operator('graph.snap', text='Selection to Nearest Frame').type", "'NEAREST_FRAME'"),
                    ("pie.operator('graph.snap', text='Selection to Nearest Second').type", "'NEAREST_SECOND'"),
                    ("pie.operator('graph.snap', text='Selection to Nearest Marker').type", "'NEAREST_MARKER'"),
                    ("pie.operator('graph.snap', text='Flatten Handles').type", "'HORIZONTAL'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "graph.snap", "Selection to Current Frame", "CFRA", "Selection to Cursor Value", "VALUE",
                    "Selection to Nearest Frame", "NEAREST_FRAME", "Selection to Nearest Second",
                    "NEAREST_SECOND", "Selection to Nearest Marker", "NEAREST_MARKER", "Flatten Handles",
                    "HORIZONTAL", "graph.frame_jump", "Cursor to Selection", "graph.snap_cursor_value",
                    "Cursor Value to Selection",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "drivers_editor_footer",
        args: &[
            "layout", "context",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "layout.separator_spacer", "layout.label", "iface_().format", "iface_", "layout.separator",
            "layout.label", "iface_().format", "iface_", "len", "layout.separator", "layout.label",
            "iface_().format", "iface_",
        ],
        layout: &[
            LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "iface_('Driver: {:s} ({:s})').format(act_fcurve.id_data.name, act_fcurve.data_path)", icon: "", args: "(text=iface_('Driver: {:s} ({:s})').format(act_fcurve.id_data.name, act_fcurve.data_path), translate=False)" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "(type='LINE')" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "iface_('Variables: {:d}').format(len(act_driver.variables))", icon: "", args: "(text=iface_('Variables: {:d}').format(len(act_driver.variables)), translate=False)" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "(type='LINE')" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "iface_('Expression: {:s}').format(act_driver.expression)", icon: "", args: "(text=iface_('Expression: {:s}').format(act_driver.expression), translate=False)" },
        ],
        checks: &[
            ("act_driver.type", "Eq 'SCRIPTED'"),
        ],
        assignments: &[
            ("act_fcurve", "context.active_editable_fcurve"), ("act_driver", "act_fcurve.driver"),
        ],
        returns: &[
            "", "",
        ],
        control_flow: &[
            "If", "BoolOp",
        ],
        nested: &[],
        strings: &[
            "Driver: {:s} ({:s})", "LINE", "Variables: {:d}", "SCRIPTED", "Expression: {:s}",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 22);
        assert_eq!(REGISTERED_CLASSES.len(), 22);
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(CLASSES[0].name, "GRAPH_HT_header");
        assert!(is_registered("GRAPH_HT_header"));
        assert_eq!(layout_node_count(), 244);
        assert!(layout_operator_targets().contains(&"graph.ghost_curves_clear"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("GRAPH_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "GRAPH_EDITOR");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("GRAPH_HT_header").is_some());
        assert!(!classes_in_space("GRAPH_EDITOR").is_empty());
    }

    #[test]
    fn driver_footer_logic() {
        assert!(driver_footer_sections(false, true, 2, "SCRIPTED", true).is_empty());
        assert!(driver_footer_sections(true, false, 2, "SCRIPTED", true).is_empty());
        assert_eq!(driver_footer_sections(true, true, 0, "AVERAGE", true),
                   vec!["driver"]);
        assert_eq!(driver_footer_sections(true, true, 3, "SCRIPTED", true),
                   vec!["driver", "variables", "expression"]);
        assert_eq!(driver_footer_label("Cube", "location.x"),
                   "Driver: Cube (location.x)");
    }
}
