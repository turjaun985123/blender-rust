//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_sequencer.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_sequencer.py";
pub const ORIGINAL_LINES: u32 = 2206;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy sequencer strip/scene objects not modelled";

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


/// (is_sequencer_view, is_preview_view) for a sequencer space view type;
/// the combined view counts as sequencer, not preview.
pub fn space_view_types(view_type: &str) -> (bool, bool) {
    (
        matches!(view_type, "SEQUENCER" | "SEQUENCER_PREVIEW"),
        view_type == "PREVIEW",
    )
}

/// (total, non-sound) selected strip counts; no selection attribute at all
/// counts as (0, 0).
pub fn selected_strips_count(strip_types: Option<&[&str]>) -> (usize, usize) {
    match strip_types {
        None => (0, 0),
        Some(types) => (
            types.len(),
            types.iter().filter(|t| **t != "SOUND").count(),
        ),
    }
}

/// Preview panels poll in preview-bearing views with a sequencer scene.
pub fn preview_panel_poll(view_type: &str, has_sequencer_scene: bool) -> bool {
    matches!(view_type, "PREVIEW" | "SEQUENCER_PREVIEW") && has_sequencer_scene
}

/// Sequencer panels poll in sequencer-bearing views.
pub fn sequencer_panel_poll(view_type: &str) -> bool {
    matches!(view_type, "SEQUENCER" | "SEQUENCER_PREVIEW")
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: contexts as i18n_contexts, pgettext_iface as iface_",
    "bl_ui.properties_grease_pencil_common: AnnotationDataPanel, AnnotationOnionSkin",
    "bl_ui.space_toolsystem_common: ToolActivePanelHelper", "rna_prop_ui: PropertyPanel",
    "bl_ui.space_time: playback_controls",
    "bl_ui.properties_data_camera: DATA_PT_camera_display_composition_guides",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "SEQUENCER_MT_change", "SEQUENCER_HT_tool_header", "SEQUENCER_HT_header", "SEQUENCER_HT_playback_controls",
    "SEQUENCER_MT_editor_menus", "SEQUENCER_MT_range", "SEQUENCER_MT_view", "SEQUENCER_MT_preview_zoom",
    "SEQUENCER_MT_proxy", "SEQUENCER_MT_select_handle", "SEQUENCER_MT_select_channel", "SEQUENCER_MT_select",
    "SEQUENCER_MT_marker", "SEQUENCER_MT_navigation", "SEQUENCER_MT_add", "SEQUENCER_MT_add_effect",
    "SEQUENCER_MT_add_transitions", "SEQUENCER_MT_add_empty", "SEQUENCER_MT_add_clip", "SEQUENCER_MT_add_mask",
    "SEQUENCER_MT_strip_effect", "SEQUENCER_MT_strip_effect_change", "SEQUENCER_MT_strip",
    "SEQUENCER_MT_strip_transform", "SEQUENCER_MT_strip_retiming", "SEQUENCER_MT_strip_text",
    "SEQUENCER_MT_strip_show_hide", "SEQUENCER_MT_strip_animation", "SEQUENCER_MT_strip_mirror",
    "SEQUENCER_MT_strip_input", "SEQUENCER_MT_strip_lock_mute", "SEQUENCER_MT_strip_modifiers",
    "SEQUENCER_MT_image", "SEQUENCER_MT_image_transform", "SEQUENCER_MT_image_clear",
    "SEQUENCER_MT_image_apply", "SEQUENCER_MT_context_menu", "SEQUENCER_MT_preview_context_menu",
    "SEQUENCER_MT_pivot_pie", "SEQUENCER_MT_retiming", "SEQUENCER_MT_view_pie",
    "SEQUENCER_MT_preview_view_pie", "SEQUENCER_MT_modifier_add", "SEQUENCER_PT_active_tool",
    "SEQUENCER_PT_gizmo_display", "SEQUENCER_PT_overlay", "SEQUENCER_PT_preview_overlay",
    "SEQUENCER_PT_sequencer_overlay", "SEQUENCER_PT_sequencer_overlay_strips",
    "SEQUENCER_PT_sequencer_overlay_thumbnails", "SEQUENCER_PT_sequencer_overlay_waveforms",
    "SEQUENCER_PT_cache_settings", "SEQUENCER_PT_cache_view_settings", "SEQUENCER_PT_proxy_settings",
    "SEQUENCER_PT_strip_proxy", "SEQUENCER_PT_view", "SEQUENCER_PT_view_cursor", "SEQUENCER_PT_frame_overlay",
    "SEQUENCER_PT_view_safe_areas", "SEQUENCER_PT_view_safe_areas_center_cut",
    "SEQUENCER_PT_view_composition_guides", "SEQUENCER_PT_preview", "SEQUENCER_PT_annotation",
    "SEQUENCER_PT_annotation_onion", "SEQUENCER_PT_edit_mode", "SEQUENCER_PT_snapping",
    "SEQUENCER_PT_preview_snapping", "SEQUENCER_PT_sequencer_snapping",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "SEQUENCER_PT_active_tool", bases: &[
            "ToolActivePanelHelper", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Tool'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "SEQUENCER_HT_tool_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "TOOL_HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'TOOL_HEADER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_HT_tool_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.draw_tool_settings",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_HT_tool_header", name: "draw_tool_settings",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_toolsystem_common: ToolSelectPanelHelper",
                ],
                calls: &[
                    "ToolSelectPanelHelper.draw_active_tool_header",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "\n        tool = ToolSelectPanelHelper.draw_active_tool_header(context, layout)\n        tool_mode = context.mode if tool is None else tool.mode\n        ",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.prop", "SEQUENCER_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "layout.row", "row.template_ID", "layout.prop", "layout.row",
                    "row.prop", "row.popover", "layout.row", "row.prop", "row.row", "sub.popover",
                    "layout.separator_spacer", "layout.prop", "layout.prop", "layout.row", "row.prop",
                    "row.row", "sub.popover", "layout.row", "row.prop", "row.row", "sub.popover",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "view_type", text: "", icon: "", args: "(st, 'view_type', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "context.workspace", text: "", icon: "", args: "(context.workspace, 'sequencer_scene', new='scene.new_sequencer_scene')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sequencer_tool_settings", target: "pivot_point", text: "", icon: "", args: "(sequencer_tool_settings, 'pivot_point', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- sequencer_tool_settings", target: "overlap_mode", text: "", icon: "", args: "(sequencer_tool_settings, 'overlap_mode', expand=True, icon_only=True)" },
                    LayoutNode { kind: "popover", receiver: "row", target: "SEQUENCER_PT_edit_mode", text: "", icon: "", args: "(text='', panel='SEQUENCER_PT_edit_mode')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_sequencer", text: "", icon: "", args: "(tool_settings, 'use_snap_sequencer', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "SEQUENCER_PT_snapping", text: "", icon: "", args: "(panel='SEQUENCER_PT_snapping')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "display_mode", text: "", icon: "", args: "(st, 'display_mode', text='', icon_only=True)" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "preview_channels", text: "", icon: "", args: "(st, 'preview_channels', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "show_gizmo", text: "", icon: "GIZMO", args: "(st, 'show_gizmo', text='', toggle=True, icon='GIZMO')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "st.show_gizmo", text: "", icon: "", args: "st.show_gizmo" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "SEQUENCER_PT_gizmo_display", text: "", icon: "", args: "(panel='SEQUENCER_PT_gizmo_display', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "show_overlays", text: "", icon: "OVERLAY", args: "(st, 'show_overlays', text='', icon='OVERLAY')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "SEQUENCER_PT_overlay", text: "", icon: "", args: "(panel='SEQUENCER_PT_overlay', text='')" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "st.show_overlays", text: "", icon: "", args: "st.show_overlays" },
                ],
                checks: &[
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                    ("st.view_type", "Eq 'PREVIEW'"),
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("scene", "context.sequencer_scene"),
                    ("tool_settings", "scene.tool_settings if scene else None"),
                    ("sequencer_tool_settings", "tool_settings.sequencer_tool_settings if tool_settings else None"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "st.show_gizmo"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub.active", "st.show_overlays"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp", "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "view_type", "", "SEQUENCER", "SEQUENCER_PREVIEW", "sequencer_scene",
                    "scene.new_sequencer_scene", "PREVIEW", "pivot_point", "overlap_mode",
                    "SEQUENCER_PT_edit_mode", "use_snap_sequencer", "SEQUENCER_PT_snapping", "display_mode",
                    "preview_channels", "show_gizmo", "GIZMO", "SEQUENCER_PT_gizmo_display", "show_overlays",
                    "OVERLAY", "SEQUENCER_PT_overlay",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_HT_playback_controls", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "FOOTER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'FOOTER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_HT_playback_controls", name: "draw",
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
        name: "SEQUENCER_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "SEQUENCER_MT_editor_menus",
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
            ("bl_idname", "'SEQUENCER_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "_space_view_types", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_view", text: "", icon: "", args: "('SEQUENCER_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_select", text: "", icon: "", args: "('SEQUENCER_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_marker", text: "", icon: "", args: "('SEQUENCER_MT_marker')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add", text: "", icon: "", args: "('SEQUENCER_MT_add')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip", text: "", icon: "", args: "('SEQUENCER_MT_strip')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_image", text: "", icon: "", args: "('SEQUENCER_MT_image')" },
                ],
                checks: &[
                    ("st.view_type", "In {'SEQUENCER', 'PREVIEW'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("(has_sequencer, _has_preview)", "_space_view_types(st)"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "SEQUENCER_MT_view", "SEQUENCER_MT_select", "SEQUENCER_MT_marker", "SEQUENCER_MT_add",
                    "SEQUENCER_MT_strip", "SEQUENCER", "PREVIEW", "SEQUENCER_MT_image",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_gizmo_display", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Gizmos",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Gizmos'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_gizmo_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.separator", "col.column", "colsub.prop", "colsub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Viewport Gizmos", icon: "", args: "(text='Viewport Gizmos')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "st.show_gizmo", text: "", icon: "", args: "st.show_gizmo" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "colsub <- st", target: "show_gizmo_navigate", text: "Navigate", icon: "", args: "(st, 'show_gizmo_navigate', text='Navigate')" },
                    LayoutNode { kind: "prop", receiver: "colsub <- st", target: "show_gizmo_tool", text: "Active Tools", icon: "", args: "(st, 'show_gizmo_tool', text='Active Tools')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("col", "layout.column()"),
                    ("col.active", "st.show_gizmo"), ("colsub", "col.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Viewport Gizmos", "show_gizmo_navigate", "Navigate", "show_gizmo_tool", "Active Tools",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Overlays",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Overlays'"),
            ("bl_ui_units_x", "13"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_overlay", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_preview_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Preview Overlays",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_overlay'"), ("bl_label", "'Preview Overlays'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_preview_overlay", name: "poll",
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
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'} and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_preview_overlay", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column().split", "layout.column", "split.column", "col.prop", "col.prop",
                    "col.prop", "col.prop", "split.column", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "st.show_overlays and st.display_mode == 'IMAGE'", text: "", icon: "", args: "st.show_overlays and st.display_mode == 'IMAGE'" },
                    LayoutNode { kind: "split", receiver: "layout.column()", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_image_outline", text: "", icon: "", args: "(overlay_settings, 'show_image_outline')" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "show_overlay_frame", text: "Frame Overlay", icon: "", args: "(ed, 'show_overlay_frame', text='Frame Overlay')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_metadata", text: "Metadata", icon: "", args: "(overlay_settings, 'show_metadata', text='Metadata')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_annotation", text: "Annotations", icon: "", args: "(overlay_settings, 'show_annotation', text='Annotations')" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_cursor", text: "", icon: "", args: "(overlay_settings, 'show_cursor')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_safe_areas", text: "Safe Areas", icon: "", args: "(overlay_settings, 'show_safe_areas', text='Safe Areas')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_composition_guides", text: "Guides", icon: "", args: "(overlay_settings, 'show_composition_guides', text='Guides')" },
                ],
                checks: &[
                    ("st.display_mode", "Eq 'IMAGE'"),
                ],
                assignments: &[
                    ("ed", "context.sequencer_scene.sequence_editor"), ("st", "context.space_data"),
                    ("overlay_settings", "st.preview_overlay"), ("layout", "self.layout"),
                    ("layout.active", "st.show_overlays and st.display_mode == 'IMAGE'"),
                    ("split", "layout.column().split()"), ("col", "split.column()"), ("col", "split.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "IMAGE", "show_image_outline", "show_overlay_frame", "Frame Overlay", "show_metadata",
                    "Metadata", "show_annotation", "Annotations", "show_cursor", "show_safe_areas",
                    "Safe Areas", "show_composition_guides", "Guides",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_sequencer_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Sequencer Overlays",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_overlay'"), ("bl_label", "'Sequencer Overlays'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay", name: "poll",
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
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column().split", "layout.column", "split.column", "col.prop", "split.column",
                    "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "st.show_overlays", text: "", icon: "", args: "st.show_overlays" },
                    LayoutNode { kind: "split", receiver: "layout.column()", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_grid", text: "Grid", icon: "", args: "(overlay_settings, 'show_grid', text='Grid')" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- st.cache_overlay", target: "show_cache", text: "Cache", icon: "", args: "(st.cache_overlay, 'show_cache', text='Cache')" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("overlay_settings", "st.timeline_overlay"),
                    ("layout", "self.layout"), ("layout.active", "st.show_overlays"),
                    ("split", "layout.column().split()"), ("col", "split.column()"), ("col", "split.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_grid", "Grid", "show_cache", "Cache",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_sequencer_overlay_strips", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Strips",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_overlay'"), ("bl_label", "'Strips'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_strips", name: "poll",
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
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_strips", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column().split", "layout.column", "split.column", "col.prop", "col.prop",
                    "col.prop", "col.prop", "split.column", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "st.show_overlays", text: "", icon: "", args: "st.show_overlays" },
                    LayoutNode { kind: "split", receiver: "layout.column()", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_name", text: "Name", icon: "", args: "(overlay_settings, 'show_strip_name', text='Name')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_source", text: "Source", icon: "", args: "(overlay_settings, 'show_strip_source', text='Source')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_duration", text: "Duration", icon: "", args: "(overlay_settings, 'show_strip_duration', text='Duration')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_fcurves", text: "Animation Curves", icon: "", args: "(overlay_settings, 'show_fcurves', text='Animation Curves')" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_tag_color", text: "Color Tags", icon: "", args: "(overlay_settings, 'show_strip_tag_color', text='Color Tags')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_offset", text: "Offsets", icon: "", args: "(overlay_settings, 'show_strip_offset', text='Offsets')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay_settings", target: "show_strip_retiming", text: "Retiming", icon: "", args: "(overlay_settings, 'show_strip_retiming', text='Retiming')" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("overlay_settings", "st.timeline_overlay"),
                    ("layout", "self.layout"), ("layout.active", "st.show_overlays"),
                    ("split", "layout.column().split()"), ("col", "split.column()"), ("col", "split.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_strip_name", "Name", "show_strip_source", "Source", "show_strip_duration",
                    "Duration", "show_fcurves", "Animation Curves", "show_strip_tag_color", "Color Tags",
                    "show_strip_offset", "Offsets", "show_strip_retiming", "Retiming",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_sequencer_overlay_thumbnails", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Thumbnails",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_overlay'"), ("bl_label", "'Thumbnails'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_thumbnails", name: "poll",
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
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_thumbnails", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "context.space_data.show_overlays", text: "", icon: "", args: "context.space_data.show_overlays" },
                    LayoutNode { kind: "prop", receiver: "layout <- overlay_settings", target: "show_thumbnails", text: "", icon: "", args: "(overlay_settings, 'show_thumbnails', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("overlay_settings", "context.space_data.timeline_overlay"), ("layout", "self.layout"),
                    ("layout.active", "context.space_data.show_overlays"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_thumbnails", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_thumbnails", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "st.show_overlays and overlay_settings.show_thumbnails", text: "", icon: "", args: "st.show_overlays and overlay_settings.show_thumbnails" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay_settings", target: "thumbnail_display_style", text: "", icon: "", args: "(overlay_settings, 'thumbnail_display_style', expand=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("overlay_settings", "st.timeline_overlay"),
                    ("layout", "self.layout"),
                    ("layout.active", "st.show_overlays and overlay_settings.show_thumbnails"),
                    ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "thumbnail_display_style",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_sequencer_overlay_waveforms", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Waveforms",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_overlay'"), ("bl_label", "'Waveforms'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_waveforms", name: "poll",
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
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_overlay_waveforms", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row().prop", "layout.row", "layout.row", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "st.show_overlays", text: "", icon: "", args: "st.show_overlays" },
                    LayoutNode { kind: "prop", receiver: "layout.row() <- overlay_settings", target: "waveform_display_type", text: "", icon: "", args: "(overlay_settings, 'waveform_display_type', expand=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay_settings", target: "waveform_display_style", text: "", icon: "", args: "(overlay_settings, 'waveform_display_style', expand=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "overlay_settings.waveform_display_type != 'NO_WAVEFORMS'", text: "", icon: "", args: "overlay_settings.waveform_display_type != 'NO_WAVEFORMS'" },
                ],
                checks: &[
                    ("overlay_settings.waveform_display_type", "NotEq 'NO_WAVEFORMS'"),
                ],
                assignments: &[
                    ("st", "context.space_data"), ("overlay_settings", "st.timeline_overlay"),
                    ("layout", "self.layout"), ("layout.active", "st.show_overlays"), ("row", "layout.row()"),
                    ("row.active", "overlay_settings.waveform_display_type != 'NO_WAVEFORMS'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "waveform_display_type", "waveform_display_style", "NO_WAVEFORMS",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_range", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Range",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Range'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_range", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_set", text: "Set Preview Range", icon: "", args: "('anim.previewrange_set', text='Set Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.set_range_to_strips", text: "Set Preview Range to Strips", icon: "", args: "('sequencer.set_range_to_strips', text='Set Preview Range to Strips')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_clear", text: "Clear Preview Range", icon: "", args: "('anim.previewrange_clear', text='Clear Preview Range')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.start_frame_set", text: "Set Start Frame", icon: "", args: "('anim.start_frame_set', text='Set Start Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.end_frame_set", text: "Set End Frame", icon: "", args: "('anim.end_frame_set', text='Set End Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.set_range_to_strips", text: "Set Frame Range to Strips", icon: "", args: "('sequencer.set_range_to_strips', text='Set Frame Range to Strips')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('sequencer.set_range_to_strips', text='Set Preview Range to Strips').preview", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "anim.previewrange_set", "Set Preview Range", "sequencer.set_range_to_strips",
                    "Set Preview Range to Strips", "anim.previewrange_clear", "Clear Preview Range",
                    "anim.start_frame_set", "Set Start Frame", "anim.end_frame_set", "Set End Frame",
                    "Set Frame Range to Strips",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_preview_zoom", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Zoom",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Zoom'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_preview_zoom", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "math: isclose",
                ],
                calls: &[
                    "layout.operator", "'{:g}% ({:d}:{:d})'.format", "isclose", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_zoom_ratio", text: "'{:g}% ({:d}:{:d})'.format(percent, a, b)", icon: "'LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE'", args: "('sequencer.view_zoom_ratio', text='{:g}% ({:d}:{:d})'.format(percent, a, b), translate=False, icon='LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "view2d.zoom_in", text: "", icon: "", args: "('view2d.zoom_in')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "view2d.zoom_out", text: "", icon: "", args: "('view2d.zoom_out')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "view2d.zoom_border", text: "Zoom Region...", icon: "", args: "('view2d.zoom_border', text='Zoom Region...')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("current_zoom", "context.space_data.zoom_percentage"),
                    ("ratios", "((1, 8), (1, 4), (1, 2), (1, 1), (2, 1), (4, 1), (8, 1))"),
                    ("for (a, b)", "ratios"), ("ratio", "a / b"), ("percent", "ratio * 100.0"),
                    ("layout.operator('sequencer.view_zoom_ratio', text='{:g}% ({:d}:{:d})'.format(percent, a, b), translate=False, icon='LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE').ratio", "ratio"),
                ],
                returns: &[],
                control_flow: &[
                    "For", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "sequencer.view_zoom_ratio", "{:g}% ({:d}:{:d})", "LAYER_ACTIVE",
                    "NONE", "view2d.zoom_in", "view2d.zoom_out", "view2d.zoom_border", "Zoom Region...",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_proxy", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Proxy",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Proxy'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_proxy", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "selected_strips_count", "layout.column", "col.operator", "col.operator", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.enable_proxies", text: "Setup", icon: "", args: "('sequencer.enable_proxies', text='Setup')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.rebuild_proxy", text: "Rebuild", icon: "", args: "('sequencer.rebuild_proxy', text='Rebuild')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound >= 1", text: "", icon: "", args: "nonsound >= 1" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "proxy_render_size", text: "", icon: "", args: "(st, 'proxy_render_size', text='')" },
                ],
                checks: &[
                    ("nonsound", "GtE 1"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("(_, nonsound)", "selected_strips_count(context)"), ("col", "layout.column()"),
                    ("col.enabled", "nonsound >= 1"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.enable_proxies", "Setup", "sequencer.rebuild_proxy", "Rebuild",
                    "proxy_render_size", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_view_render", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Render Preview",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Render Preview'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_view_render", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.opengl", text: "Render Sequencer Image", icon: "RENDER_STILL", args: "('render.opengl', text='Render Sequencer Image', icon='RENDER_STILL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.opengl", text: "Render Sequencer Animation", icon: "RENDER_ANIMATION", args: "('render.opengl', text='Render Sequencer Animation', icon='RENDER_ANIMATION')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('render.opengl', text='Render Sequencer Image', icon='RENDER_STILL').sequencer", "True"),
                    ("props", "layout.operator('render.opengl', text='Render Sequencer Animation', icon='RENDER_ANIMATION')"),
                    ("props.animation", "True"), ("props.sequencer", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "render.opengl", "Render Sequencer Image", "RENDER_STILL", "Render Sequencer Animation",
                    "RENDER_ANIMATION",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_view", bases: &[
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
                owner: "SEQUENCER_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop",
                    "layout.column", "col.prop", "layout.separator", "layout.prop", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.prop", "layout.separator", "layout.operator",
                    "layout.menu", "layout.menu", "layout.prop", "layout.separator", "layout.menu",
                    "layout.separator", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.menu", "layout.menu", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_toolbar", text: "", icon: "", args: "(st, 'show_region_toolbar')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "", icon: "", args: "(st, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_tool_header", text: "", icon: "", args: "(st, 'show_region_tool_header')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_hud", text: "", icon: "", args: "(st, 'show_region_hud')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_channels", text: "", icon: "", args: "(st, 'show_region_channels')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_footer", text: "Playback Controls", icon: "", args: "(st, 'show_region_footer', text='Playback Controls')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "show_scrubbing_region", text: "Scrubbing", icon: "", args: "(st, 'show_scrubbing_region', text='Scrubbing')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "st.show_region_footer", text: "", icon: "", args: "st.show_region_footer" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_transform_preview", text: "", icon: "", args: "(st, 'show_transform_preview')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.refresh_all", text: "Refresh All", icon: "FILE_REFRESH", args: "('sequencer.refresh_all', icon='FILE_REFRESH', text='Refresh All')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_selected", text: "Frame Selected", icon: "", args: "('sequencer.view_selected', text='Frame Selected')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_all", text: "", icon: "", args: "('sequencer.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "'Frame Preview Range' if context.sequencer_scene.use_preview_range else 'Frame Scene Range'", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range' if context.sequencer_scene.use_preview_range else 'Frame Scene Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_frame", text: "", icon: "", args: "('sequencer.view_frame')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_clamp_view", text: "", icon: "", args: "(st, 'use_clamp_view')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_all_preview", text: "Fit Preview in Window", icon: "", args: "('sequencer.view_all_preview', text='Fit Preview in Window')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_preview_zoom", text: "Preview Zoom", icon: "", args: "('SEQUENCER_MT_preview_zoom', text='Preview Zoom')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_preview_zoom", text: "", icon: "", args: "('SEQUENCER_MT_preview_zoom')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_zoom_to_fit", text: "Auto Zoom", icon: "", args: "(st, 'use_zoom_to_fit', text='Auto Zoom')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_proxy", text: "", icon: "", args: "('SEQUENCER_MT_proxy')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_seconds", text: "", icon: "", args: "(st, 'show_seconds')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_markers", text: "", icon: "", args: "(st, 'show_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_locked_time", text: "", icon: "", args: "(st, 'show_locked_time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_navigation", text: "", icon: "", args: "('SEQUENCER_MT_navigation')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_range", text: "", icon: "", args: "('SEQUENCER_MT_range')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.opengl", text: "Render Still Preview", icon: "RENDER_STILL", args: "('render.opengl', text='Render Still Preview', icon='RENDER_STILL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.opengl", text: "Render Sequence Preview", icon: "RENDER_ANIMATION", args: "('render.opengl', text='Render Sequence Preview', icon='RENDER_ANIMATION')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.export_subtitles", text: "Export Subtitles", icon: "EXPORT", args: "('sequencer.export_subtitles', text='Export Subtitles', icon='EXPORT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW' if is_preview else 'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW' if is_preview else 'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_toggle_enum", text: "Toggle Sequencer/Preview", icon: "'SEQ_SEQUENCER' if is_preview else 'SEQ_PREVIEW'", args: "('wm.context_toggle_enum', text='Toggle Sequencer/Preview', icon='SEQ_SEQUENCER' if is_preview else 'SEQ_PREVIEW')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                    ("st.view_type", "Eq 'SEQUENCER'"), ("st.view_type", "Eq 'PREVIEW'"),
                    ("st.view_type", "Eq 'PREVIEW'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("is_preview", "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                    ("is_sequencer_view", "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                    ("is_sequencer_only", "st.view_type == 'SEQUENCER'"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"), ("col", "layout.column()"),
                    ("col.enabled", "st.show_region_footer"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator('render.opengl', text='Render Still Preview', icon='RENDER_STILL').sequencer", "True"),
                    ("props", "layout.operator('render.opengl', text='Render Sequence Preview', icon='RENDER_ANIMATION')"),
                    ("props.animation", "True"), ("props.sequencer", "True"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW' if is_preview else 'INVOKE_REGION_WIN'"),
                    ("props", "layout.operator('wm.context_toggle_enum', text='Toggle Sequencer/Preview', icon='SEQ_SEQUENCER' if is_preview else 'SEQ_PREVIEW')"),
                    ("props.data_path", "'space_data.view_type'"), ("props.value_1", "'SEQUENCER'"),
                    ("props.value_2", "'PREVIEW'"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW", "SEQUENCER", "INVOKE_REGION_PREVIEW",
                    "show_region_toolbar", "show_region_ui", "show_region_tool_header", "INVOKE_DEFAULT",
                    "show_region_hud", "show_region_channels", "show_region_footer", "Playback Controls",
                    "show_scrubbing_region", "Scrubbing", "show_transform_preview", "INVOKE_REGION_WIN",
                    "sequencer.refresh_all", "FILE_REFRESH", "Refresh All", "sequencer.view_selected",
                    "Frame Selected", "sequencer.view_all", "anim.scene_range_frame", "Frame Preview Range",
                    "Frame Scene Range", "sequencer.view_frame", "use_clamp_view",
                    "sequencer.view_all_preview", "Fit Preview in Window", "SEQUENCER_MT_preview_zoom",
                    "Preview Zoom", "use_zoom_to_fit", "Auto Zoom", "SEQUENCER_MT_proxy", "show_seconds",
                    "show_markers", "show_locked_time", "SEQUENCER_MT_navigation", "SEQUENCER_MT_range",
                    "render.opengl", "Render Still Preview", "RENDER_STILL", "Render Sequence Preview",
                    "RENDER_ANIMATION", "sequencer.export_subtitles", "Export Subtitles", "EXPORT",
                    "wm.context_toggle_enum", "Toggle Sequencer/Preview", "SEQ_SEQUENCER", "SEQ_PREVIEW",
                    "space_data.view_type", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_select_handle", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select Handle",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select Handle'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_select_handle", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Both", icon: "", args: "('sequencer.select_handles', text='Both')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Left", icon: "", args: "('sequencer.select_handles', text='Left')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Right", icon: "", args: "('sequencer.select_handles', text='Right')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Both Neighbors", icon: "", args: "('sequencer.select_handles', text='Both Neighbors')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Left Neighbor", icon: "", args: "('sequencer.select_handles', text='Left Neighbor')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_handles", text: "Right Neighbor", icon: "", args: "('sequencer.select_handles', text='Right Neighbor')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('sequencer.select_handles', text='Both').side", "'BOTH'"),
                    ("layout.operator('sequencer.select_handles', text='Left').side", "'LEFT'"),
                    ("layout.operator('sequencer.select_handles', text='Right').side", "'RIGHT'"),
                    ("layout.operator('sequencer.select_handles', text='Both Neighbors').side", "'BOTH_NEIGHBORS'"),
                    ("layout.operator('sequencer.select_handles', text='Left Neighbor').side", "'LEFT_NEIGHBOR'"),
                    ("layout.operator('sequencer.select_handles', text='Right Neighbor').side", "'RIGHT_NEIGHBOR'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.select_handles", "Both", "BOTH", "Left", "LEFT", "Right", "RIGHT",
                    "Both Neighbors", "BOTH_NEIGHBORS", "Left Neighbor", "LEFT_NEIGHBOR", "Right Neighbor",
                    "RIGHT_NEIGHBOR",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_select_channel", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select Channel",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select Channel'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_select_channel", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_side", text: "Left", icon: "", args: "('sequencer.select_side', text='Left')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_side", text: "Right", icon: "", args: "('sequencer.select_side', text='Right')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_side", text: "Both Sides", icon: "", args: "('sequencer.select_side', text='Both Sides')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('sequencer.select_side', text='Left').side", "'LEFT'"),
                    ("layout.operator('sequencer.select_side', text='Right').side", "'RIGHT'"),
                    ("layout.operator('sequencer.select_side', text='Both Sides').side", "'BOTH'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.select_side", "Left", "LEFT", "Right", "RIGHT", "Both Sides", "BOTH",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_select", bases: &[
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
                owner: "SEQUENCER_MT_select", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "_space_view_types", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.column", "col.operator", "col.operator", "col.operator",
                    "col.separator", "col.operator", "col.operator", "col.separator", "col.operator_menu_enum",
                    "col.operator_menu_enum", "col.operator", "col.separator", "col.operator_menu_enum",
                    "col.menu", "col.menu",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_all", text: "All", icon: "", args: "('sequencer.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_all", text: "None", icon: "", args: "('sequencer.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.select_all", text: "Invert", icon: "", args: "('sequencer.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_box", text: "Box Select", icon: "", args: "('sequencer.select_box', text='Box Select')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_box", text: "Box Select (Include Handles)", icon: "", args: "('sequencer.select_box', text='Box Select (Include Handles)')" },
                    LayoutNode { kind: "set:operator_context", receiver: "col", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_box", text: "Box Select", icon: "", args: "('sequencer.select_box', text='Box Select')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_more", text: "More", icon: "", args: "('sequencer.select_more', text='More')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_less", text: "Less", icon: "", args: "('sequencer.select_less', text='Less')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "col", target: "sequencer.select_by_type", text: "Select All by Type", icon: "", args: "('sequencer.select_by_type', 'type', text='Select All by Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "col", target: "sequencer.select_grouped", text: "Select Grouped", icon: "", args: "('sequencer.select_grouped', 'type', text='Select Grouped')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "not is_retiming", text: "", icon: "", args: "not is_retiming" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.select_linked", text: "Select Linked", icon: "", args: "('sequencer.select_linked', text='Select Linked')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "col", target: "sequencer.select_side_of_frame", text: "Side of Frame", icon: "", args: "('sequencer.select_side_of_frame', 'side', text='Side of Frame')" },
                    LayoutNode { kind: "menu", receiver: "col", target: "SEQUENCER_MT_select_handle", text: "Handle", icon: "", args: "('SEQUENCER_MT_select_handle', text='Handle')" },
                    LayoutNode { kind: "menu", receiver: "col", target: "SEQUENCER_MT_select_channel", text: "Channel", icon: "", args: "('SEQUENCER_MT_select_channel', text='Channel')" },
                ],
                checks: &[
                    ("context.sequencer_scene", "IsNot None"),
                    ("context.sequencer_scene.sequence_editor", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("(has_sequencer, has_preview)", "_space_view_types(st)"),
                    ("is_retiming", "context.sequencer_scene is not None and context.sequencer_scene.sequence_editor is not None and context.sequencer_scene.sequence_editor.selected_retiming_keys"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('sequencer.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('sequencer.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('sequencer.select_all', text='Invert').action", "'INVERT'"),
                    ("col", "layout.column()"),
                    ("props", "col.operator('sequencer.select_box', text='Box Select (Include Handles)')"),
                    ("props.include_handles", "True"), ("col.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("col.enabled", "not is_retiming"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp", "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "INVOKE_REGION_WIN", "sequencer.select_all", "All", "SELECT",
                    "None", "DESELECT", "Invert", "INVERT", "sequencer.select_box", "Box Select",
                    "Box Select (Include Handles)", "sequencer.select_more", "More", "sequencer.select_less",
                    "Less", "sequencer.select_by_type", "type", "Select All by Type",
                    "sequencer.select_grouped", "Select Grouped", "sequencer.select_linked", "Select Linked",
                    "sequencer.select_side_of_frame", "side", "Side of Frame", "SEQUENCER_MT_select_handle",
                    "Handle", "SEQUENCER_MT_select_channel", "Channel",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_marker", bases: &[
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
                owner: "SEQUENCER_MT_marker", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_time: marker_menu_generic",
                ],
                calls: &[
                    "marker_menu_generic", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_marker_sync", text: "", icon: "", args: "(st, 'use_marker_sync')" },
                ],
                checks: &[
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("is_sequencer_view", "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW", "use_marker_sync",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_change", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Change",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Change'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_change", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "len", "layout.operator", "layout.operator_menu_enum", "layout.menu", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.change_scene", text: "Change Scene...", icon: "", args: "('sequencer.change_scene', text='Change Scene...')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "sequencer.change_scene", text: "Change Scene", icon: "", args: "('sequencer.change_scene', 'scene', text='Change Scene')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_effect_change", text: "", icon: "", args: "('SEQUENCER_MT_strip_effect_change')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.swap_inputs", text: "", icon: "", args: "('sequencer.swap_inputs')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.change_path", text: "Path/Files", icon: "", args: "('sequencer.change_path', text='Path/Files')" },
                ],
                checks: &[
                    ("strip.type", "Eq 'SCENE'"), ("bpy_data_scenes_len", "Gt 10"),
                    ("bpy_data_scenes_len", "Gt 1"),
                    ("strip.type", "In {'CROSS', 'ADD', 'SUBTRACT', 'ALPHA_OVER', 'ALPHA_UNDER', 'GAMMA_CROSS', 'COMPOSITOR', 'MULTIPLY', 'WIPE', 'GLOW', 'SPEED', 'MULTICAM', 'ADJUSTMENT', 'GAUSSIAN_BLUR'}"),
                    ("strip_type", "Eq 'IMAGE'"), ("strip_type", "Eq 'MOVIE'"), ("strip_type", "Eq 'SOUND'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("strip", "context.active_strip"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("bpy_data_scenes_len", "len(bpy.data.scenes)"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("props", "layout.operator('sequencer.change_path', text='Path/Files')"),
                    ("strip_type", "strip.type"), ("props.filter_image", "True"),
                    ("props.filter_movie", "True"), ("props.filter_sound", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "Delete",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "SCENE", "INVOKE_DEFAULT", "sequencer.change_scene",
                    "Change Scene...", "scene", "Change Scene", "CROSS", "ADD", "SUBTRACT", "ALPHA_OVER",
                    "ALPHA_UNDER", "GAMMA_CROSS", "COMPOSITOR", "MULTIPLY", "WIPE", "GLOW", "SPEED",
                    "MULTICAM", "ADJUSTMENT", "GAUSSIAN_BLUR", "SEQUENCER_MT_strip_effect_change",
                    "sequencer.swap_inputs", "sequencer.change_path", "Path/Files", "IMAGE", "MOVIE", "SOUND",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_navigation", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Navigation",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Navigation'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_navigation", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.animation_play", text: "", icon: "", args: "('screen.animation_play')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_frame", text: "", icon: "", args: "('sequencer.view_frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_jump", text: "Jump to Previous Strip", icon: "", args: "('sequencer.strip_jump', text='Jump to Previous Strip')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_jump", text: "Jump to Next Strip", icon: "", args: "('sequencer.strip_jump', text='Jump to Next Strip')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_jump", text: "Jump to Previous Strip (Center)", icon: "", args: "('sequencer.strip_jump', text='Jump to Previous Strip (Center)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_jump", text: "Jump to Next Strip (Center)", icon: "", args: "('sequencer.strip_jump', text='Jump to Next Strip (Center)')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("props", "layout.operator('sequencer.strip_jump', text='Jump to Previous Strip')"),
                    ("props.next", "False"), ("props.center", "False"),
                    ("props", "layout.operator('sequencer.strip_jump', text='Jump to Next Strip')"),
                    ("props.next", "True"), ("props.center", "False"),
                    ("props", "layout.operator('sequencer.strip_jump', text='Jump to Previous Strip (Center)')"),
                    ("props.next", "False"), ("props.center", "True"),
                    ("props", "layout.operator('sequencer.strip_jump', text='Jump to Next Strip (Center)')"),
                    ("props.next", "True"), ("props.center", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "screen.animation_play", "sequencer.view_frame", "sequencer.strip_jump",
                    "Jump to Previous Strip", "Jump to Next Strip", "Jump to Previous Strip (Center)",
                    "Jump to Next Strip (Center)",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add", bases: &[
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
        bl_options: &[
            "SEARCH_ON_KEY_PRESS",
        ],
        attrs: &[
            ("bl_label", "'Add'"), ("bl_translation_context", "i18n_contexts.operator_default"),
            ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.menu", "layout.menu", "layout.menu",
                    "layout.menu", "layout.menu", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "selected_strips_count", "layout.operator", "layout.column",
                    "col.operator", "layout.menu", "layout.column", "col.menu", "layout.column",
                    "col.operator_menu_enum",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_scene", text: "Scene", icon: "SCENE_DATA", args: "('SEQUENCER_MT_add_scene', text='Scene', icon='SCENE_DATA')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_clip", text: "Clip", icon: "TRACKER", args: "('SEQUENCER_MT_add_clip', text='Clip', text_ctxt=i18n_contexts.id_movieclip, icon='TRACKER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_empty", text: "Clip", icon: "TRACKER", args: "('SEQUENCER_MT_add_empty', text='Clip', text_ctxt=i18n_contexts.id_movieclip, icon='TRACKER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_mask", text: "Mask", icon: "MOD_MASK", args: "('SEQUENCER_MT_add_mask', text='Mask', icon='MOD_MASK')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_empty", text: "Mask", icon: "MOD_MASK", args: "('SEQUENCER_MT_add_empty', text='Mask', icon='MOD_MASK')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.movie_strip_add", text: "Movie...", icon: "FILE_MOVIE", args: "('sequencer.movie_strip_add', text='Movie...', icon='FILE_MOVIE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.sound_strip_add", text: "Sound...", icon: "FILE_SOUND", args: "('sequencer.sound_strip_add', text='Sound...', icon='FILE_SOUND')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.image_strip_add", text: "Image/Sequence...", icon: "FILE_IMAGE", args: "('sequencer.image_strip_add', text='Image/Sequence...', icon='FILE_IMAGE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.effect_strip_add", text: "Color", icon: "COLOR", args: "('sequencer.effect_strip_add', text='Color', icon='COLOR')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_strip_add", text: "Text", icon: "FONT_DATA", args: "('sequencer.text_strip_add', text='Text', icon='FONT_DATA')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.effect_strip_add", text: "Adjustment Layer", icon: "COLOR", args: "('sequencer.effect_strip_add', text='Adjustment Layer', icon='COLOR')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Compositor", icon: "NODE_COMPOSITING", args: "('sequencer.effect_strip_add', text='Compositor', icon='NODE_COMPOSITING')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound < 3", text: "", icon: "", args: "nonsound < 3" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_effect", text: "", icon: "SHADERFX", args: "('SEQUENCER_MT_add_effect', icon='SHADERFX')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "col", target: "SEQUENCER_MT_add_transitions", text: "", icon: "ARROW_LEFTRIGHT", args: "('SEQUENCER_MT_add_transitions', icon='ARROW_LEFTRIGHT')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound == 2 or (nonsound == 0 and total == 2)", text: "", icon: "", args: "nonsound == 2 or (nonsound == 0 and total == 2)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "col", target: "sequencer.fades_add", text: "Fade", icon: "IPO_EASE_IN_OUT", args: "('sequencer.fades_add', 'type', text='Fade', icon='IPO_EASE_IN_OUT')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "total >= 1", text: "", icon: "", args: "total >= 1" },
                ],
                checks: &[
                    ("layout.operator_context", "Eq 'EXEC_REGION_WIN'"), ("nonsound", "Lt 3"),
                    ("nonsound", "Eq 2"), ("nonsound", "Eq 0"), ("total", "Eq 2"), ("total", "GtE 1"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'SEQUENCER_MT_add'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('sequencer.effect_strip_add', text='Color', icon='COLOR').type", "'COLOR'"),
                    ("(total, nonsound)", "selected_strips_count(context)"),
                    ("layout.operator('sequencer.effect_strip_add', text='Adjustment Layer', icon='COLOR').type", "'ADJUSTMENT'"),
                    ("col", "layout.column()"),
                    ("col.operator('sequencer.effect_strip_add', text='Compositor', icon='NODE_COMPOSITING').type", "'COMPOSITOR'"),
                    ("col.enabled", "nonsound < 3"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("col", "layout.column()"),
                    ("col.enabled", "nonsound == 2 or (nonsound == 0 and total == 2)"),
                    ("col", "layout.column()"), ("col.enabled", "total >= 1"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "EXEC_REGION_WIN", "INVOKE_REGION_WIN", "WM_OT_search_single_menu", "Search...",
                    "VIEWZOOM", "SEQUENCER_MT_add", "SEQUENCER_MT_add_scene", "Scene", "SCENE_DATA",
                    "SEQUENCER_MT_add_clip", "Clip", "TRACKER", "SEQUENCER_MT_add_empty",
                    "SEQUENCER_MT_add_mask", "Mask", "MOD_MASK", "sequencer.movie_strip_add", "Movie...",
                    "FILE_MOVIE", "sequencer.sound_strip_add", "Sound...", "FILE_SOUND",
                    "sequencer.image_strip_add", "Image/Sequence...", "FILE_IMAGE",
                    "sequencer.effect_strip_add", "Color", "COLOR", "sequencer.text_strip_add", "Text",
                    "FONT_DATA", "Adjustment Layer", "ADJUSTMENT", "Compositor", "NODE_COMPOSITING",
                    "COMPOSITOR", "INVOKE_DEFAULT", "SEQUENCER_MT_add_effect", "SHADERFX",
                    "SEQUENCER_MT_add_transitions", "ARROW_LEFTRIGHT", "sequencer.fades_add", "type", "Fade",
                    "IPO_EASE_IN_OUT",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add_empty", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Empty",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Empty'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add_empty", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "No Items Available", icon: "", args: "(text='No Items Available')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "No Items Available",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add_clip", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Clip",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.id_movieclip",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Clip'"), ("bl_translation_context", "i18n_contexts.id_movieclip"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add_clip", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator_enum",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "sequencer.movieclip_strip_add", text: "", icon: "", args: "('sequencer.movieclip_strip_add', 'clip')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.movieclip_strip_add", "clip",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add_mask", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Mask",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add_mask", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator_enum",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "sequencer.mask_strip_add", text: "", icon: "", args: "('sequencer.mask_strip_add', 'mask')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.mask_strip_add", "mask",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add_transitions", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Transition",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Transition'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add_transitions", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "selected_strips_count", "layout.column", "col.operator", "col.operator", "col.operator",
                    "layout.separator", "layout.column", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Crossfade", icon: "", args: "('sequencer.effect_strip_add', text='Crossfade')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Gamma Crossfade", icon: "", args: "('sequencer.effect_strip_add', text='Gamma Crossfade')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Wipe", icon: "", args: "('sequencer.effect_strip_add', text='Wipe')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound == 2", text: "", icon: "", args: "nonsound == 2" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.crossfade_sounds", text: "Sound Crossfade", icon: "", args: "('sequencer.crossfade_sounds', text='Sound Crossfade')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound == 0 and total == 2", text: "", icon: "", args: "nonsound == 0 and total == 2" },
                ],
                checks: &[
                    ("nonsound", "Eq 2"), ("nonsound", "Eq 0"), ("total", "Eq 2"),
                ],
                assignments: &[
                    ("(total, nonsound)", "selected_strips_count(context)"), ("layout", "self.layout"),
                    ("col", "layout.column()"),
                    ("col.operator('sequencer.effect_strip_add', text='Crossfade').type", "'CROSS'"),
                    ("col.operator('sequencer.effect_strip_add', text='Gamma Crossfade').type", "'GAMMA_CROSS'"),
                    ("col.operator('sequencer.effect_strip_add', text='Wipe').type", "'WIPE'"),
                    ("col.enabled", "nonsound == 2"), ("col", "layout.column()"),
                    ("col.enabled", "nonsound == 0 and total == 2"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "sequencer.effect_strip_add", "Crossfade", "CROSS", "Gamma Crossfade", "GAMMA_CROSS",
                    "Wipe", "WIPE", "sequencer.crossfade_sounds", "Sound Crossfade",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_add_effect", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Effect Strip",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Effect Strip'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_add_effect", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "selected_strips_count", "layout.operator", "layout.separator", "layout.column",
                    "col.operator", "col.operator", "col.operator", "layout.separator", "layout.column",
                    "col.operator", "col.operator", "col.operator", "col.operator", "col.operator",
                    "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.effect_strip_add", text: "Multicam Selector", icon: "", args: "('sequencer.effect_strip_add', text='Multicam Selector')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Speed Control", icon: "", args: "('sequencer.effect_strip_add', text='Speed Control')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Glow", icon: "", args: "('sequencer.effect_strip_add', text='Glow')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Gaussian Blur", icon: "", args: "('sequencer.effect_strip_add', text='Gaussian Blur')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound == 1", text: "", icon: "", args: "nonsound == 1" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Add", icon: "", args: "('sequencer.effect_strip_add', text='Add', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Subtract", icon: "", args: "('sequencer.effect_strip_add', text='Subtract', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Multiply", icon: "", args: "('sequencer.effect_strip_add', text='Multiply', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Alpha Over", icon: "", args: "('sequencer.effect_strip_add', text='Alpha Over', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Alpha Under", icon: "", args: "('sequencer.effect_strip_add', text='Alpha Under', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.effect_strip_add", text: "Color Mix", icon: "", args: "('sequencer.effect_strip_add', text='Color Mix', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "nonsound == 2", text: "", icon: "", args: "nonsound == 2" },
                ],
                checks: &[
                    ("nonsound", "Eq 1"), ("nonsound", "Eq 2"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("(_, nonsound)", "selected_strips_count(context)"),
                    ("layout.operator('sequencer.effect_strip_add', text='Multicam Selector').type", "'MULTICAM'"),
                    ("col", "layout.column()"),
                    ("col.operator('sequencer.effect_strip_add', text='Speed Control').type", "'SPEED'"),
                    ("col.operator('sequencer.effect_strip_add', text='Glow').type", "'GLOW'"),
                    ("col.operator('sequencer.effect_strip_add', text='Gaussian Blur').type", "'GAUSSIAN_BLUR'"),
                    ("col.enabled", "nonsound == 1"), ("col", "layout.column()"),
                    ("col.operator('sequencer.effect_strip_add', text='Add', text_ctxt=i18n_contexts.id_sequence).type", "'ADD'"),
                    ("col.operator('sequencer.effect_strip_add', text='Subtract', text_ctxt=i18n_contexts.id_sequence).type", "'SUBTRACT'"),
                    ("col.operator('sequencer.effect_strip_add', text='Multiply', text_ctxt=i18n_contexts.id_sequence).type", "'MULTIPLY'"),
                    ("col.operator('sequencer.effect_strip_add', text='Alpha Over', text_ctxt=i18n_contexts.id_sequence).type", "'ALPHA_OVER'"),
                    ("col.operator('sequencer.effect_strip_add', text='Alpha Under', text_ctxt=i18n_contexts.id_sequence).type", "'ALPHA_UNDER'"),
                    ("col.operator('sequencer.effect_strip_add', text='Color Mix', text_ctxt=i18n_contexts.id_sequence).type", "'COLORMIX'"),
                    ("col.enabled", "nonsound == 2"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.effect_strip_add", "Multicam Selector", "MULTICAM",
                    "Speed Control", "SPEED", "Glow", "GLOW", "Gaussian Blur", "GAUSSIAN_BLUR", "Add", "ADD",
                    "Subtract", "SUBTRACT", "Multiply", "MULTIPLY", "Alpha Over", "ALPHA_OVER", "Alpha Under",
                    "ALPHA_UNDER", "Color Mix", "COLORMIX",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_transform", bases: &[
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
                owner: "SEQUENCER_MT_strip_transform", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "_space_view_types", "layout.column", "col.operator", "col.operator", "col.operator",
                    "col.operator", "col.operator", "col.operator", "col.operator", "col.operator",
                    "col.separator", "col.operator", "col.operator", "col.separator", "col.operator_menu_enum",
                    "col.separator", "col.operator", "col.operator", "col.operator", "bool",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.translate", text: "Move", icon: "", args: "('transform.translate', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.rotate", text: "Rotate", icon: "", args: "('transform.rotate', text='Rotate')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.resize", text: "Scale", icon: "", args: "('transform.resize', text='Scale')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.seq_slide", text: "Move", icon: "", args: "('transform.seq_slide', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.transform", text: "Move/Extend from Current Frame", icon: "", args: "('transform.transform', text='Move/Extend from Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.slip", text: "Slip Strip Contents", icon: "", args: "('sequencer.slip', text='Slip Strip Contents')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.ripple_trim", text: "Ripple Trim Start", icon: "", args: "('sequencer.ripple_trim', text='Ripple Trim Start')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.ripple_trim", text: "Ripple Trim End", icon: "", args: "('sequencer.ripple_trim', text='Ripple Trim End')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.snap", text: "", icon: "", args: "('sequencer.snap')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.offset_clear", text: "", icon: "", args: "('sequencer.offset_clear')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "col", target: "sequencer.swap", text: "", icon: "", args: "('sequencer.swap', 'side')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.gap_remove", text: "", icon: "", args: "('sequencer.gap_remove')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.gap_remove", text: "Remove Gaps (All)", icon: "", args: "('sequencer.gap_remove', text='Remove Gaps (All)')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.gap_insert", text: "", icon: "", args: "('sequencer.gap_insert')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(context.sequencer_scene)", text: "", icon: "", args: "bool(context.sequencer_scene)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("(has_sequencer, has_preview)", "_space_view_types(st)"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("col", "layout.column()"),
                    ("col.operator('transform.seq_slide', text='Move').view2d_edge_pan", "True"),
                    ("col.operator('transform.transform', text='Move/Extend from Current Frame').mode", "'TIME_EXTEND'"),
                    ("col.operator('sequencer.ripple_trim', text='Ripple Trim Start').side", "'LEFT'"),
                    ("col.operator('sequencer.ripple_trim', text='Ripple Trim End').side", "'RIGHT'"),
                    ("col.operator('sequencer.gap_remove').all", "False"),
                    ("col.operator('sequencer.gap_remove', text='Remove Gaps (All)').all", "True"),
                    ("col.enabled", "bool(context.sequencer_scene)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "INVOKE_REGION_WIN", "transform.translate", "Move",
                    "transform.rotate", "Rotate", "transform.resize", "Scale", "transform.seq_slide",
                    "transform.transform", "Move/Extend from Current Frame", "TIME_EXTEND", "sequencer.slip",
                    "Slip Strip Contents", "sequencer.ripple_trim", "Ripple Trim Start", "LEFT",
                    "Ripple Trim End", "RIGHT", "sequencer.snap", "sequencer.offset_clear", "sequencer.swap",
                    "side", "sequencer.gap_remove", "Remove Gaps (All)", "sequencer.gap_insert",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_text", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Text",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Text'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_text", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_edit_mode_toggle", text: "", icon: "", args: "('sequencer.text_edit_mode_toggle')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_edit_copy", text: "", icon: "COPYDOWN", args: "('sequencer.text_edit_copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_edit_paste", text: "", icon: "PASTEDOWN", args: "('sequencer.text_edit_paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_edit_cut", text: "", icon: "", args: "('sequencer.text_edit_cut')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_line_break", text: "", icon: "", args: "('sequencer.text_line_break')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_select_all", text: "", icon: "", args: "('sequencer.text_select_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_deselect_all", text: "", icon: "", args: "('sequencer.text_deselect_all')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.text_delete", text: "", icon: "X", args: "('sequencer.text_delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("props", "layout.operator('sequencer.text_delete', icon='X')"),
                    ("props.type", "'PREVIOUS_OR_SELECTION'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "sequencer.text_edit_mode_toggle", "sequencer.text_edit_copy",
                    "COPYDOWN", "sequencer.text_edit_paste", "PASTEDOWN", "sequencer.text_edit_cut",
                    "sequencer.text_line_break", "sequencer.text_select_all", "sequencer.text_deselect_all",
                    "sequencer.text_delete", "X", "PREVIOUS_OR_SELECTION",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_show_hide", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Show/Hide",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Show/Hide'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_show_hide", name: "draw",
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
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.unmute", text: "Show Hidden Strips", icon: "", args: "('sequencer.unmute', text='Show Hidden Strips')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.mute", text: "Hide Selected", icon: "", args: "('sequencer.mute', text='Hide Selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.mute", text: "Hide Unselected", icon: "", args: "('sequencer.mute', text='Hide Unselected')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator('sequencer.unmute', text='Show Hidden Strips').unselected", "False"),
                    ("layout.operator('sequencer.mute', text='Hide Selected').unselected", "False"),
                    ("layout.operator('sequencer.mute', text='Hide Unselected').unselected", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "sequencer.unmute", "Show Hidden Strips", "sequencer.mute",
                    "Hide Selected", "Hide Unselected",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_animation", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Animation",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Animation'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_animation", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.operator", "col.operator", "col.operator", "col.operator",
                    "col.operator", "bool",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "anim.keyframe_insert", text: "Insert Keyframe", icon: "", args: "('anim.keyframe_insert', text='Insert Keyframe')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "anim.keyframe_insert_menu", text: "Insert Keyframe with Keying Set...", icon: "", args: "('anim.keyframe_insert_menu', text='Insert Keyframe with Keying Set...')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "anim.keying_set_active_set", text: "Change Keying Set...", icon: "", args: "('anim.keying_set_active_set', text='Change Keying Set...')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "anim.keyframe_delete_vse", text: "Delete Keyframes...", icon: "", args: "('anim.keyframe_delete_vse', text='Delete Keyframes...')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "anim.keyframe_clear_vse", text: "Clear Keyframes...", icon: "", args: "('anim.keyframe_clear_vse', text='Clear Keyframes...')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(context.sequencer_scene)", text: "", icon: "", args: "bool(context.sequencer_scene)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("col", "layout.column()"),
                    ("col.operator('anim.keyframe_insert_menu', text='Insert Keyframe with Keying Set...').always_prompt", "True"),
                    ("col.enabled", "bool(context.sequencer_scene)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "anim.keyframe_insert", "Insert Keyframe",
                    "anim.keyframe_insert_menu", "Insert Keyframe with Keying Set...",
                    "anim.keying_set_active_set", "Change Keying Set...", "anim.keyframe_delete_vse",
                    "Delete Keyframes...", "anim.keyframe_clear_vse", "Clear Keyframes...",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_mirror", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Mirror",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Mirror'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_mirror", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.operator", "col.separator", "enumerate", "col.operator",
                    "'{:s} {:s}'.format", "iface_", "col.separator", "bool",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "col", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.mirror", text: "Interactive Mirror", icon: "", args: "('transform.mirror', text='Interactive Mirror')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "col", target: "'EXEC_REGION_PREVIEW'", text: "", icon: "", args: "'EXEC_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.mirror", text: "'{:s} {:s}'.format(axis_name, iface_(space_name))", icon: "", args: "('transform.mirror', text='{:s} {:s}'.format(axis_name, iface_(space_name)), translate=False)" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(context.sequencer_scene)", text: "", icon: "", args: "bool(context.sequencer_scene)" },
                ],
                checks: &[
                    ("space_id", "Eq 'GLOBAL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column()"),
                    ("col.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("col.operator_context", "'EXEC_REGION_PREVIEW'"),
                    ("for (space_name, space_id)", "(('Global', 'GLOBAL'), ('Local', 'LOCAL'))"),
                    ("for (axis_index, axis_name)", "enumerate('XY')"),
                    ("props", "col.operator('transform.mirror', text='{:s} {:s}'.format(axis_name, iface_(space_name)), translate=False)"),
                    ("props.constraint_axis[axis_index]", "True"), ("props.orient_type", "space_id"),
                    ("col.enabled", "bool(context.sequencer_scene)"),
                ],
                returns: &[],
                control_flow: &[
                    "For", "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "transform.mirror", "Interactive Mirror", "EXEC_REGION_PREVIEW",
                    "Global", "GLOBAL", "Local", "LOCAL", "XY", "{:s} {:s}",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_input", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Inputs",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Inputs'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_input", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.reload", text: "Reload Strips", icon: "FILE_REFRESH", args: "('sequencer.reload', text='Reload Strips', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.reload", text: "Reload Strips and Adjust Length", icon: "", args: "('sequencer.reload', text='Reload Strips and Adjust Length')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.change_path", text: "Change Path/Files...", icon: "", args: "('sequencer.change_path', text='Change Path/Files...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.swap_data", text: "Swap Data", icon: "", args: "('sequencer.swap_data', text='Swap Data')" },
                ],
                checks: &[
                    ("strip_type", "Eq 'IMAGE'"), ("strip_type", "Eq 'MOVIE'"), ("strip_type", "Eq 'SOUND'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("strip", "context.active_strip"),
                    ("layout.operator('sequencer.reload', text='Reload Strips and Adjust Length').adjust_length", "True"),
                    ("props", "layout.operator('sequencer.change_path', text='Change Path/Files...')"),
                    ("strip_type", "strip.type"), ("props.filter_image", "True"),
                    ("props.filter_movie", "True"), ("props.filter_sound", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "sequencer.reload", "Reload Strips", "FILE_REFRESH", "Reload Strips and Adjust Length",
                    "sequencer.change_path", "Change Path/Files...", "sequencer.swap_data", "Swap Data",
                    "IMAGE", "MOVIE", "SOUND",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_lock_mute", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Lock/Mute",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Lock/Mute'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_lock_mute", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "selected_strips_count", "layout.column", "col.operator", "col.operator", "col.separator",
                    "col.operator", "col.operator", "layout.column", "col.operator", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.lock", text: "", icon: "", args: "('sequencer.lock')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.unlock", text: "", icon: "", args: "('sequencer.unlock')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.mute", text: "", icon: "", args: "('sequencer.mute')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.unmute", text: "", icon: "", args: "('sequencer.unmute')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "total > 0", text: "", icon: "", args: "total > 0" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.mute", text: "Mute Unselected Strips", icon: "", args: "('sequencer.mute', text='Mute Unselected Strips')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.unmute", text: "Unmute Deselected Strips", icon: "", args: "('sequencer.unmute', text='Unmute Deselected Strips')" },
                ],
                checks: &[
                    ("total", "Gt 0"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("(total, _)", "selected_strips_count(context)"),
                    ("col", "layout.column()"), ("col.operator('sequencer.mute').unselected", "False"),
                    ("col.operator('sequencer.unmute').unselected", "False"), ("col.enabled", "total > 0"),
                    ("col", "layout.column()"),
                    ("col.operator('sequencer.mute', text='Mute Unselected Strips').unselected", "True"),
                    ("col.operator('sequencer.unmute', text='Unmute Deselected Strips').unselected", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.lock", "sequencer.unlock", "sequencer.mute", "sequencer.unmute",
                    "Mute Unselected Strips", "Unmute Deselected Strips",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_modifiers", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Modifiers",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Modifiers'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_modifiers", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.menu", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "col", target: "SEQUENCER_MT_modifier_add", text: "Add Modifier", icon: "", args: "('SEQUENCER_MT_modifier_add', text='Add Modifier')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "context.active_strip is not None", text: "", icon: "", args: "context.active_strip is not None" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_modifier_copy", text: "Copy to Selected Strips...", icon: "", args: "('sequencer.strip_modifier_copy', text='Copy to Selected Strips...')" },
                ],
                checks: &[
                    ("context.active_strip", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column()"),
                    ("col.enabled", "context.active_strip is not None"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER_MT_modifier_add", "Add Modifier", "sequencer.strip_modifier_copy",
                    "Copy to Selected Strips...",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_effect", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Effect Strip",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Effect Strip'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_effect", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_effect_change", text: "", icon: "", args: "('SEQUENCER_MT_strip_effect_change')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.reassign_inputs", text: "", icon: "", args: "('sequencer.reassign_inputs')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.swap_inputs", text: "", icon: "", args: "('sequencer.swap_inputs')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER_MT_strip_effect_change", "sequencer.reassign_inputs", "sequencer.swap_inputs",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_effect_change", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Change Effect Type",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Change Effect Type'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_effect_change", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.operator", "layout.separator", "layout.column", "col.operator",
                    "col.operator", "layout.separator", "layout.column", "col.operator", "col.operator",
                    "col.operator", "layout.separator", "layout.column", "col.operator", "col.operator",
                    "col.operator", "col.operator", "col.operator", "col.operator", "col.operator",
                    "col.operator", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Compositor", icon: "", args: "('sequencer.change_effect_type', text='Compositor')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Adjustment Layer", icon: "", args: "('sequencer.change_effect_type', text='Adjustment Layer')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Multicam Selector", icon: "", args: "('sequencer.change_effect_type', text='Multicam Selector')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "strip.input_count == 0", text: "", icon: "", args: "strip.input_count == 0" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Speed Control", icon: "", args: "('sequencer.change_effect_type', text='Speed Control')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Glow", icon: "", args: "('sequencer.change_effect_type', text='Glow')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Gaussian Blur", icon: "", args: "('sequencer.change_effect_type', text='Gaussian Blur')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "strip.input_count == 1", text: "", icon: "", args: "strip.input_count == 1" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Add", icon: "", args: "('sequencer.change_effect_type', text='Add')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Subtract", icon: "", args: "('sequencer.change_effect_type', text='Subtract')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Multiply", icon: "", args: "('sequencer.change_effect_type', text='Multiply')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Alpha Over", icon: "", args: "('sequencer.change_effect_type', text='Alpha Over')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Alpha Under", icon: "", args: "('sequencer.change_effect_type', text='Alpha Under')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Color Mix", icon: "", args: "('sequencer.change_effect_type', text='Color Mix')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Crossfade", icon: "", args: "('sequencer.change_effect_type', text='Crossfade')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Gamma Crossfade", icon: "", args: "('sequencer.change_effect_type', text='Gamma Crossfade')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.change_effect_type", text: "Wipe", icon: "", args: "('sequencer.change_effect_type', text='Wipe')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "strip.input_count == 2", text: "", icon: "", args: "strip.input_count == 2" },
                ],
                checks: &[
                    ("strip.input_count", "Eq 0"), ("strip.input_count", "Eq 1"),
                    ("strip.input_count", "Eq 2"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("strip", "context.active_strip"), ("col", "layout.column()"),
                    ("col.operator('sequencer.change_effect_type', text='Compositor').type", "'COMPOSITOR'"),
                    ("col", "layout.column()"),
                    ("col.operator('sequencer.change_effect_type', text='Adjustment Layer').type", "'ADJUSTMENT'"),
                    ("col.operator('sequencer.change_effect_type', text='Multicam Selector').type", "'MULTICAM'"),
                    ("col.enabled", "strip.input_count == 0"), ("col", "layout.column()"),
                    ("col.operator('sequencer.change_effect_type', text='Speed Control').type", "'SPEED'"),
                    ("col.operator('sequencer.change_effect_type', text='Glow').type", "'GLOW'"),
                    ("col.operator('sequencer.change_effect_type', text='Gaussian Blur').type", "'GAUSSIAN_BLUR'"),
                    ("col.enabled", "strip.input_count == 1"), ("col", "layout.column()"),
                    ("col.operator('sequencer.change_effect_type', text='Add').type", "'ADD'"),
                    ("col.operator('sequencer.change_effect_type', text='Subtract').type", "'SUBTRACT'"),
                    ("col.operator('sequencer.change_effect_type', text='Multiply').type", "'MULTIPLY'"),
                    ("col.operator('sequencer.change_effect_type', text='Alpha Over').type", "'ALPHA_OVER'"),
                    ("col.operator('sequencer.change_effect_type', text='Alpha Under').type", "'ALPHA_UNDER'"),
                    ("col.operator('sequencer.change_effect_type', text='Color Mix').type", "'COLORMIX'"),
                    ("col.operator('sequencer.change_effect_type', text='Crossfade').type", "'CROSS'"),
                    ("col.operator('sequencer.change_effect_type', text='Gamma Crossfade').type", "'GAMMA_CROSS'"),
                    ("col.operator('sequencer.change_effect_type', text='Wipe').type", "'WIPE'"),
                    ("col.enabled", "strip.input_count == 2"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.change_effect_type", "Compositor", "COMPOSITOR", "Adjustment Layer",
                    "ADJUSTMENT", "Multicam Selector", "MULTICAM", "Speed Control", "SPEED", "Glow", "GLOW",
                    "Gaussian Blur", "GAUSSIAN_BLUR", "Add", "ADD", "Subtract", "SUBTRACT", "Multiply",
                    "MULTIPLY", "Alpha Over", "ALPHA_OVER", "Alpha Under", "ALPHA_UNDER", "Color Mix",
                    "COLORMIX", "Crossfade", "CROSS", "Gamma Crossfade", "GAMMA_CROSS", "Wipe", "WIPE",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip_retiming", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Retiming",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Retiming'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_strip_retiming", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.column", "col.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.column", "col.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_key_add", text: "", icon: "", args: "('sequencer.retiming_key_add')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_add_freeze_frame_slide", text: "", icon: "", args: "('sequencer.retiming_add_freeze_frame_slide')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.retiming_add_transition_slide", text: "", icon: "", args: "('sequencer.retiming_add_transition_slide')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "is_retiming", text: "", icon: "", args: "is_retiming" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_segment_speed_set", text: "", icon: "", args: "('sequencer.retiming_segment_speed_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_show", text: "Show Retiming Keys", icon: "'CHECKBOX_HLT' if strip and strip.show_retiming_keys else 'CHECKBOX_DEHLT'", args: "('sequencer.retiming_show', icon='CHECKBOX_HLT' if strip and strip.show_retiming_keys else 'CHECKBOX_DEHLT', text='Show Retiming Keys')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.retiming_reset", text: "", icon: "", args: "('sequencer.retiming_reset')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "not is_retiming", text: "", icon: "", args: "not is_retiming" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_key_delete", text: "", icon: "X", args: "('sequencer.retiming_key_delete', icon='X')" },
                ],
                checks: &[
                    ("context.sequencer_scene", "IsNot None"),
                    ("context.sequencer_scene.sequence_editor", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("is_retiming", "context.sequencer_scene is not None and context.sequencer_scene.sequence_editor is not None and context.sequencer_scene.sequence_editor.selected_retiming_keys"),
                    ("strip", "context.active_strip"), ("col", "layout.column()"),
                    ("col.enabled", "is_retiming"), ("col", "layout.column()"),
                    ("col.enabled", "not is_retiming"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "sequencer.retiming_key_add", "sequencer.retiming_add_freeze_frame_slide",
                    "sequencer.retiming_add_transition_slide", "sequencer.retiming_segment_speed_set",
                    "sequencer.retiming_show", "CHECKBOX_HLT", "CHECKBOX_DEHLT", "Show Retiming Keys",
                    "sequencer.retiming_reset", "sequencer.retiming_key_delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_strip", bases: &[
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
                owner: "SEQUENCER_MT_strip", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "_bl_ui_utils.layout: operator_context",
                ],
                calls: &[
                    "_space_view_types", "layout.menu", "layout.menu", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.menu", "layout.separator", "layout.menu", "layout.separator", "layout.menu",
                    "layout.menu", "layout.separator", "operator_context", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.menu", "layout.menu", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.row",
                    "row.operator_enum", "layout.separator", "layout.menu", "layout.separator", "layout.menu",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_transform", text: "", icon: "", args: "('SEQUENCER_MT_strip_transform')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_mirror", text: "", icon: "", args: "('SEQUENCER_MT_strip_mirror')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.copy", text: "Copy", icon: "COPYDOWN", args: "('sequencer.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.paste", text: "Paste", icon: "PASTEDOWN", args: "('sequencer.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.preview_duplicate_move", text: "Duplicate", icon: "DUPLICATE", args: "('sequencer.preview_duplicate_move', text='Duplicate', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_animation", text: "", icon: "", args: "('SEQUENCER_MT_strip_animation')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_show_hide", text: "", icon: "", args: "('SEQUENCER_MT_strip_show_hide')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_text", text: "", icon: "", args: "('SEQUENCER_MT_strip_text')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_retiming", text: "", icon: "", args: "('SEQUENCER_MT_strip_retiming')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.split", text: "Split", icon: "", args: "('sequencer.split', text='Split', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.split", text: "Hard Split", icon: "", args: "('sequencer.split', text='Hard Split', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.copy", text: "Copy", icon: "COPYDOWN", args: "('sequencer.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.paste", text: "Paste", icon: "PASTEDOWN", args: "('sequencer.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.duplicate_move", text: "Duplicate", icon: "DUPLICATE", args: "('sequencer.duplicate_move', text='Duplicate', icon='DUPLICATE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.duplicate_move_linked", text: "Duplicate Linked", icon: "", args: "('sequencer.duplicate_move_linked', text='Duplicate Linked')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_modifiers", text: "", icon: "MODIFIER", args: "('SEQUENCER_MT_strip_modifiers', icon='MODIFIER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_effect", text: "", icon: "", args: "('SEQUENCER_MT_strip_effect')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.rendersize", text: "", icon: "", args: "('sequencer.rendersize')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.deinterlace_selected_movies", text: "", icon: "", args: "('sequencer.deinterlace_selected_movies')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.images_separate", text: "", icon: "", args: "('sequencer.images_separate')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_make", text: "", icon: "", args: "('sequencer.meta_make')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_separate", text: "", icon: "", args: "('sequencer.meta_separate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_toggle", text: "Toggle Meta", icon: "", args: "('sequencer.meta_toggle', text='Toggle Meta')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.connect", text: "", icon: "LINKED", args: "('sequencer.connect', icon='LINKED')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.disconnect", text: "", icon: "", args: "('sequencer.disconnect')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator_enum", receiver: "row", target: "sequencer.strip_color_tag_set", text: "", icon: "", args: "('sequencer.strip_color_tag_set', 'color', icon_only=True)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_lock_mute", text: "", icon: "", args: "('SEQUENCER_MT_strip_lock_mute')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_input", text: "", icon: "", args: "('SEQUENCER_MT_strip_input')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.delete", text: "Delete Strip & Data", icon: "", args: "('sequencer.delete', text='Delete Strip & Data')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.ripple_delete", text: "Ripple Delete", icon: "", args: "('sequencer.ripple_delete', text='Ripple Delete')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.delete", text: "Delete", icon: "X", args: "('sequencer.delete', text='Delete', icon='X')" },
                ],
                checks: &[
                    ("strip.type", "Eq 'TEXT'"),
                    ("strip_type", "In {'CROSS', 'ADD', 'SUBTRACT', 'ALPHA_OVER', 'ALPHA_UNDER', 'GAMMA_CROSS', 'COMPOSITOR', 'MULTIPLY', 'WIPE', 'GLOW', 'SPEED', 'MULTICAM', 'ADJUSTMENT', 'GAUSSIAN_BLUR'}"),
                    ("strip_type", "NotEq 'SOUND'"), ("strip_type", "Eq 'MOVIE'"),
                    ("strip_type", "Eq 'IMAGE'"), ("strip_type", "Eq 'META'"), ("strip.type", "Eq 'SCENE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("(has_sequencer, has_preview)", "_space_view_types(st)"),
                    ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("strip", "context.active_strip"),
                    ("props", "layout.operator('sequencer.split', text='Split', text_ctxt=i18n_contexts.id_sequence)"),
                    ("props.type", "'SOFT'"), ("props.only_selected", "True"),
                    ("props", "layout.operator('sequencer.split', text='Hard Split', text_ctxt=i18n_contexts.id_sequence)"),
                    ("props.type", "'HARD'"), ("props.only_selected", "True"), ("strip_type", "strip.type"),
                    ("layout.operator('sequencer.connect', icon='LINKED').toggle", "True"),
                    ("row", "layout.row(align=True)"),
                    ("layout.operator('sequencer.delete', text='Delete Strip & Data').delete_data", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "With",
                ],
                nested: &[],
                strings: &[
                    "SEQUENCER_MT_strip_transform", "INVOKE_REGION_PREVIEW", "INVOKE_REGION_WIN",
                    "SEQUENCER_MT_strip_mirror", "sequencer.copy", "Copy", "COPYDOWN", "sequencer.paste",
                    "Paste", "PASTEDOWN", "sequencer.preview_duplicate_move", "Duplicate", "DUPLICATE",
                    "SEQUENCER_MT_strip_animation", "SEQUENCER_MT_strip_show_hide", "TEXT",
                    "SEQUENCER_MT_strip_text", "SEQUENCER_MT_strip_retiming", "EXEC_REGION_WIN",
                    "sequencer.split", "Split", "SOFT", "Hard Split", "HARD", "sequencer.duplicate_move",
                    "sequencer.duplicate_move_linked", "Duplicate Linked", "SEQUENCER_MT_strip_modifiers",
                    "MODIFIER", "CROSS", "ADD", "SUBTRACT", "ALPHA_OVER", "ALPHA_UNDER", "GAMMA_CROSS",
                    "COMPOSITOR", "MULTIPLY", "WIPE", "GLOW", "SPEED", "MULTICAM", "ADJUSTMENT",
                    "GAUSSIAN_BLUR", "SEQUENCER_MT_strip_effect", "SOUND", "sequencer.rendersize", "MOVIE",
                    "sequencer.deinterlace_selected_movies", "IMAGE", "sequencer.images_separate", "META",
                    "sequencer.meta_make", "sequencer.meta_separate", "sequencer.meta_toggle", "Toggle Meta",
                    "sequencer.connect", "LINKED", "sequencer.disconnect", "sequencer.strip_color_tag_set",
                    "color", "SEQUENCER_MT_strip_lock_mute", "SEQUENCER_MT_strip_input", "SCENE",
                    "sequencer.delete", "Delete Strip & Data", "sequencer.ripple_delete", "Ripple Delete",
                    "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_image", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Image",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Image'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_image", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_image_transform", text: "", icon: "", args: "('SEQUENCER_MT_image_transform')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_image_clear", text: "", icon: "", args: "('SEQUENCER_MT_image_clear')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_image_apply", text: "", icon: "", args: "('SEQUENCER_MT_image_apply')" },
                ],
                checks: &[
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW", "SEQUENCER_MT_image_transform", "SEQUENCER_MT_image_clear",
                    "SEQUENCER_MT_image_apply",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_image_transform", bases: &[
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
                owner: "SEQUENCER_MT_image_transform", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.operator", "col.operator", "col.operator", "col.separator",
                    "col.operator", "bool",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.translate", text: "", icon: "", args: "('transform.translate')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.rotate", text: "", icon: "", args: "('transform.rotate')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.resize", text: "Scale", icon: "", args: "('transform.resize', text='Scale')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "transform.translate", text: "Move Origin", icon: "", args: "('transform.translate', text='Move Origin')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(context.sequencer_scene)", text: "", icon: "", args: "bool(context.sequencer_scene)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("col", "layout.column()"),
                    ("col.operator('transform.translate', text='Move Origin').translate_origin", "True"),
                    ("col.enabled", "bool(context.sequencer_scene)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "transform.translate", "transform.rotate", "transform.resize",
                    "Scale", "Move Origin",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_image_clear", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Clear",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Clear'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_image_clear", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_clear", text: "Position", icon: "", args: "('sequencer.strip_transform_clear', text='Position', text_ctxt=i18n_contexts.default)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_clear", text: "Scale", icon: "", args: "('sequencer.strip_transform_clear', text='Scale', text_ctxt=i18n_contexts.default)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_clear", text: "Rotation", icon: "", args: "('sequencer.strip_transform_clear', text='Rotation', text_ctxt=i18n_contexts.default)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_clear", text: "All Transforms", icon: "", args: "('sequencer.strip_transform_clear', text='All Transforms')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('sequencer.strip_transform_clear', text='Position', text_ctxt=i18n_contexts.default).property", "'POSITION'"),
                    ("layout.operator('sequencer.strip_transform_clear', text='Scale', text_ctxt=i18n_contexts.default).property", "'SCALE'"),
                    ("layout.operator('sequencer.strip_transform_clear', text='Rotation', text_ctxt=i18n_contexts.default).property", "'ROTATION'"),
                    ("layout.operator('sequencer.strip_transform_clear', text='All Transforms').property", "'ALL'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.strip_transform_clear", "Position", "POSITION", "Scale", "SCALE", "Rotation",
                    "ROTATION", "All Transforms", "ALL",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_image_apply", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Apply",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Apply'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_image_apply", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_fit", text: "Scale To Fit", icon: "", args: "('sequencer.strip_transform_fit', text='Scale To Fit')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_fit", text: "Scale to Fill", icon: "", args: "('sequencer.strip_transform_fit', text='Scale to Fill')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_transform_fit", text: "Stretch To Fill", icon: "", args: "('sequencer.strip_transform_fit', text='Stretch To Fill')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('sequencer.strip_transform_fit', text='Scale To Fit').fit_method", "'FIT'"),
                    ("layout.operator('sequencer.strip_transform_fit', text='Scale to Fill').fit_method", "'FILL'"),
                    ("layout.operator('sequencer.strip_transform_fit', text='Stretch To Fill').fit_method", "'STRETCH'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.strip_transform_fit", "Scale To Fit", "FIT", "Scale to Fill", "FILL",
                    "Stretch To Fill", "STRETCH",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_retiming", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Retiming",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Retiming'"), ("bl_translation_context", "i18n_contexts.operator_default"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_retiming", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_key_add", text: "", icon: "", args: "('sequencer.retiming_key_add')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_add_freeze_frame_slide", text: "", icon: "", args: "('sequencer.retiming_add_freeze_frame_slide')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.retiming_key_add",
                    "sequencer.retiming_add_freeze_frame_slide",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Sequencer",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Sequencer'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_context_menu", name: "poll",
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
                    "context.sequencer_scene and context.sequencer_scene.sequence_editor",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_MT_context_menu", name: "draw_generic",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "selected_strips_count", "layout.operator", "layout.menu", "layout.operator",
                    "layout.operator", "layout.separator", "layout.column", "col.operator", "bool",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.menu", "layout.operator",
                    "layout.operator_menu_enum", "layout.operator", "layout.separator", "layout.menu",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "len", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.column", "col.menu", "bool", "layout.separator", "layout.row", "row.operator_enum",
                    "layout.separator", "layout.menu", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.copy", text: "Copy", icon: "COPYDOWN", args: "('sequencer.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add", text: "", icon: "ADD", args: "('SEQUENCER_MT_add', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.paste", text: "Paste", icon: "PASTEDOWN", args: "('sequencer.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.duplicate_move", text: "", icon: "DUPLICATE", args: "('sequencer.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "wm.call_panel", text: "Rename Active Strip...", icon: "", args: "('wm.call_panel', text='Rename Active Strip...')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(has_active)", text: "", icon: "", args: "bool(has_active)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.split", text: "Split", icon: "", args: "('sequencer.split', text='Split', text_ctxt=i18n_contexts.id_sequence)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.snap", text: "", icon: "", args: "('sequencer.snap')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.slip", text: "Slip Strips", icon: "", args: "('sequencer.slip', text='Slip Strips')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.gap_insert", text: "", icon: "", args: "('sequencer.gap_insert')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.gap_remove", text: "", icon: "", args: "('sequencer.gap_remove')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.set_range_to_strips", text: "Set Preview Range to Selected", icon: "", args: "('sequencer.set_range_to_strips', text='Set Preview Range to Selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.set_range_to_strips", text: "Set Render Range to Selected", icon: "", args: "('sequencer.set_range_to_strips', text='Set Render Range to Selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_add_transitions", text: "Add Transition", icon: "", args: "('SEQUENCER_MT_add_transitions', text='Add Transition')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.crossfade_sounds", text: "Crossfade Sounds", icon: "", args: "('sequencer.crossfade_sounds', text='Crossfade Sounds')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "sequencer.fades_add", text: "Fade", icon: "", args: "('sequencer.fades_add', 'type', text='Fade')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.fades_clear", text: "Clear Fade", icon: "", args: "('sequencer.fades_clear', text='Clear Fade')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_effect", text: "", icon: "", args: "('SEQUENCER_MT_strip_effect')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.rendersize", text: "", icon: "", args: "('sequencer.rendersize')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.images_separate", text: "", icon: "", args: "('sequencer.images_separate')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.rendersize", text: "", icon: "", args: "('sequencer.rendersize')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_make", text: "", icon: "SEQ_STRIP_META", args: "('sequencer.meta_make', icon='SEQ_STRIP_META')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_separate", text: "", icon: "", args: "('sequencer.meta_separate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.meta_toggle", text: "Toggle Meta", icon: "", args: "('sequencer.meta_toggle', text='Toggle Meta')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.connect", text: "", icon: "LINKED", args: "('sequencer.connect', icon='LINKED')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.disconnect", text: "", icon: "", args: "('sequencer.disconnect')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "col", target: "SEQUENCER_MT_strip_modifiers", text: "", icon: "MODIFIER", args: "('SEQUENCER_MT_strip_modifiers', icon='MODIFIER')" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(has_active)", text: "", icon: "", args: "bool(has_active)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator_enum", receiver: "row", target: "sequencer.strip_color_tag_set", text: "", icon: "", args: "('sequencer.strip_color_tag_set', 'color', icon_only=True)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "SEQUENCER_MT_strip_lock_mute", text: "", icon: "", args: "('SEQUENCER_MT_strip_lock_mute')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.ripple_delete", text: "Ripple Delete", icon: "", args: "('sequencer.ripple_delete', text='Ripple Delete')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.delete", text: "Delete Strip & Data", icon: "", args: "('sequencer.delete', text='Delete Strip & Data')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.delete", text: "Delete", icon: "X", args: "('sequencer.delete', text='Delete', icon='X')" },
                ],
                checks: &[
                    ("total", "Gt 0"), ("total", "Eq 2"), ("nonsound", "Eq 2"), ("total", "Eq 2"),
                    ("nonsound", "Eq 0"),
                    ("strip_type", "In {'CROSS', 'ADD', 'SUBTRACT', 'ALPHA_OVER', 'ALPHA_UNDER', 'GAMMA_CROSS', 'COMPOSITOR', 'MULTIPLY', 'WIPE', 'GLOW', 'SPEED', 'MULTICAM', 'ADJUSTMENT', 'GAUSSIAN_BLUR'}"),
                    ("strip_type", "Eq 'IMAGE'"), ("strip_type", "NotEq 'SOUND'"),
                    ("len(context.sequencer_scene.sequence_editor.meta_stack)", "Gt 0"),
                    ("strip_type", "Eq 'META'"), ("strip_type", "Eq 'META'"),
                    ("has_active.type", "Eq 'SCENE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("has_active", "context.active_strip"),
                    ("(total, nonsound)", "selected_strips_count(context)"),
                    ("strip_type", "has_active.type if has_active else None"), ("has_selection", "total > 0"),
                    ("col", "layout.column()"),
                    ("props", "col.operator('wm.call_panel', text='Rename Active Strip...')"),
                    ("props.name", "'TOPBAR_PT_name'"), ("props.keep_open", "False"),
                    ("col.enabled", "bool(has_active)"),
                    ("props", "layout.operator('sequencer.split', text='Split', text_ctxt=i18n_contexts.id_sequence)"),
                    ("props.type", "'SOFT'"), ("props.only_selected", "True"),
                    ("layout.operator('sequencer.snap').keep_offset", "True"),
                    ("layout.operator('sequencer.slip', text='Slip Strips').use_cursor_position", "False"),
                    ("layout.operator('sequencer.gap_remove').all", "False"),
                    ("layout.operator('sequencer.set_range_to_strips', text='Set Preview Range to Selected').preview", "True"),
                    ("in_meta", "len(context.sequencer_scene.sequence_editor.meta_stack) > 0"),
                    ("show_make", "has_selection"),
                    ("show_separate", "strip_type == 'META' and context.active_strip and context.active_strip.select"),
                    ("show_toggle", "in_meta or (strip_type == 'META' and has_selection)"),
                    ("layout.operator('sequencer.connect', icon='LINKED').toggle", "True"),
                    ("col", "layout.column()"), ("col.enabled", "bool(has_active)"),
                    ("row", "layout.row(align=True)"),
                    ("layout.operator('sequencer.delete', text='Delete Strip & Data').delete_data", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp", "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.copy", "Copy", "COPYDOWN", "SEQUENCER_MT_add", "ADD",
                    "sequencer.paste", "Paste", "PASTEDOWN", "sequencer.duplicate_move", "DUPLICATE",
                    "wm.call_panel", "Rename Active Strip...", "TOPBAR_PT_name", "sequencer.split", "Split",
                    "SOFT", "sequencer.snap", "sequencer.slip", "Slip Strips", "sequencer.gap_insert",
                    "sequencer.gap_remove", "sequencer.set_range_to_strips", "Set Preview Range to Selected",
                    "Set Render Range to Selected", "SEQUENCER_MT_add_transitions", "Add Transition",
                    "sequencer.crossfade_sounds", "Crossfade Sounds", "sequencer.fades_add", "type", "Fade",
                    "sequencer.fades_clear", "Clear Fade", "CROSS", "SUBTRACT", "ALPHA_OVER", "ALPHA_UNDER",
                    "GAMMA_CROSS", "COMPOSITOR", "MULTIPLY", "WIPE", "GLOW", "SPEED", "MULTICAM", "ADJUSTMENT",
                    "GAUSSIAN_BLUR", "SEQUENCER_MT_strip_effect", "IMAGE", "sequencer.rendersize",
                    "sequencer.images_separate", "SOUND", "META", "sequencer.meta_make", "SEQ_STRIP_META",
                    "sequencer.meta_separate", "sequencer.meta_toggle", "Toggle Meta", "sequencer.connect",
                    "LINKED", "sequencer.disconnect", "SEQUENCER_MT_strip_modifiers", "MODIFIER",
                    "sequencer.strip_color_tag_set", "color", "SEQUENCER_MT_strip_lock_mute",
                    "sequencer.ripple_delete", "Ripple Delete", "SCENE", "sequencer.delete",
                    "Delete Strip & Data", "Delete", "X",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_MT_context_menu", name: "draw_retime",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_add_freeze_frame_slide", text: "", icon: "", args: "('sequencer.retiming_add_freeze_frame_slide')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_add_transition_slide", text: "", icon: "", args: "('sequencer.retiming_add_transition_slide')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_segment_speed_set", text: "", icon: "", args: "('sequencer.retiming_segment_speed_set')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.retiming_key_delete", text: "Delete Retiming Keys", icon: "", args: "('sequencer.retiming_key_delete', text='Delete Retiming Keys')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "sequencer.retiming_add_freeze_frame_slide",
                    "sequencer.retiming_add_transition_slide", "sequencer.retiming_segment_speed_set",
                    "sequencer.retiming_key_delete", "Delete Retiming Keys",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.draw_retime", "self.draw_generic",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("ed", "context.sequencer_scene.sequence_editor"),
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
        name: "SEQUENCER_MT_preview_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Sequencer Preview",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Sequencer Preview'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_preview_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename...", icon: "", args: "('wm.call_panel', text='Rename...')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("props", "layout.operator('wm.call_panel', text='Rename...')"),
                    ("props.name", "'TOPBAR_PT_name'"), ("props.keep_open", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "wm.call_panel", "Rename...", "TOPBAR_PT_name",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_pivot_pie", bases: &[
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
                owner: "SEQUENCER_MT_pivot_pie", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.prop_enum", "pie.prop_enum", "pie.prop_enum", "pie.prop_enum",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sequencer_tool_settings", target: "pivot_point", text: "", icon: "", args: "(sequencer_tool_settings, 'pivot_point', value='CENTER')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sequencer_tool_settings", target: "pivot_point", text: "", icon: "", args: "(sequencer_tool_settings, 'pivot_point', value='CURSOR')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sequencer_tool_settings", target: "pivot_point", text: "", icon: "", args: "(sequencer_tool_settings, 'pivot_point', value='INDIVIDUAL_ORIGINS')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sequencer_tool_settings", target: "pivot_point", text: "", icon: "", args: "(sequencer_tool_settings, 'pivot_point', value='MEDIAN')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("sequencer_tool_settings", "context.sequencer_scene.tool_settings.sequencer_tool_settings"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "pivot_point", "CENTER", "CURSOR", "INDIVIDUAL_ORIGINS", "MEDIAN",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_view_pie", bases: &[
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
                owner: "SEQUENCER_MT_view_pie", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_all", text: "", icon: "", args: "('sequencer.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_selected", text: "Frame Selected", icon: "ZOOM_SELECTED", args: "('sequencer.view_selected', text='Frame Selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_frame", text: "", icon: "", args: "('sequencer.view_frame')" },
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
                    "sequencer.view_all", "sequencer.view_selected", "Frame Selected", "ZOOM_SELECTED",
                    "sequencer.view_frame", "anim.scene_range_frame", "Frame Preview Range",
                    "Frame Scene Range",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_preview_view_pie", bases: &[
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
                owner: "SEQUENCER_MT_preview_view_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.separator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "pie", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_all_preview", text: "", icon: "", args: "('sequencer.view_all_preview')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_selected", text: "Frame Selected", icon: "ZOOM_SELECTED", args: "('sequencer.view_selected', text='Frame Selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "separator", receiver: "pie", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "sequencer.view_zoom_ratio", text: "Zoom 1:1", icon: "", args: "('sequencer.view_zoom_ratio', text='Zoom 1:1')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("pie.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("pie.operator('sequencer.view_zoom_ratio', text='Zoom 1:1').ratio", "1"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "sequencer.view_all_preview", "sequencer.view_selected",
                    "Frame Selected", "ZOOM_SELECTED", "sequencer.view_zoom_ratio", "Zoom 1:1",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_MT_modifier_add", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Add Modifier",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "Add a compositor or sound effect to the active strip",
        bl_translation_context: "",
        bl_options: &[
            "SEARCH_ON_KEY_PRESS",
        ],
        attrs: &[
            ("bl_label", "'Add Modifier'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"),
            ("bl_description", "'Add a compositor or sound effect to the active strip'"),
            ("MODIFIER_TYPES_TO_ICONS", "{enum_it.identifier: enum_it.icon for enum_it in bpy.types.StripModifier.bl_rna.properties['type'].enum_items_static}"),
            ("MODIFIER_TYPES_TO_LABELS", "{enum_it.identifier: enum_it.name for enum_it in bpy.types.StripModifier.bl_rna.properties['type'].enum_items_static}"),
            ("MODIFIER_TYPES_I18N_CONTEXT", "bpy.types.StripModifier.bl_rna.properties['type'].translation_context"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_MT_modifier_add", name: "operator_modifier_add",
                args: &[
                    "cls", "layout", "mod_type",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.strip_modifier_add", text: "cls.MODIFIER_TYPES_TO_LABELS[mod_type]", icon: "cls.MODIFIER_TYPES_TO_ICONS[mod_type]", args: "('sequencer.strip_modifier_add', text=cls.MODIFIER_TYPES_TO_LABELS[mod_type], text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon=cls.MODIFIER_TYPES_TO_ICONS[mod_type])" },
                ],
                checks: &[],
                assignments: &[
                    ("layout.operator('sequencer.strip_modifier_add', text=cls.MODIFIER_TYPES_TO_LABELS[mod_type], text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon=cls.MODIFIER_TYPES_TO_ICONS[mod_type]).type", "mod_type"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "sequencer.strip_modifier_add",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_MT_modifier_add", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.operator", "layout.separator", "self.operator_modifier_add",
                    "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add",
                    "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add",
                    "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add",
                    "self.operator_modifier_add", "layout.menu_contents", "layout.separator",
                    "self.operator_modifier_add",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "No active strip", icon: "", args: "(text='No active strip')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "SEQUENCER_MT_modifier_add_root_catalogs", text: "", icon: "", args: "('SEQUENCER_MT_modifier_add_root_catalogs')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("layout.operator_context", "Eq 'EXEC_REGION_WIN'"), ("strip.type", "Eq 'SOUND'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("strip", "context.active_strip"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'SEQUENCER_MT_modifier_add'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "No active strip", "EXEC_REGION_WIN", "INVOKE_REGION_WIN", "WM_OT_search_single_menu",
                    "Search...", "VIEWZOOM", "SEQUENCER_MT_modifier_add", "SOUND", "SOUND_EQUALIZER", "PITCH",
                    "ECHO", "COMPRESSOR", "BRIGHT_CONTRAST", "COLOR_BALANCE", "CURVES", "HUE_CORRECT", "MASK",
                    "TONEMAP", "WHITE_BALANCE", "SEQUENCER_MT_modifier_add_root_catalogs", "COMPOSITOR",
                ],
            },
        ],
    },
    ClassDef {
        name: "SequencerButtonsPanel", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SequencerButtonsPanel", name: "has_sequencer",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.space_data.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[],
                returns: &[
                    "context.space_data.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SequencerButtonsPanel", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[
                    ("context.active_strip", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "cls.has_sequencer(context) and context.active_strip is not None",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SequencerButtonsPanel_Output", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SequencerButtonsPanel_Output", name: "has_preview",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SequencerButtonsPanel_Output", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_preview",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "cls.has_preview(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SequencerColorTagPicker", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SequencerColorTagPicker", name: "has_sequencer",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.space_data.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[],
                returns: &[
                    "context.space_data.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SequencerColorTagPicker", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[
                    ("context.active_strip", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "cls.has_sequencer(context) and context.active_strip is not None",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_cache_settings", bases: &[
            "SequencerButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Cache Settings",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Cache",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Cache Settings'"), ("bl_category", "'Cache'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_cache_settings", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "cls.has_sequencer(context) and context.sequencer_scene and context.sequencer_scene.sequence_editor",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_cache_settings", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "use_prefetch", text: "", icon: "", args: "(ed, 'use_prefetch')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Cache', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "use_cache_raw", text: "Raw", icon: "", args: "(ed, 'use_cache_raw', text='Raw')" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "use_cache_final", text: "Final", icon: "", args: "(ed, 'use_cache_final', text='Final')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("ed", "context.sequencer_scene.sequence_editor"), ("col", "layout.column()"),
                    ("col", "layout.column(heading='Cache', align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "use_prefetch", "Cache", "use_cache_raw", "Raw", "use_cache_final", "Final",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_cache_view_settings", bases: &[
            "SequencerButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Display",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Cache",
        bl_parent_id: "SEQUENCER_PT_cache_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Display'"), ("bl_category", "'Cache'"),
            ("bl_parent_id", "'SEQUENCER_PT_cache_settings'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_cache_view_settings", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "cls.has_sequencer(context) and context.sequencer_scene and context.sequencer_scene.sequence_editor",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_cache_view_settings", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- cache_settings", target: "show_cache", text: "", icon: "", args: "(cache_settings, 'show_cache', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("cache_settings", "context.space_data.cache_overlay"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_cache", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_cache_view_settings", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "layout.box", "col.column", "col.split",
                    "split.label", "split.label", "iface_().format", "iface_", "col.split", "split.label",
                    "split.label", "iface_().format", "iface_", "col.split", "split.label", "split.label",
                    "iface_().format", "iface_",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "cache_settings.show_cache", text: "", icon: "", args: "cache_settings.show_cache" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Cache', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- cache_settings", target: "show_cache_raw", text: "Raw", icon: "", args: "(cache_settings, 'show_cache_raw', text='Raw')" },
                    LayoutNode { kind: "prop", receiver: "col <- cache_settings", target: "show_cache_final_out", text: "Final", icon: "", args: "(cache_settings, 'show_cache_final_out', text='Final')" },
                    LayoutNode { kind: "box", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "split", receiver: "col", target: "", text: "", icon: "", args: "(factor=col.property_split_factor, align=True)" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "Current Cache Size", icon: "", args: "(text='Current Cache Size')" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "iface_('{:d} MB').format(cache_raw_size + cache_final_size)", icon: "", args: "(text=iface_('{:d} MB').format(cache_raw_size + cache_final_size), translate=False)" },
                    LayoutNode { kind: "split", receiver: "col", target: "", text: "", icon: "", args: "(factor=col.property_split_factor, align=True)" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "Raw", icon: "", args: "(text='Raw')" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "iface_('{:d} MB').format(cache_raw_size)", icon: "", args: "(text=iface_('{:d} MB').format(cache_raw_size), translate=False)" },
                    LayoutNode { kind: "split", receiver: "col", target: "", text: "", icon: "", args: "(factor=col.property_split_factor, align=True)" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "Final", icon: "", args: "(text='Final')" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "iface_('{:d} MB').format(cache_final_size)", icon: "", args: "(text=iface_('{:d} MB').format(cache_final_size), translate=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("cache_settings", "context.space_data.cache_overlay"),
                    ("ed", "context.sequencer_scene.sequence_editor"),
                    ("layout.active", "cache_settings.show_cache"),
                    ("col", "layout.column(heading='Cache', align=True)"),
                    ("show_developer_ui", "context.preferences.view.show_developer_ui"),
                    ("show_cache_size", "show_developer_ui and (ed.use_cache_raw or ed.use_cache_final)"),
                    ("cache_raw_size", "ed.cache_raw_size"), ("cache_final_size", "ed.cache_final_size"),
                    ("col", "layout.box()"), ("col", "col.column(align=True)"),
                    ("split", "col.split(factor=col.property_split_factor, align=True)"),
                    ("split.alignment", "'RIGHT'"), ("split.alignment", "'LEFT'"),
                    ("split", "col.split(factor=col.property_split_factor, align=True)"),
                    ("split.alignment", "'RIGHT'"), ("split.alignment", "'LEFT'"),
                    ("split", "col.split(factor=col.property_split_factor, align=True)"),
                    ("split.alignment", "'RIGHT'"), ("split.alignment", "'LEFT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "Cache", "show_cache_raw", "Raw", "show_cache_final_out", "Final", "RIGHT",
                    "Current Cache Size", "LEFT", "{:d} MB",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_proxy_settings", bases: &[
            "SequencerButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Proxy Settings",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Proxy",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Proxy Settings'"), ("bl_category", "'Proxy'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_proxy_settings", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "cls.has_sequencer(context) and context.sequencer_scene and context.sequencer_scene.sequence_editor",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_proxy_settings", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column_flow", "flow.prop", "flow.prop", "layout.column", "col.operator",
                    "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column_flow", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "flow <- ed", target: "proxy_storage", text: "Storage", icon: "", args: "(ed, 'proxy_storage', text='Storage')" },
                    LayoutNode { kind: "prop", receiver: "flow <- ed", target: "proxy_dir", text: "Directory", icon: "", args: "(ed, 'proxy_dir', text='Directory')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.enable_proxies", text: "", icon: "", args: "('sequencer.enable_proxies')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "sequencer.rebuild_proxy", text: "", icon: "", args: "('sequencer.rebuild_proxy')" },
                ],
                checks: &[
                    ("ed.proxy_storage", "Eq 'PROJECT'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("ed", "context.sequencer_scene.sequence_editor"), ("flow", "layout.column_flow()"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "proxy_storage", "Storage", "PROJECT", "proxy_dir", "Directory",
                    "sequencer.enable_proxies", "sequencer.rebuild_proxy",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_strip_proxy", bases: &[
            "SequencerButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Strip Proxy",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Proxy",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Strip Proxy'"), ("bl_category", "'Proxy'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_strip_proxy", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_sequencer",
                ],
                layout: &[],
                checks: &[
                    ("strip.type", "In {'MOVIE', 'IMAGE'}"),
                ],
                assignments: &[
                    ("strip", "context.active_strip"),
                ],
                returns: &[
                    "False", "False", "strip.type in {'MOVIE', 'IMAGE'}",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "MOVIE", "IMAGE",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_strip_proxy", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- strip", target: "use_proxy", text: "", icon: "", args: "(strip, 'use_proxy', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("strip", "context.active_strip"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_proxy", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_strip_proxy", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "layout.row", "row.prop",
                    "row.prop", "row.prop", "row.prop", "layout.prop", "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Custom Proxy')" },
                    LayoutNode { kind: "prop", receiver: "col <- proxy", target: "use_proxy_custom_directory", text: "Directory", icon: "", args: "(proxy, 'use_proxy_custom_directory', text='Directory')" },
                    LayoutNode { kind: "prop", receiver: "col <- proxy", target: "directory", text: "", icon: "", args: "(proxy, 'directory')" },
                    LayoutNode { kind: "prop", receiver: "col <- proxy", target: "use_proxy_custom_file", text: "File", icon: "", args: "(proxy, 'use_proxy_custom_file', text='File')" },
                    LayoutNode { kind: "prop", receiver: "col <- proxy", target: "filepath", text: "", icon: "", args: "(proxy, 'filepath')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Resolutions', align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- strip.proxy", target: "build_25", text: "", icon: "", args: "(strip.proxy, 'build_25', toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- strip.proxy", target: "build_50", text: "", icon: "", args: "(strip.proxy, 'build_50', toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- strip.proxy", target: "build_75", text: "", icon: "", args: "(strip.proxy, 'build_75', toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- strip.proxy", target: "build_100", text: "", icon: "", args: "(strip.proxy, 'build_100', toggle=True)" },
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- proxy", target: "use_overwrite", text: "", icon: "", args: "(proxy, 'use_overwrite')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- proxy", target: "quality", text: "Quality", icon: "", args: "(proxy, 'quality', text='Quality')" },
                ],
                checks: &[
                    ("ed.proxy_storage", "Eq 'PER_STRIP'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("ed", "context.sequencer_scene.sequence_editor"), ("strip", "context.active_strip"),
                    ("proxy", "strip.proxy"), ("col", "layout.column(heading='Custom Proxy')"),
                    ("row", "layout.row(heading='Resolutions', align=True)"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PER_STRIP", "Custom Proxy", "use_proxy_custom_directory", "Directory", "directory",
                    "use_proxy_custom_file", "File", "filepath", "Resolutions", "build_25", "build_50",
                    "build_75", "build_100", "use_overwrite", "quality", "Quality",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_preview", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "Scene Strip Display",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Scene Strip Display'"), ("bl_space_type", "'SEQUENCE_EDITOR'"),
            ("bl_region_type", "'UI'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_preview", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "SequencerButtonsPanel_Output.poll",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "SequencerButtonsPanel_Output.poll(context) and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_preview", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- render", target: "sequencer_gl_preview", text: "Shading", icon: "", args: "(render, 'sequencer_gl_preview', text='Shading')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Workbench')" },
                    LayoutNode { kind: "prop", receiver: "col <- render", target: "use_sequencer_override_scene_strip", text: "Override Render Settings", icon: "", args: "(render, 'use_sequencer_override_scene_strip', text='Override Render Settings')" },
                ],
                checks: &[
                    ("render.sequencer_gl_preview", "In {'SOLID', 'WIREFRAME'}"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("render", "context.sequencer_scene.render"),
                    ("col", "layout.column()"), ("col", "layout.column(heading='Workbench')"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "sequencer_gl_preview", "Shading", "SOLID", "WIREFRAME", "Workbench",
                    "use_sequencer_override_scene_strip", "Override Render Settings",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_view", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "View Settings",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View Settings'"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "layout.column", "col.prop", "layout.column", "col.prop",
                    "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "proxy_render_size", text: "", icon: "", args: "(st, 'proxy_render_size')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "use_proxies", text: "", icon: "", args: "(st, 'use_proxies')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "display_channel", text: "Channel", icon: "", args: "(st, 'display_channel', text='Channel')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "show_overexposed", text: "", icon: "", args: "(st, 'show_overexposed')" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "show_missing_media", text: "", icon: "", args: "(ed, 'show_missing_media')" },
                ],
                checks: &[
                    ("st.proxy_render_size", "In {'NONE', 'SCENE'}"), ("st.display_mode", "Eq 'IMAGE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("st", "context.space_data"),
                    ("ed", "context.sequencer_scene.sequence_editor"), ("col", "layout.column()"),
                    ("col", "layout.column()"), ("col.enabled", "False"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "proxy_render_size", "NONE", "SCENE", "use_proxies", "display_channel", "Channel", "IMAGE",
                    "show_overexposed", "show_missing_media",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_view_cursor", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "2D Cursor",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_category", "'View'"), ("bl_label", "'2D Cursor'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_view_cursor", name: "draw",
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
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cursor_location", text: "Location", icon: "", args: "(st, 'cursor_location', text='Location')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "cursor_location", "Location",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_frame_overlay", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "Frame Overlay",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Frame Overlay'"), ("bl_category", "'View'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_frame_overlay", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "SequencerButtonsPanel_Output.poll",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "False", "SequencerButtonsPanel_Output.poll(context)",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_frame_overlay", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- ed", target: "show_overlay_frame", text: "", icon: "", args: "(ed, 'show_overlay_frame', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("scene", "context.sequencer_scene"), ("ed", "scene.sequence_editor"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_overlay_frame", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_frame_overlay", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.column", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_PREVIEW'", text: "", icon: "", args: "'INVOKE_REGION_PREVIEW'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sequencer.view_ghost_border", text: "Set Overlay Region", icon: "", args: "('sequencer.view_ghost_border', text='Set Overlay Region')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "ed.show_overlay_frame", text: "", icon: "", args: "ed.show_overlay_frame" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "overlay_frame", text: "Frame Offset", icon: "", args: "(ed, 'overlay_frame', text='Frame Offset')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "overlay_frame_type", text: "", icon: "", args: "(st, 'overlay_frame_type')" },
                    LayoutNode { kind: "prop", receiver: "col <- ed", target: "use_overlay_frame_lock", text: "", icon: "", args: "(ed, 'use_overlay_frame_lock')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_PREVIEW'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("st", "context.space_data"),
                    ("scene", "context.sequencer_scene"), ("ed", "scene.sequence_editor"),
                    ("layout.active", "ed.show_overlay_frame"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_PREVIEW", "sequencer.view_ghost_border", "Set Overlay Region",
                    "INVOKE_DEFAULT", "overlay_frame", "Frame Offset", "overlay_frame_type",
                    "use_overlay_frame_lock",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_view_safe_areas", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "Safe Areas",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Safe Areas'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas", name: "poll",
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
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"), ("st.display_mode", "Eq 'IMAGE'"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                    ("is_preview", "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                returns: &[
                    "is_preview and st.display_mode == 'IMAGE' and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW", "IMAGE",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- overlay_settings", target: "show_safe_areas", text: "", icon: "", args: "(overlay_settings, 'show_safe_areas', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("overlay_settings", "context.space_data.preview_overlay"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_safe_areas", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.column", "sub.prop", "sub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay_settings.show_safe_areas", text: "", icon: "", args: "overlay_settings.show_safe_areas" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "sub <- safe_data", target: "title", text: "", icon: "", args: "(safe_data, 'title', slider=True)" },
                    LayoutNode { kind: "prop", receiver: "sub <- safe_data", target: "action", text: "", icon: "", args: "(safe_data, 'action', slider=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("overlay_settings", "context.space_data.preview_overlay"),
                    ("safe_data", "context.sequencer_scene.safe_areas"),
                    ("layout.active", "overlay_settings.show_safe_areas"), ("col", "layout.column()"),
                    ("sub", "col.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "title", "action",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_view_safe_areas_center_cut", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "Center-Cut Safe Areas",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "SEQUENCER_PT_view_safe_areas",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Center-Cut Safe Areas'"), ("bl_parent_id", "'SEQUENCER_PT_view_safe_areas'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas_center_cut", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "SequencerButtonsPanel_Output.poll",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "SequencerButtonsPanel_Output.poll(context) and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas_center_cut", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay_settings.show_safe_areas", text: "", icon: "", args: "overlay_settings.show_safe_areas" },
                    LayoutNode { kind: "prop", receiver: "layout <- overlay_settings", target: "show_safe_center", text: "", icon: "", args: "(overlay_settings, 'show_safe_center', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("overlay_settings", "context.space_data.preview_overlay"),
                    ("layout.active", "overlay_settings.show_safe_areas"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_safe_center", "",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_view_safe_areas_center_cut", name: "draw",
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
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay_settings.show_safe_areas and overlay_settings.show_safe_center", text: "", icon: "", args: "overlay_settings.show_safe_areas and overlay_settings.show_safe_center" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- safe_data", target: "title_center", text: "", icon: "", args: "(safe_data, 'title_center', slider=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- safe_data", target: "action_center", text: "", icon: "", args: "(safe_data, 'action_center', slider=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("safe_data", "context.sequencer_scene.safe_areas"),
                    ("overlay_settings", "context.space_data.preview_overlay"),
                    ("layout.active", "overlay_settings.show_safe_areas and overlay_settings.show_safe_center"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "title_center", "action_center",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_view_composition_guides", bases: &[
            "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "Composition Guides",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Composition Guides'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
            ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_view_composition_guides", name: "poll",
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
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"), ("st.display_mode", "Eq 'IMAGE'"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                    ("is_preview", "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                returns: &[
                    "is_preview and st.display_mode == 'IMAGE' and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW", "IMAGE",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_view_composition_guides", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "DATA_PT_camera_display_composition_guides.draw_panel",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay_settings.show_composition_guides", text: "", icon: "", args: "overlay_settings.show_composition_guides" },
                ],
                checks: &[],
                assignments: &[
                    ("overlay_settings", "context.space_data.preview_overlay"),
                    ("self.layout.active", "overlay_settings.show_composition_guides"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_annotation", bases: &[
            "AnnotationDataPanel", "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_annotation", name: "has_preview",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_annotation", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.has_preview",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "cls.has_preview(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_annotation_onion", bases: &[
            "AnnotationOnionSkin", "SequencerButtonsPanel_Output", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "SEQUENCER_PT_annotation",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
            ("bl_parent_id", "'SEQUENCER_PT_annotation'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_annotation_onion", name: "has_preview",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'}",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_annotation_onion", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "type", "cls.has_preview",
                ],
                layout: &[],
                checks: &[
                    ("context.annotation_data_owner", "Is None"),
                    ("type(context.annotation_data_owner)", "Is bpy.types.Object"), ("gpl", "Is None"),
                ],
                assignments: &[
                    ("gpl", "context.active_annotation_layer"),
                ],
                returns: &[
                    "False", "False", "False", "cls.has_preview(context)",
                ],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_custom_props", bases: &[
            "SequencerButtonsPanel", "PropertyPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Strip",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_WORKBENCH'}"), ("_context_path", "'active_strip'"),
            ("_property_type", "(bpy.types.Strip,)"), ("bl_category", "'Strip'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "SEQUENCER_PT_edit_mode", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Edit Mode",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Edit Mode'"), ("bl_ui_units_x", "11"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_edit_mode", name: "poll",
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
                    ("context.sequencer_scene", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "context.sequencer_scene is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "SEQUENCER_PT_edit_mode", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop",
                    "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Ripple", icon: "", args: "(text='Ripple')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Edit')" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "ripple_all_channels", text: "", icon: "", args: "(sequencer_tool_settings, 'ripple_all_channels')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "ripple_markers", text: "", icon: "", args: "(sequencer_tool_settings, 'ripple_markers')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Add')" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "ripple_insert", text: "", icon: "", args: "(sequencer_tool_settings, 'ripple_insert')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Remove')" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "ripple_clear_ranges", text: "", icon: "", args: "(sequencer_tool_settings, 'ripple_clear_ranges')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("sequencer_tool_settings", "context.sequencer_scene.tool_settings.sequencer_tool_settings"),
                    ("col", "layout.column(heading='Edit')"), ("col.use_property_split", "True"),
                    ("col", "layout.column(heading='Add')"), ("col.use_property_split", "True"),
                    ("col", "layout.column(heading='Remove')"), ("col.use_property_split", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Ripple", "Edit", "ripple_all_channels", "ripple_markers", "Add", "ripple_insert",
                    "Remove", "ripple_clear_ranges",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "''"),
            ("bl_ui_units_x", "11"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_snapping", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_preview_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Preview Snapping",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_snapping",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_snapping'"), ("bl_label", "'Preview Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_preview_snapping", name: "poll",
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
                    ("st.view_type", "In {'PREVIEW', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'PREVIEW', 'SEQUENCER_PREVIEW'} and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PREVIEW", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_preview_snapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Snap to', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_borders", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_borders')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_center", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_center')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_strips_preview", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_strips_preview')" },
                ],
                checks: &[],
                assignments: &[
                    ("tool_settings", "context.tool_settings"),
                    ("sequencer_tool_settings", "tool_settings.sequencer_tool_settings"),
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("col", "layout.column(heading='Snap to', align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Snap to", "snap_to_borders", "snap_to_center", "snap_to_strips_preview",
                ],
            },
        ],
    },
    ClassDef {
        name: "SEQUENCER_PT_sequencer_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Sequencer Snapping",
        bl_space_type: "SEQUENCE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "SEQUENCER_PT_snapping",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SEQUENCE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'SEQUENCER_PT_snapping'"), ("bl_label", "'Sequencer Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_snapping", name: "poll",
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
                    ("st.view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"),
                ],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "st.view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'} and context.sequencer_scene",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "SEQUENCER", "SEQUENCER_PREVIEW",
                ],
            },
            MethodDef {
                owner: "SEQUENCER_PT_sequencer_snapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop",
                    "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Snap to', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_frame_range", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_frame_range')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_current_frame", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_current_frame')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_hold_offset", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_hold_offset')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_markers", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_markers')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_retiming_keys", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_retiming_keys')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_to_all_channels", text: "", icon: "", args: "(sequencer_tool_settings, 'snap_to_all_channels')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Ignore', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_ignore_muted", text: "Muted Strips", icon: "", args: "(sequencer_tool_settings, 'snap_ignore_muted', text='Muted Strips')" },
                    LayoutNode { kind: "prop", receiver: "col <- sequencer_tool_settings", target: "snap_ignore_sound", text: "Sound Strips", icon: "", args: "(sequencer_tool_settings, 'snap_ignore_sound', text='Sound Strips')" },
                ],
                checks: &[],
                assignments: &[
                    ("tool_settings", "context.tool_settings"),
                    ("sequencer_tool_settings", "tool_settings.sequencer_tool_settings"),
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("col", "layout.column(heading='Snap to', align=True)"),
                    ("col", "layout.column(heading='Ignore', align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Snap to", "snap_to_frame_range", "snap_to_current_frame", "snap_to_hold_offset",
                    "snap_to_markers", "snap_to_retiming_keys", "snap_to_all_channels", "Ignore",
                    "snap_ignore_muted", "Muted Strips", "snap_ignore_sound", "Sound Strips",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "_space_view_types",
        args: &[
            "st",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[],
        layout: &[],
        checks: &[
            ("view_type", "In {'SEQUENCER', 'SEQUENCER_PREVIEW'}"), ("view_type", "Eq 'PREVIEW'"),
        ],
        assignments: &[
            ("view_type", "st.view_type"),
        ],
        returns: &[
            "(view_type in {'SEQUENCER', 'SEQUENCER_PREVIEW'}, view_type == 'PREVIEW')",
        ],
        control_flow: &[],
        nested: &[],
        strings: &[
            "SEQUENCER", "SEQUENCER_PREVIEW", "PREVIEW",
        ],
    },
    MethodDef {
        owner: "", name: "selected_strips_count",
        args: &[
            "context",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "getattr", "len", "sum",
        ],
        layout: &[],
        checks: &[
            ("selected_strips", "Is None"), ("strip.type", "NotEq 'SOUND'"),
        ],
        assignments: &[
            ("selected_strips", "getattr(context, 'selected_strips', None)"),
            ("total_count", "len(selected_strips)"),
            ("nonsound_count", "sum((1 for strip in selected_strips if strip.type != 'SOUND'))"),
        ],
        returns: &[
            "(0, 0)", "(total_count, nonsound_count)",
        ],
        control_flow: &[
            "If", "GeneratorExp",
        ],
        nested: &[],
        strings: &[
            "selected_strips", "SOUND",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 73);
        assert_eq!(REGISTERED_CLASSES.len(), 68);
        assert_eq!(FUNCTIONS.len(), 2);
        assert_eq!(CLASSES[0].name, "SEQUENCER_PT_active_tool");
        assert!(is_registered("SEQUENCER_MT_change"));
        assert!(!is_registered("SEQUENCER_MT_view_render"));
        assert_eq!(layout_node_count(), 673);
        assert!(layout_operator_targets().contains(&"anim.previewrange_set"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("SEQUENCER_PT_active_tool").unwrap();
        assert_eq!(class.bl_space_type, "SEQUENCE_EDITOR");
        assert_eq!(class.bl_region_type, "UI");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("SEQUENCER_PT_active_tool").is_some());
        assert!(!classes_in_space("SEQUENCE_EDITOR").is_empty());
    }

    #[test]
    fn sequencer_view_logic() {
        assert_eq!(space_view_types("SEQUENCER"), (true, false));
        assert_eq!(space_view_types("SEQUENCER_PREVIEW"), (true, false));
        assert_eq!(space_view_types("PREVIEW"), (false, true));
        assert_eq!(selected_strips_count(None), (0, 0));
        assert_eq!(selected_strips_count(Some(&["MOVIE", "SOUND", "TEXT"])),
                   (3, 2));
        assert!(preview_panel_poll("SEQUENCER_PREVIEW", true));
        assert!(!preview_panel_poll("SEQUENCER", true));
        assert!(!preview_panel_poll("PREVIEW", false));
        assert!(sequencer_panel_poll("SEQUENCER"));
        assert!(!sequencer_panel_poll("PREVIEW"));
    }
}
