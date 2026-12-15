//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_dopesheet.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_dopesheet.py";
pub const ORIGINAL_LINES: u32 = 1131;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy dope-sheet/action/grease-pencil objects not modelled";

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


/// Whether the dope-sheet filter row is in the action editor: not the NLA
/// editor, and the space mode is ACTION.
pub fn is_action_editor(area_type: &str, space_mode: &str) -> bool {
    area_type != "NLA_EDITOR" && space_mode == "ACTION"
}

/// Filter toggle properties drawn by `dopesheet_filter`, in draw order.
pub fn dopesheet_filter_properties(
    area_type: &str,
    space_mode: &str,
    use_new_animfilter: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if is_action_editor(area_type, space_mode) {
        out.push("show_only_slot_of_active_object");
    }
    out.push("show_only_selected");
    out.push("show_hidden");
    if use_new_animfilter {
        out.push("use_minimal_grouping");
    }
    if area_type == "NLA_EDITOR" {
        out.push("show_missing_nla");
    } else {
        out.push("show_only_errors");
    }
    out
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel",
    "bl_ui.properties_data_grease_pencil: GreasePencil_LayerMaskPanel, GreasePencil_LayerTransformPanel, GreasePencil_LayerRelationsPanel, GreasePencil_LayerAdjustmentsPanel, GreasePencil_LayerDisplayPanel",
    "bl_ui.space_time: playback_controls", "bl_ui.properties_data_mesh: draw_shape_key_properties",
    "rna_prop_ui: PropertyPanel",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "DOPESHEET_HT_header", "DOPESHEET_HT_playback_controls", "DOPESHEET_PT_proportional_edit",
    "DOPESHEET_MT_editor_menus", "DOPESHEET_MT_view", "DOPESHEET_MT_cache", "DOPESHEET_MT_select",
    "DOPESHEET_MT_marker", "DOPESHEET_MT_channel", "DOPESHEET_MT_action", "DOPESHEET_MT_key",
    "DOPESHEET_MT_key_transform", "DOPESHEET_MT_gpencil_channel", "DOPESHEET_MT_delete",
    "DOPESHEET_MT_context_menu", "DOPESHEET_MT_channel_context_menu", "DOPESHEET_MT_snap_pie",
    "DOPESHEET_MT_view_pie", "DOPESHEET_PT_filters", "DOPESHEET_PT_action", "DOPESHEET_PT_action_slot",
    "DOPESHEET_PT_custom_props_action", "DOPESHEET_PT_snapping", "DOPESHEET_PT_grease_pencil_mode",
    "DOPESHEET_PT_grease_pencil_layer_masks", "DOPESHEET_PT_grease_pencil_layer_transform",
    "DOPESHEET_PT_grease_pencil_layer_adjustments", "DOPESHEET_PT_grease_pencil_layer_relations",
    "DOPESHEET_PT_grease_pencil_layer_display", "DOPESHEET_PT_ShapeKey", "DOPESHEET_PT_overlay",
    "DOPESHEET_PT_dopesheet_overlay",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "DopesheetFilterPopoverBase", bases: &[],
        bl_idname: "",
        bl_label: "Filters",
        bl_space_type: "",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'HEADER'"), ("bl_label", "'Filters'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DopesheetFilterPopoverBase", name: "draw_generic_filters",
                args: &[
                    "cls", "context", "layout",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_only_selected", text: "", icon: "NONE", args: "(dopesheet, 'show_only_selected', icon='NONE')" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_hidden", text: "", icon: "NONE", args: "(dopesheet, 'show_hidden', icon='NONE')" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_missing_nla", text: "", icon: "NONE", args: "(dopesheet, 'show_missing_nla', icon='NONE')" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_only_errors", text: "", icon: "NONE", args: "(dopesheet, 'show_only_errors', icon='NONE')" },
                ],
                checks: &[
                    ("context.area.type", "Eq 'NLA_EDITOR'"),
                ],
                assignments: &[
                    ("dopesheet", "context.space_data.dopesheet"),
                    ("is_nla", "context.area.type == 'NLA_EDITOR'"), ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "NLA_EDITOR", "show_only_selected", "NONE", "show_hidden", "show_missing_nla",
                    "show_only_errors",
                ],
            },
            MethodDef {
                owner: "DopesheetFilterPopoverBase", name: "draw_search_filters",
                args: &[
                    "cls", "context", "layout", "generic_filters_only=False",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.prop", "col.row", "row.prop", "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "filter_fcurve_name", text: "", icon: "", args: "(dopesheet, 'filter_fcurve_name', text='')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "filter_text", text: "", icon: "", args: "(dopesheet, 'filter_text', text='')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "filter_collection", text: "", icon: "", args: "(dopesheet, 'filter_collection', text='')" },
                ],
                checks: &[
                    ("context.area.type", "Eq 'NLA_EDITOR'"),
                ],
                assignments: &[
                    ("dopesheet", "context.space_data.dopesheet"),
                    ("is_nla", "context.area.type == 'NLA_EDITOR'"), ("col", "layout.column(align=True)"),
                    ("row", "col.row(align=True)"), ("row", "col.row(align=True)"),
                    ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "NLA_EDITOR", "filter_fcurve_name", "", "filter_text", "filter_collection",
                ],
            },
            MethodDef {
                owner: "DopesheetFilterPopoverBase", name: "draw_standard_filters",
                args: &[
                    "cls", "context", "layout",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.grid_flow", "flow.prop", "flow.prop", "flow.prop", "flow.prop",
                    "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop", "hasattr",
                    "flow.prop", "hasattr", "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop",
                    "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop", "flow.prop",
                    "layout.separator", "layout.split", "split.column", "col.prop", "split.column", "col.prop",
                    "layout.separator", "layout.column", "col.label", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Filter by Type:", icon: "", args: "(text='Filter by Type:')" },
                    LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=2, even_rows=False, align=False)" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_scenes", text: "Scenes", icon: "", args: "(dopesheet, 'show_scenes', text='Scenes')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_nodes", text: "Node Trees", icon: "", args: "(dopesheet, 'show_nodes', text='Node Trees')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_armatures", text: "Armatures", icon: "", args: "(dopesheet, 'show_armatures', text='Armatures')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_cameras", text: "Cameras", icon: "", args: "(dopesheet, 'show_cameras', text='Cameras')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_gpencil", text: "Grease Pencil Objects", icon: "", args: "(dopesheet, 'show_gpencil', text='Grease Pencil Objects')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_lights", text: "Lights", icon: "", args: "(dopesheet, 'show_lights', text='Lights')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_meshes", text: "Meshes", icon: "", args: "(dopesheet, 'show_meshes', text='Meshes')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_curves", text: "Curves", icon: "", args: "(dopesheet, 'show_curves', text='Curves')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_lattices", text: "Lattices", icon: "", args: "(dopesheet, 'show_lattices', text='Lattices')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_metaballs", text: "Metaballs", icon: "", args: "(dopesheet, 'show_metaballs', text='Metaballs')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_hair_curves", text: "Hair Curves", icon: "", args: "(dopesheet, 'show_hair_curves', text='Hair Curves')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_pointclouds", text: "Point Clouds", icon: "", args: "(dopesheet, 'show_pointclouds', text='Point Clouds')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_volumes", text: "Volumes", icon: "", args: "(dopesheet, 'show_volumes', text='Volumes')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_lightprobes", text: "Light Probes", icon: "", args: "(dopesheet, 'show_lightprobes', text='Light Probes')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_worlds", text: "Worlds", icon: "", args: "(dopesheet, 'show_worlds', text='Worlds')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_particles", text: "Particles", icon: "", args: "(dopesheet, 'show_particles', text='Particles')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_linestyles", text: "Line Styles", icon: "", args: "(dopesheet, 'show_linestyles', text='Line Styles')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_speakers", text: "Speakers", icon: "", args: "(dopesheet, 'show_speakers', text='Speakers')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_materials", text: "Materials", icon: "", args: "(dopesheet, 'show_materials', text='Materials')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_textures", text: "Textures", icon: "", args: "(dopesheet, 'show_textures', text='Textures')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_shapekeys", text: "Shape Keys", icon: "", args: "(dopesheet, 'show_shapekeys', text='Shape Keys')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_cache_files", text: "Cache Files", icon: "", args: "(dopesheet, 'show_cache_files', text='Cache Files')" },
                    LayoutNode { kind: "prop", receiver: "flow <- dopesheet", target: "show_movieclips", text: "Movie Clips", icon: "", args: "(dopesheet, 'show_movieclips', text='Movie Clips')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_transforms", text: "Transforms", icon: "", args: "(dopesheet, 'show_transforms', text='Transforms')" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "show_modifiers", text: "Modifiers", icon: "", args: "(dopesheet, 'show_modifiers', text='Modifiers')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Options:", icon: "", args: "(text='Options:')" },
                    LayoutNode { kind: "prop", receiver: "col <- dopesheet", target: "use_datablock_sort", text: "", icon: "NONE", args: "(dopesheet, 'use_datablock_sort', icon='NONE')" },
                ],
                checks: &[],
                assignments: &[
                    ("dopesheet", "context.space_data.dopesheet"),
                    ("flow", "layout.grid_flow(row_major=True, columns=2, even_rows=False, align=False)"),
                    ("split", "layout.split()"), ("col", "split.column()"), ("col", "split.column()"),
                    ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "Filter by Type:", "show_scenes", "Scenes", "show_nodes", "Node Trees", "show_armatures",
                    "Armatures", "show_cameras", "Cameras", "show_gpencil", "Grease Pencil Objects",
                    "show_lights", "Lights", "show_meshes", "Meshes", "show_curves", "Curves", "show_lattices",
                    "Lattices", "show_metaballs", "Metaballs", "hair_curves", "show_hair_curves",
                    "Hair Curves", "pointclouds", "show_pointclouds", "Point Clouds", "show_volumes",
                    "Volumes", "show_lightprobes", "Light Probes", "show_worlds", "Worlds", "show_particles",
                    "Particles", "show_linestyles", "Line Styles", "show_speakers", "Speakers",
                    "show_materials", "Materials", "show_textures", "Textures", "show_shapekeys", "Shape Keys",
                    "show_cache_files", "Cache Files", "show_movieclips", "Movie Clips", "show_transforms",
                    "Transforms", "show_modifiers", "Modifiers", "Options:", "use_datablock_sort", "NONE",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_filters", bases: &[
            "DopesheetFilterPopoverBase", "Panel",
        ],
        bl_idname: "",
        bl_label: "Filters",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Filters'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_filters", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "DopesheetFilterPopoverBase.draw_generic_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_search_filters", "layout.separator",
                    "DopesheetFilterPopoverBase.draw_standard_filters",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- dopesheet", target: "show_summary", text: "Summary", icon: "", args: "(dopesheet, 'show_summary', text='Summary')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("ds_mode", "In {'DOPESHEET', 'ACTION', 'GPENCIL'}"), ("ds_mode", "NotEq 'DOPESHEET'"),
                    ("ds_mode", "Eq 'DOPESHEET'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("dopesheet", "context.space_data.dopesheet"),
                    ("ds_mode", "context.space_data.mode"), ("generic_filters_only", "ds_mode != 'DOPESHEET'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "show_summary", "Summary", "DOPESHEET", "ACTION", "GPENCIL",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.prop", "DOPESHEET_MT_editor_menus.draw_collapsible",
                    "DOPESHEET_HT_editor_buttons.draw_header",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "ui_mode", text: "", icon: "", args: "(st, 'ui_mode', text='')" },
                ],
                checks: &[
                    ("st.mode", "NotEq 'TIMELINE'"),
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
                    "TIMELINE", "ui_mode", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_HT_editor_buttons", bases: &[],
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
                owner: "DOPESHEET_HT_editor_buttons", name: "draw_header",
                args: &[
                    "cls", "context", "layout",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "playback_controls", "layout.separator", "cls._draw_overlay_selector",
                    "layout.separator_spacer", "cls._draw_action_selector", "layout.row", "row.operator",
                    "row.operator", "row.menu", "layout.row", "row.operator", "row.operator", "layout.row",
                    "row.operator", "row.operator", "layout.separator_spacer", "dopesheet_filter",
                    "dopesheet_filter", "layout.row", "row.prop", "row.prop", "layout.popover", "layout.row",
                    "row.prop", "row.row", "sub.popover", "layout.row", "row.prop", "row.row",
                    "sub.prop_with_popover", "cls._draw_overlay_selector",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "enable_but", text: "", icon: "", args: "enable_but" },
                    LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.layer_add", text: "", icon: "ADD", args: "('grease_pencil.layer_add', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.layer_remove", text: "", icon: "REMOVE", args: "('grease_pencil.layer_remove', icon='REMOVE', text='')" },
                    LayoutNode { kind: "menu", receiver: "row", target: "GREASE_PENCIL_MT_grease_pencil_add_layer_extra", text: "", icon: "DOWNARROW_HLT", args: "('GREASE_PENCIL_MT_grease_pencil_add_layer_extra', icon='DOWNARROW_HLT', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "enable_but", text: "", icon: "", args: "enable_but" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.channels_move", text: "", icon: "TRIA_UP", args: "('anim.channels_move', icon='TRIA_UP', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.channels_move", text: "", icon: "TRIA_DOWN", args: "('anim.channels_move', icon='TRIA_DOWN', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "enable_but", text: "", icon: "", args: "enable_but" },
                    LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.layer_isolate", text: "", icon: "RESTRICT_VIEW_ON", args: "('grease_pencil.layer_isolate', icon='RESTRICT_VIEW_ON', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.layer_isolate", text: "", icon: "LOCKED", args: "('grease_pencil.layer_isolate', icon='LOCKED', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st.dopesheet", target: "show_only_selected", text: "", icon: "", args: "(st.dopesheet, 'show_only_selected', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- st.dopesheet", target: "show_hidden", text: "", icon: "", args: "(st.dopesheet, 'show_hidden', text='')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "DOPESHEET_PT_filters", text: "", icon: "FILTER", args: "(panel='DOPESHEET_PT_filters', text='', icon='FILTER')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_anim", text: "", icon: "", args: "(tool_settings, 'use_snap_anim', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "DOPESHEET_PT_snapping", text: "", icon: "", args: "(panel='DOPESHEET_PT_snapping', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_proportional_action", text: "", icon: "", args: "(tool_settings, 'use_proportional_action', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "tool_settings.use_proportional_action", text: "", icon: "", args: "tool_settings.use_proportional_action" },
                    LayoutNode { kind: "prop_with_popover", receiver: "sub <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', text='', icon_only=True, panel='DOPESHEET_PT_proportional_edit')" },
                ],
                checks: &[
                    ("st.mode", "Eq 'TIMELINE'"), ("st.mode", "In {'ACTION', 'SHAPEKEY'}"),
                    ("st.mode", "Eq 'GPENCIL'"), ("ob", "IsNot None"), ("ob.type", "Eq 'GREASEPENCIL'"),
                    ("st.mode", "Eq 'DOPESHEET'"), ("st.mode", "Eq 'ACTION'"), ("st.mode", "Eq 'GPENCIL'"),
                    ("st.mode", "NotEq 'GPENCIL'"),
                ],
                assignments: &[
                    ("st", "context.space_data"), ("ob", "context.active_object"),
                    ("enable_but", "ob is not None and ob.type == 'GREASEPENCIL'"),
                    ("row", "layout.row(align=True)"), ("row.enabled", "enable_but"),
                    ("row", "layout.row(align=True)"), ("row.enabled", "enable_but"),
                    ("row.operator('anim.channels_move', icon='TRIA_UP', text='').direction", "'UP'"),
                    ("row.operator('anim.channels_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"),
                    ("row", "layout.row(align=True)"), ("row.enabled", "enable_but"),
                    ("row.operator('grease_pencil.layer_isolate', icon='RESTRICT_VIEW_ON', text='').affect_visibility", "True"),
                    ("row.operator('grease_pencil.layer_isolate', icon='LOCKED', text='').affect_visibility", "False"),
                    ("row", "layout.row(align=True)"), ("tool_settings", "context.tool_settings"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "tool_settings.use_proportional_action"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "TIMELINE", "ACTION", "SHAPEKEY", "GPENCIL", "GREASEPENCIL", "grease_pencil.layer_add",
                    "ADD", "", "grease_pencil.layer_remove", "REMOVE",
                    "GREASE_PENCIL_MT_grease_pencil_add_layer_extra", "DOWNARROW_HLT", "anim.channels_move",
                    "TRIA_UP", "UP", "TRIA_DOWN", "DOWN", "grease_pencil.layer_isolate", "RESTRICT_VIEW_ON",
                    "LOCKED", "DOPESHEET", "show_only_selected", "show_hidden", "DOPESHEET_PT_filters",
                    "FILTER", "use_snap_anim", "DOPESHEET_PT_snapping", "use_proportional_action",
                    "proportional_edit_falloff", "DOPESHEET_PT_proportional_edit",
                ],
            },
            MethodDef {
                owner: "DOPESHEET_HT_editor_buttons", name: "_draw_overlay_selector",
                args: &[
                    "cls", "context", "layout",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.prop", "row.row", "sub.popover",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- overlays", target: "show_overlays", text: "", icon: "OVERLAY", args: "(overlays, 'show_overlays', text='', icon='OVERLAY')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "DOPESHEET_PT_overlay", text: "", icon: "", args: "(panel='DOPESHEET_PT_overlay', text='')" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "overlays.show_overlays", text: "", icon: "", args: "overlays.show_overlays" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("overlays", "st.overlays"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "overlays.show_overlays"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_overlays", "", "OVERLAY", "DOPESHEET_PT_overlay",
                ],
            },
            MethodDef {
                owner: "DOPESHEET_HT_editor_buttons", name: "_draw_action_selector",
                args: &[
                    "cls", "context", "layout",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls._get_animated_id", "layout.row", "row.template_action", "row.context_pointer_set",
                    "row.template_search",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "template_action", receiver: "row", target: "animated_id", text: "", icon: "", args: "(animated_id, new='action.new', unlink='action.unlink')" },
                    LayoutNode { kind: "context_pointer_set", receiver: "row", target: "animated_id", text: "", icon: "", args: "('animated_id', animated_id)" },
                    LayoutNode { kind: "template_search", receiver: "row", target: "adt", text: "", icon: "", args: "(adt, 'action_slot', adt, 'action_suitable_slots', new='anim.slot_new_for_id', unlink='anim.slot_unassign_from_id')" },
                ],
                checks: &[],
                assignments: &[
                    ("animated_id", "cls._get_animated_id(context)"), ("row", "layout.row()"),
                    ("row.enabled", "False"), ("adt", "animated_id and animated_id.animation_data"),
                ],
                returns: &[
                    "", "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "action.new", "action.unlink", "animated_id", "action_slot", "action_suitable_slots",
                    "anim.slot_new_for_id", "anim.slot_unassign_from_id",
                ],
            },
            MethodDef {
                owner: "DOPESHEET_HT_editor_buttons", name: "_get_animated_id",
                args: &[
                    "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "getattr", "print",
                    "\"Dope Sheet mode '{:s}' not expected to have an Action selector\".format",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"),
                ],
                returns: &[
                    "context.object", "getattr(context.object.data, 'shape_keys', None)", "context.object",
                ],
                control_flow: &[
                    "Match",
                ],
                nested: &[],
                strings: &[
                    "ACTION", "SHAPEKEY", "shape_keys",
                    "Dope Sheet mode '{:s}' not expected to have an Action selector",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_HT_playback_controls", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "FOOTER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'FOOTER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_HT_playback_controls", name: "draw",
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
        name: "DOPESHEET_PT_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Snapping",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_snapping", name: "draw",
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
        name: "DOPESHEET_PT_proportional_edit", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Proportional Editing",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Proportional Editing'"), ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_proportional_edit", name: "draw",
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
                    LayoutNode { kind: "set:active", receiver: "col", target: "tool_settings.use_proportional_action", text: "", icon: "", args: "tool_settings.use_proportional_action" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_size", text: "", icon: "", args: "(tool_settings, 'proportional_size')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("col", "layout.column()"), ("col.active", "tool_settings.use_proportional_action"),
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
        name: "DOPESHEET_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "DOPESHEET_MT_editor_menus",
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
            ("bl_idname", "'DOPESHEET_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.row", "sub.menu", "sub.menu", "layout.menu", "layout.menu",
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "menu", receiver: "sub", target: "TIME_MT_view", text: "", icon: "", args: "('TIME_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "sub", target: "DOPESHEET_MT_marker", text: "", icon: "", args: "('DOPESHEET_MT_marker')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_view", text: "", icon: "", args: "('DOPESHEET_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_select", text: "", icon: "", args: "('DOPESHEET_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_marker", text: "", icon: "", args: "('DOPESHEET_MT_marker')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_channel", text: "", icon: "", args: "('DOPESHEET_MT_channel')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_gpencil_channel", text: "", icon: "", args: "('DOPESHEET_MT_gpencil_channel')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_key", text: "", icon: "", args: "('DOPESHEET_MT_key')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_action", text: "", icon: "", args: "('DOPESHEET_MT_action')" },
                ],
                checks: &[
                    ("st.mode", "Eq 'TIMELINE'"), ("layout.direction", "Eq 'VERTICAL'"),
                    ("st.mode", "Eq 'DOPESHEET'"), ("st.mode", "Eq 'ACTION'"), ("active_action", "IsNot None"),
                    ("st.mode", "Eq 'GPENCIL'"), ("st.mode", "In {'ACTION', 'SHAPEKEY'}"),
                    ("active_action", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("active_action", "context.active_action"),
                    ("horizontal", "layout.direction == 'VERTICAL'"), ("row", "layout.row()"),
                    ("sub", "row.row(align=True)"), ("sub", "layout"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "TIMELINE", "VERTICAL", "TIME_MT_view", "DOPESHEET_MT_marker", "DOPESHEET_MT_view",
                    "DOPESHEET_MT_select", "DOPESHEET", "ACTION", "DOPESHEET_MT_channel", "GPENCIL",
                    "DOPESHEET_MT_gpencil_channel", "DOPESHEET_MT_key", "SHAPEKEY", "DOPESHEET_MT_action",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_view", bases: &[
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
                owner: "DOPESHEET_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.prop", "layout.separator", "layout.prop",
                    "layout.column", "col.prop", "layout.prop", "layout.prop", "layout.prop",
                    "layout.separator", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "", icon: "", args: "(st, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_hud", text: "", icon: "", args: "(st, 'show_region_hud')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_channels", text: "", icon: "", args: "(st, 'show_region_channels')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_footer", text: "Playback Controls", icon: "", args: "(st, 'show_region_footer', text='Playback Controls')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.view_selected", text: "", icon: "", args: "('action.view_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.view_all", text: "", icon: "", args: "('action.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Preview Range", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Scene Range", icon: "", args: "('anim.scene_range_frame', text='Frame Scene Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.view_frame", text: "", icon: "", args: "('action.view_frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st.dopesheet", target: "use_multi_word_filter", text: "Multi-Word Match Search", icon: "", args: "(st.dopesheet, 'use_multi_word_filter', text='Multi-Word Match Search')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_realtime_update", text: "", icon: "", args: "(st, 'use_realtime_update')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "context.space_data.mode != 'SHAPEKEY'", text: "", icon: "", args: "context.space_data.mode != 'SHAPEKEY'" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "show_sliders", text: "", icon: "", args: "(st, 'show_sliders')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_interpolation", text: "", icon: "", args: "(st, 'show_interpolation')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_extremes", text: "", icon: "", args: "(st, 'show_extremes')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_auto_merge_keyframes", text: "", icon: "", args: "(st, 'use_auto_merge_keyframes')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_markers", text: "", icon: "", args: "(st, 'show_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_seconds", text: "", icon: "", args: "(st, 'show_seconds')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_locked_time", text: "", icon: "", args: "(st, 'show_locked_time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_set", text: "", icon: "", args: "('anim.previewrange_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.previewrange_clear", text: "", icon: "", args: "('anim.previewrange_clear')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.previewrange_set", text: "", icon: "", args: "('action.previewrange_set')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_enum", text: "Toggle Graph Editor", icon: "GRAPH", args: "('wm.context_set_enum', text='Toggle Graph Editor', icon='GRAPH')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_cache", text: "", icon: "", args: "('DOPESHEET_MT_cache')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("context.space_data.mode", "NotEq 'SHAPEKEY'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("col", "layout.column()"),
                    ("col.active", "context.space_data.mode != 'SHAPEKEY'"),
                    ("props", "layout.operator('wm.context_set_enum', text='Toggle Graph Editor', icon='GRAPH')"),
                    ("props.data_path", "'area.type'"), ("props.value", "'GRAPH_EDITOR'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "show_region_ui", "show_region_hud", "show_region_channels", "show_region_footer",
                    "Playback Controls", "action.view_selected", "action.view_all", "anim.scene_range_frame",
                    "Frame Preview Range", "Frame Scene Range", "action.view_frame", "use_multi_word_filter",
                    "Multi-Word Match Search", "use_realtime_update", "SHAPEKEY", "show_sliders",
                    "show_interpolation", "show_extremes", "use_auto_merge_keyframes", "show_markers",
                    "show_seconds", "show_locked_time", "anim.previewrange_set", "anim.previewrange_clear",
                    "action.previewrange_set", "wm.context_set_enum", "Toggle Graph Editor", "GRAPH",
                    "area.type", "GRAPH_EDITOR", "DOPESHEET_MT_cache", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_view_pie", bases: &[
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
                owner: "DOPESHEET_MT_view_pie", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.view_all", text: "", icon: "", args: "('action.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.view_selected", text: "", icon: "ZOOM_SELECTED", args: "('action.view_selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.view_frame", text: "", icon: "", args: "('action.view_frame')" },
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
                    "action.view_all", "action.view_selected", "ZOOM_SELECTED", "action.view_frame",
                    "anim.scene_range_frame", "Frame Preview Range", "Frame Scene Range",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_cache", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Cache",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Cache'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_MT_cache", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop",
                    "col.prop", "col.prop", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_cache", text: "", icon: "", args: "(st, 'show_cache')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "st.show_cache", text: "", icon: "", args: "st.show_cache" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_softbody", text: "", icon: "", args: "(st, 'cache_softbody')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_particles", text: "", icon: "", args: "(st, 'cache_particles')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_cloth", text: "", icon: "", args: "(st, 'cache_cloth')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_compositor", text: "", icon: "", args: "(st, 'cache_compositor')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_simulation_nodes", text: "", icon: "", args: "(st, 'cache_simulation_nodes')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_smoke", text: "", icon: "", args: "(st, 'cache_smoke')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_dynamicpaint", text: "", icon: "", args: "(st, 'cache_dynamicpaint')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "cache_rigidbody", text: "", icon: "", args: "(st, 'cache_rigidbody')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("col", "layout.column()"),
                    ("col.enabled", "st.show_cache"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_cache", "cache_softbody", "cache_particles", "cache_cloth", "cache_compositor",
                    "cache_simulation_nodes", "cache_smoke", "cache_dynamicpaint", "cache_rigidbody",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_select", bases: &[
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
                owner: "DOPESHEET_MT_select", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator_menu_enum", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_all", text: "All", icon: "", args: "('action.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_all", text: "None", icon: "", args: "('action.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_all", text: "Invert", icon: "", args: "('action.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_box", text: "", icon: "", args: "('action.select_box')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_box", text: "Box Select (Axis Range)", icon: "", args: "('action.select_box', text='Box Select (Axis Range)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_circle", text: "", icon: "", args: "('action.select_circle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.select_lasso", text: "", icon: "", args: "('action.select_lasso', 'mode')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_more", text: "More", icon: "", args: "('action.select_more', text='More')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_less", text: "Less", icon: "", args: "('action.select_less', text='Less')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_linked", text: "", icon: "", args: "('action.select_linked')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.select_by_type", text: "", icon: "", args: "('action.select_by_type', 'type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_column", text: "Columns on Selected Keys", icon: "", args: "('action.select_column', text='Columns on Selected Keys')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_column", text: "Column on Current Frame", icon: "", args: "('action.select_column', text='Column on Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_column", text: "Columns on Selected Markers", icon: "", args: "('action.select_column', text='Columns on Selected Markers')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_column", text: "Between Selected Markers", icon: "", args: "('action.select_column', text='Between Selected Markers')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_leftright", text: "Before Current Frame", icon: "", args: "('action.select_leftright', text='Before Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.select_leftright", text: "After Current Frame", icon: "", args: "('action.select_leftright', text='After Current Frame')" },
                ],
                checks: &[
                    ("context.space_data.mode", "NotEq 'GPENCIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('action.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('action.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('action.select_all', text='Invert').action", "'INVERT'"),
                    ("layout.operator('action.select_box').axis_range", "False"),
                    ("layout.operator('action.select_box', text='Box Select (Axis Range)').axis_range", "True"),
                    ("layout.operator('action.select_column', text='Columns on Selected Keys').mode", "'KEYS'"),
                    ("layout.operator('action.select_column', text='Column on Current Frame').mode", "'CFRA'"),
                    ("layout.operator('action.select_column', text='Columns on Selected Markers').mode", "'MARKERS_COLUMN'"),
                    ("layout.operator('action.select_column', text='Between Selected Markers').mode", "'MARKERS_BETWEEN'"),
                    ("props", "layout.operator('action.select_leftright', text='Before Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'LEFT'"),
                    ("props", "layout.operator('action.select_leftright', text='After Current Frame')"),
                    ("props.extend", "False"), ("props.mode", "'RIGHT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "action.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "action.select_box", "Box Select (Axis Range)", "action.select_circle",
                    "action.select_lasso", "mode", "GPENCIL", "action.select_more", "More",
                    "action.select_less", "Less", "action.select_linked", "action.select_by_type", "type",
                    "action.select_column", "Columns on Selected Keys", "KEYS", "Column on Current Frame",
                    "CFRA", "Columns on Selected Markers", "MARKERS_COLUMN", "Between Selected Markers",
                    "MARKERS_BETWEEN", "action.select_leftright", "Before Current Frame", "LEFT",
                    "After Current Frame", "RIGHT",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_marker", bases: &[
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
                owner: "DOPESHEET_MT_marker", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_time: marker_menu_generic",
                ],
                calls: &[
                    "marker_menu_generic", "layout.separator", "layout.prop", "layout.operator", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_pose_markers", text: "", icon: "", args: "(st, 'show_pose_markers')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.markers_make_local", text: "", icon: "", args: "('action.markers_make_local')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_marker_sync", text: "", icon: "", args: "(st, 'use_marker_sync')" },
                ],
                checks: &[
                    ("st.mode", "In {'ACTION', 'SHAPEKEY'}"), ("st.show_pose_markers", "Is False"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "ACTION", "SHAPEKEY", "show_pose_markers", "action.markers_make_local", "use_marker_sync",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_channel", bases: &[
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
                owner: "DOPESHEET_MT_channel", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum", "layout.separator", "layout.operator",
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
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.extrapolation_type", text: "Extrapolation Mode", icon: "", args: "('action.extrapolation_type', 'type', text='Extrapolation Mode')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_expand", text: "", icon: "", args: "('anim.channels_expand')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_collapse", text: "", icon: "", args: "('anim.channels_collapse')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_move", text: "Move Channels", icon: "", args: "('anim.channels_move', 'direction', text='Move Channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_fcurves_enable", text: "", icon: "", args: "('anim.channels_fcurves_enable')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_bake", text: "", icon: "", args: "('anim.channels_bake')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.clean", text: "Clean Channels", icon: "", args: "('action.clean', text='Clean Channels')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_delete", text: "", icon: "X", args: "('anim.channels_delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_CHANNELS'"),
                    ("layout.operator('action.clean', text='Clean Channels').channels", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_CHANNELS", "anim.channels_view_selected", "anim.channels_group",
                    "Group Channels...", "anim.channels_ungroup", "anim.channels_setting_toggle", "type",
                    "anim.channels_setting_enable", "anim.channels_setting_disable",
                    "anim.channels_editable_toggle", "action.extrapolation_type", "Extrapolation Mode",
                    "anim.channels_expand", "anim.channels_collapse", "anim.channels_move", "direction",
                    "Move Channels", "anim.channels_fcurves_enable", "anim.channels_bake", "action.clean",
                    "Clean Channels", "anim.channels_delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_action", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Action",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Action'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_MT_action", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.merge_animation", text: "", icon: "", args: "('anim.merge_animation')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.separate_slots", text: "", icon: "", args: "('anim.separate_slots')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.replace_action", text: "Replace Action...", icon: "", args: "('anim.replace_action', text='Replace Action...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.replace_action_new", text: "", icon: "", args: "('anim.replace_action_new')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.replace_action_duplicate", text: "", icon: "", args: "('anim.replace_action_duplicate')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.slot_channels_move_to_new_action", text: "", icon: "", args: "('anim.slot_channels_move_to_new_action')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.push_down", text: "Push Down Action", icon: "NLA_PUSHDOWN", args: "('action.push_down', text='Push Down Action', icon='NLA_PUSHDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.stash", text: "Stash Action", icon: "FREEZE", args: "('action.stash', text='Stash Action', icon='FREEZE')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "anim.merge_animation", "anim.separate_slots", "anim.replace_action", "Replace Action...",
                    "anim.replace_action_new", "anim.replace_action_duplicate",
                    "anim.slot_channels_move_to_new_action", "action.push_down", "Push Down Action",
                    "NLA_PUSHDOWN", "action.stash", "Stash Action", "FREEZE",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_key", bases: &[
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
                owner: "DOPESHEET_MT_key", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_key_transform", text: "Transform", icon: "", args: "('DOPESHEET_MT_key_transform', text='Transform')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.mirror", text: "Mirror", icon: "", args: "('action.mirror', 'type', text='Mirror')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.snap", text: "Snap", icon: "", args: "('action.snap', 'type', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.frame_jump", text: "Jump to Selected", icon: "", args: "('action.frame_jump', text='Jump to Selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.copy", text: "", icon: "COPYDOWN", args: "('action.copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.paste", text: "", icon: "PASTEDOWN", args: "('action.paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.paste", text: "Paste Flipped", icon: "PASTEFLIPDOWN", args: "('action.paste', text='Paste Flipped', icon='PASTEFLIPDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.keyframe_insert", text: "", icon: "", args: "('action.keyframe_insert')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.duplicate_move", text: "", icon: "DUPLICATE", args: "('action.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.keyframe_type", text: "Keyframe Type", icon: "", args: "('action.keyframe_type', 'type', text='Keyframe Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.handle_type", text: "Handle Type", icon: "", args: "('action.handle_type', 'type', text='Handle Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.interpolation_type", text: "Interpolation Mode", icon: "", args: "('action.interpolation_type', 'type', text='Interpolation Mode')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.easing_type", text: "Easing Type", icon: "", args: "('action.easing_type', 'type', text='Easing Type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.bake_keys", text: "", icon: "", args: "('action.bake_keys')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.euler_filter", text: "Discontinuity (Euler) Filter", icon: "", args: "('graph.euler_filter', text='Discontinuity (Euler) Filter')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.clean", text: "", icon: "", args: "('action.clean')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.delete_breakdown", text: "", icon: "", args: "('grease_pencil.delete_breakdown')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.delete", text: "", icon: "X", args: "('action.delete', icon='X')" },
                ],
                checks: &[
                    ("ob.type", "Eq 'GREASEPENCIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("ob", "context.active_object"),
                    ("layout.operator('action.paste', text='Paste Flipped', icon='PASTEFLIPDOWN').flipped", "True"),
                    ("layout.operator('action.clean').channels", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "DOPESHEET_MT_key_transform", "Transform", "action.mirror", "type", "Mirror",
                    "action.snap", "Snap", "action.frame_jump", "Jump to Selected", "action.copy", "COPYDOWN",
                    "action.paste", "PASTEDOWN", "Paste Flipped", "PASTEFLIPDOWN", "action.keyframe_insert",
                    "action.duplicate_move", "DUPLICATE", "action.keyframe_type", "Keyframe Type",
                    "action.handle_type", "Handle Type", "action.interpolation_type", "Interpolation Mode",
                    "action.easing_type", "Easing Type", "action.bake_keys", "graph.euler_filter",
                    "Discontinuity (Euler) Filter", "action.clean", "GREASEPENCIL",
                    "grease_pencil.delete_breakdown", "action.delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_key_transform", bases: &[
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
                owner: "DOPESHEET_MT_key_transform", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Move", icon: "", args: "('transform.transform', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Extend", icon: "", args: "('transform.transform', text='Extend')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Slide", icon: "", args: "('transform.transform', text='Slide')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Scale", icon: "", args: "('transform.transform', text='Scale')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('transform.transform', text='Move').mode", "'TIME_TRANSLATE'"),
                    ("layout.operator('transform.transform', text='Extend').mode", "'TIME_EXTEND'"),
                    ("layout.operator('transform.transform', text='Slide').mode", "'TIME_SLIDE'"),
                    ("layout.operator('transform.transform', text='Scale').mode", "'TIME_SCALE'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "transform.transform", "Move", "TIME_TRANSLATE", "Extend", "TIME_EXTEND", "Slide",
                    "TIME_SLIDE", "Scale", "TIME_SCALE",
                ],
            },
        ],
    },
    ClassDef {
        name: "DopesheetActionPanelBase", bases: &[],
        bl_idname: "",
        bl_label: "Action",
        bl_space_type: "",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_region_type", "'UI'"), ("bl_label", "'Action'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DopesheetActionPanelBase", name: "draw_generic_panel",
                args: &[
                    "cls", "_context", "layout", "action",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.prop", "layout.column", "col.row", "row.prop", "row.prop",
                    "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "action.name", icon: "ACTION", args: "(text=action.name, icon='ACTION', translate=False)" },
                    LayoutNode { kind: "prop", receiver: "layout <- action", target: "use_frame_range", text: "", icon: "", args: "(action, 'use_frame_range')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "action.use_frame_range", text: "", icon: "", args: "action.use_frame_range" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- action", target: "frame_start", text: "Start", icon: "", args: "(action, 'frame_start', text='Start')" },
                    LayoutNode { kind: "prop", receiver: "row <- action", target: "frame_end", text: "End", icon: "", args: "(action, 'frame_end', text='End')" },
                    LayoutNode { kind: "prop", receiver: "col <- action", target: "use_cyclic", text: "", icon: "", args: "(action, 'use_cyclic')" },
                ],
                checks: &[],
                assignments: &[
                    ("col", "layout.column()"), ("col.active", "action.use_frame_range"),
                    ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ACTION", "use_frame_range", "frame_start", "Start", "frame_end", "End", "use_cyclic",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_custom_props_action", bases: &[
            "PropertyPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "data",
        bl_category: "Action",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_category", "'Action'"), ("bl_region_type", "'UI'"),
            ("bl_context", "'data'"), ("_context_path", "'active_action'"),
            ("_property_type", "bpy.types.Action"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_custom_props_action", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "bool",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "bool(context.active_action)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_action", bases: &[
            "DopesheetActionPanelBase", "Panel",
        ],
        bl_idname: "",
        bl_label: "Action",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Action",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_category", "'Action'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_action", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "bool",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "bool(context.active_action)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "DOPESHEET_PT_action", name: "draw",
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
                    ("action", "context.active_action"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_action_slot", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Slot",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Action",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Action'"),
            ("bl_label", "'Slot'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_action_slot", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "bool",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("action", "context.active_action"),
                ],
                returns: &[
                    "bool(action and action.slots.active)",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "DOPESHEET_PT_action_slot", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "str", "layout.split", "split.label", "split.label",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- slot", target: "name_display", text: "Name", icon: "", args: "(slot, 'name_display', text='Name')" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "Type", icon: "", args: "(text='Type')" },
                    LayoutNode { kind: "set:alignment", receiver: "split", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "idtype_label", icon: "", args: "(text=idtype_label, icon_value=slot.target_id_type_icon)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("action", "context.active_action"),
                    ("slot", "action.slots.active"),
                    ("enum_items", "slot.bl_rna.properties['target_id_type'].enum_items"),
                    ("idtype_label", "enum_items[slot.target_id_type].name"), ("idtype_label", "str(ex)"),
                    ("split", "layout.split(factor=layout.property_split_factor)"),
                    ("split.alignment", "'RIGHT'"), ("split.alignment", "'LEFT'"),
                ],
                returns: &[],
                control_flow: &[
                    "Try",
                ],
                nested: &[],
                strings: &[
                    "name_display", "Name", "target_id_type", "RIGHT", "Type", "LEFT",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_gpencil_channel", bases: &[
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
                owner: "DOPESHEET_MT_gpencil_channel", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_CHANNELS'", text: "", icon: "", args: "'INVOKE_REGION_CHANNELS'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_view_selected", text: "", icon: "", args: "('anim.channels_view_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_toggle", text: "", icon: "", args: "('anim.channels_setting_toggle')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_enable", text: "", icon: "", args: "('anim.channels_setting_enable')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_disable", text: "", icon: "", args: "('anim.channels_setting_disable')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_editable_toggle", text: "", icon: "", args: "('anim.channels_editable_toggle')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "anim.channels_move", text: "Move Channels", icon: "", args: "('anim.channels_move', 'direction', text='Move Channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_delete", text: "", icon: "X", args: "('anim.channels_delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_CHANNELS'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_CHANNELS", "anim.channels_view_selected", "anim.channels_setting_toggle",
                    "anim.channels_setting_enable", "anim.channels_setting_disable",
                    "anim.channels_editable_toggle", "anim.channels_move", "direction", "Move Channels",
                    "anim.channels_delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_delete", bases: &[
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
                owner: "DOPESHEET_MT_delete", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.delete", text: "", icon: "X", args: "('action.delete', icon='X')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.clean", text: "", icon: "", args: "('action.clean')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.clean", text: "Clean Channels", icon: "", args: "('action.clean', text='Clean Channels')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator('action.clean').channels", "False"),
                    ("layout.operator('action.clean', text='Clean Channels').channels", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "action.delete", "X", "action.clean", "Clean Channels",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Dope Sheet",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Dope Sheet'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.copy", text: "Copy", icon: "COPYDOWN", args: "('action.copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.paste", text: "Paste", icon: "PASTEDOWN", args: "('action.paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.paste", text: "Paste Flipped", icon: "PASTEFLIPDOWN", args: "('action.paste', text='Paste Flipped', icon='PASTEFLIPDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.keyframe_insert", text: "", icon: "", args: "('action.keyframe_insert')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.duplicate_move", text: "", icon: "DUPLICATE", args: "('action.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.keyframe_type", text: "Keyframe Type", icon: "", args: "('action.keyframe_type', 'type', text='Keyframe Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.handle_type", text: "Handle Type", icon: "", args: "('action.handle_type', 'type', text='Handle Type')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.interpolation_type", text: "Interpolation Mode", icon: "", args: "('action.interpolation_type', 'type', text='Interpolation Mode')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.easing_type", text: "Easing Type", icon: "", args: "('action.easing_type', 'type', text='Easing Type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.mirror", text: "Mirror", icon: "", args: "('action.mirror', 'type', text='Mirror')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "action.snap", text: "Snap", icon: "", args: "('action.snap', 'type', text='Snap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.delete_breakdown", text: "", icon: "", args: "('grease_pencil.delete_breakdown')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.delete", text: "", icon: "X", args: "('action.delete', icon='X')" },
                ],
                checks: &[
                    ("st.mode", "NotEq 'GPENCIL'"), ("st.mode", "Eq 'GPENCIL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator('action.paste', text='Paste Flipped', icon='PASTEFLIPDOWN').flipped", "True"),
                    ("layout.operator('action.keyframe_insert').type", "'SEL'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "action.copy", "Copy", "COPYDOWN", "action.paste", "Paste", "PASTEDOWN",
                    "Paste Flipped", "PASTEFLIPDOWN", "action.keyframe_insert", "SEL", "action.duplicate_move",
                    "DUPLICATE", "action.keyframe_type", "type", "Keyframe Type", "GPENCIL",
                    "action.handle_type", "Handle Type", "action.interpolation_type", "Interpolation Mode",
                    "action.easing_type", "Easing Type", "action.mirror", "Mirror", "action.snap", "Snap",
                    "grease_pencil.delete_breakdown", "EXEC_REGION_WIN", "action.delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_channel_context_menu", bases: &[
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
                owner: "DOPESHEET_MT_channel_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_CHANNELS'", text: "", icon: "", args: "'INVOKE_REGION_CHANNELS'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_view_selected", text: "", icon: "", args: "('anim.channels_view_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_enable", text: "Mute Channels", icon: "", args: "('anim.channels_setting_enable', text='Mute Channels')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_disable", text: "Unmute Channels", icon: "", args: "('anim.channels_setting_disable', text='Unmute Channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_enable", text: "Protect Channels", icon: "", args: "('anim.channels_setting_enable', text='Protect Channels')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_setting_disable", text: "Unprotect Channels", icon: "", args: "('anim.channels_setting_disable', text='Unprotect Channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_group", text: "Group Channels...", icon: "", args: "('anim.channels_group', text='Group Channels...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_ungroup", text: "", icon: "", args: "('anim.channels_ungroup')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_editable_toggle", text: "", icon: "", args: "('anim.channels_editable_toggle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "operator", text: "Extrapolation Mode", icon: "", args: "(operator, 'type', text='Extrapolation Mode')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "graph.fmodifier_add", text: "Add F-Curve Modifier", icon: "", args: "('graph.fmodifier_add', 'type', text='Add F-Curve Modifier')" },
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "graph.driver_delete_invalid", text: "", icon: "", args: "('graph.driver_delete_invalid')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.channels_delete", text: "", icon: "X", args: "('anim.channels_delete', icon='X')" },
                ],
                checks: &[
                    ("context.area.type", "Eq 'GRAPH_EDITOR'"), ("context.space_data.mode", "Eq 'DRIVERS'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("is_graph_editor", "context.area.type == 'GRAPH_EDITOR'"),
                    ("layout.operator_context", "'INVOKE_REGION_CHANNELS'"),
                    ("layout.operator('anim.channels_setting_enable', text='Mute Channels').type", "'MUTE'"),
                    ("layout.operator('anim.channels_setting_disable', text='Unmute Channels').type", "'MUTE'"),
                    ("layout.operator('anim.channels_setting_enable', text='Protect Channels').type", "'PROTECT'"),
                    ("layout.operator('anim.channels_setting_disable', text='Unprotect Channels').type", "'PROTECT'"),
                    ("operator", "'graph.extrapolation_type'"), ("operator", "'action.extrapolation_type'"),
                    ("layout.operator_menu_enum('graph.fmodifier_add', 'type', text='Add F-Curve Modifier').only_active", "False"),
                    ("layout.operator('graph.hide', text='Hide Selected Curves').unselected", "False"),
                    ("layout.operator('graph.hide', text='Hide Unselected Curves').unselected", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "GRAPH_EDITOR", "INVOKE_REGION_CHANNELS", "anim.channels_view_selected",
                    "anim.channels_setting_enable", "Mute Channels", "MUTE", "anim.channels_setting_disable",
                    "Unmute Channels", "Protect Channels", "PROTECT", "Unprotect Channels",
                    "anim.channels_group", "Group Channels...", "anim.channels_ungroup",
                    "anim.channels_editable_toggle", "graph.extrapolation_type", "action.extrapolation_type",
                    "type", "Extrapolation Mode", "graph.fmodifier_add", "Add F-Curve Modifier",
                    "graph.fmodifier_delete", "Delete F-Curve Modifiers", "graph.hide", "Hide Selected Curves",
                    "Hide Unselected Curves", "graph.reveal", "anim.channels_expand", "anim.channels_collapse",
                    "anim.channels_move", "direction", "Move Channels", "DRIVERS",
                    "graph.driver_delete_invalid", "anim.channels_delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_MT_snap_pie", bases: &[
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
                owner: "DOPESHEET_MT_snap_pie", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.snap", text: "Selection to Current Frame", icon: "", args: "('action.snap', text='Selection to Current Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.snap", text: "Selection to Nearest Frame", icon: "", args: "('action.snap', text='Selection to Nearest Frame')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.snap", text: "Selection to Nearest Second", icon: "", args: "('action.snap', text='Selection to Nearest Second')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "action.snap", text: "Selection to Nearest Marker", icon: "", args: "('action.snap', text='Selection to Nearest Marker')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("pie.operator('action.snap', text='Selection to Current Frame').type", "'CFRA'"),
                    ("pie.operator('action.snap', text='Selection to Nearest Frame').type", "'NEAREST_FRAME'"),
                    ("pie.operator('action.snap', text='Selection to Nearest Second').type", "'NEAREST_SECOND'"),
                    ("pie.operator('action.snap', text='Selection to Nearest Marker').type", "'NEAREST_MARKER'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "action.snap", "Selection to Current Frame", "CFRA", "Selection to Nearest Frame",
                    "NEAREST_FRAME", "Selection to Nearest Second", "NEAREST_SECOND",
                    "Selection to Nearest Marker", "NEAREST_MARKER",
                ],
            },
        ],
    },
    ClassDef {
        name: "GreasePencilLayersDopeSheetPanel", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "GreasePencilLayersDopeSheetPanel", name: "poll",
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
                    ("st.mode", "NotEq 'GPENCIL'"), ("ob", "Is None"), ("ob.type", "NotEq 'GREASEPENCIL'"),
                ],
                assignments: &[
                    ("st", "context.space_data"), ("ob", "context.object"), ("grease_pencil", "ob.data"),
                    ("active_layer", "grease_pencil.layers.active"),
                ],
                returns: &[
                    "False", "True", "False",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "GPENCIL", "GREASEPENCIL",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_mode", bases: &[
            "GreasePencilLayersDopeSheetPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Layer",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Layer'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_grease_pencil_mode", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.prop", "layout.row", "row.prop", "layout.row", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- active_layer", target: "blend_mode", text: "Blend", icon: "", args: "(active_layer, 'blend_mode', text='Blend')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- active_layer", target: "opacity", text: "Opacity", icon: "", args: "(active_layer, 'opacity', text='Opacity', slider=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- active_layer", target: "use_lights", text: "Lights", icon: "", args: "(active_layer, 'use_lights', text='Lights')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("ob", "context.object"),
                    ("grease_pencil", "ob.data"), ("active_layer", "grease_pencil.layers.active"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "blend_mode", "Blend", "opacity", "Opacity", "use_lights", "Lights",
                ],
            },
        ],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_layer_masks", bases: &[
            "GreasePencilLayersDopeSheetPanel", "GreasePencil_LayerMaskPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Masks",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "DOPESHEET_PT_grease_pencil_mode",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Masks'"), ("bl_parent_id", "'DOPESHEET_PT_grease_pencil_mode'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_layer_transform", bases: &[
            "GreasePencilLayersDopeSheetPanel", "GreasePencil_LayerTransformPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Transform",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "DOPESHEET_PT_grease_pencil_mode",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Transform'"), ("bl_parent_id", "'DOPESHEET_PT_grease_pencil_mode'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_layer_relations", bases: &[
            "GreasePencilLayersDopeSheetPanel", "GreasePencil_LayerRelationsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Relations",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "DOPESHEET_PT_grease_pencil_mode",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Relations'"), ("bl_parent_id", "'DOPESHEET_PT_grease_pencil_mode'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_layer_adjustments", bases: &[
            "GreasePencilLayersDopeSheetPanel", "GreasePencil_LayerAdjustmentsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Adjustments",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "DOPESHEET_PT_grease_pencil_mode",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Adjustments'"), ("bl_parent_id", "'DOPESHEET_PT_grease_pencil_mode'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "DOPESHEET_PT_grease_pencil_layer_display", bases: &[
            "GreasePencilLayersDopeSheetPanel", "GreasePencil_LayerDisplayPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Display",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "DOPESHEET_PT_grease_pencil_mode",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Display'"), ("bl_parent_id", "'DOPESHEET_PT_grease_pencil_mode'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "DOPESHEET_PT_ShapeKey", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Shape Key",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Shape Key",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'UI'"),
            ("bl_category", "'Shape Key'"), ("bl_label", "'Shape Key'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_ShapeKey", name: "poll",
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
                    ("st.mode", "NotEq 'SHAPEKEY'"), ("ob", "Is None"), ("ob.active_shape_key", "Is None"),
                    ("ob.active_shape_key_index", "Gt 0"),
                ],
                assignments: &[
                    ("st", "context.space_data"), ("ob", "context.object"),
                ],
                returns: &[
                    "False", "False", "False", "ob.active_shape_key_index > 0",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "SHAPEKEY",
                ],
            },
            MethodDef {
                owner: "DOPESHEET_PT_ShapeKey", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "draw_shape_key_properties",
                ],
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
        name: "DOPESHEET_PT_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Overlays",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Overlays'"), ("bl_ui_units_x", "10"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_overlay", name: "draw",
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
        name: "DOPESHEET_PT_dopesheet_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Dope Sheet Overlays",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "DOPESHEET_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'DOPESHEET_PT_overlay'"), ("bl_label", "'Dope Sheet Overlays'"),
            ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "DOPESHEET_PT_dopesheet_overlay", name: "draw",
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
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay_settings.show_overlays", text: "", icon: "", args: "overlay_settings.show_overlays" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "workspace.use_strip_scene_range_for_playback", text: "", icon: "", args: "workspace.use_strip_scene_range_for_playback" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay_settings", target: "show_scene_strip_range", text: "", icon: "", args: "(overlay_settings, 'show_scene_strip_range')" },
                ],
                checks: &[],
                assignments: &[
                    ("st", "context.space_data"), ("workspace", "context.workspace"),
                    ("overlay_settings", "st.overlays"), ("layout", "self.layout"),
                    ("layout.active", "overlay_settings.show_overlays"), ("row", "layout.row()"),
                    ("row.active", "workspace.use_strip_scene_range_for_playback"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_scene_strip_range",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "dopesheet_filter",
        args: &[
            "layout", "context",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "layout.row", "row.prop", "row.prop", "row.prop", "row.prop", "row.prop", "row.prop",
        ],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "show_only_slot_of_active_object", text: "", icon: "", args: "(dopesheet, 'show_only_slot_of_active_object', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "show_only_selected", text: "", icon: "", args: "(dopesheet, 'show_only_selected', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "show_hidden", text: "", icon: "", args: "(dopesheet, 'show_hidden', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "use_minimal_grouping", text: "", icon: "", args: "(dopesheet, 'use_minimal_grouping', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "show_missing_nla", text: "", icon: "", args: "(dopesheet, 'show_missing_nla', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- dopesheet", target: "show_only_errors", text: "", icon: "", args: "(dopesheet, 'show_only_errors', text='')" },
        ],
        checks: &[
            ("context.area.type", "Eq 'NLA_EDITOR'"), ("context.space_data.mode", "Eq 'ACTION'"),
        ],
        assignments: &[
            ("dopesheet", "context.space_data.dopesheet"), ("is_nla", "context.area.type == 'NLA_EDITOR'"),
            ("is_action_editor", "not is_nla and context.space_data.mode == 'ACTION'"),
            ("row", "layout.row(align=True)"),
        ],
        returns: &[],
        control_flow: &[
            "BoolOp", "If",
        ],
        nested: &[],
        strings: &[
            "NLA_EDITOR", "ACTION", "show_only_slot_of_active_object", "", "show_only_selected", "show_hidden",
            "use_minimal_grouping", "show_missing_nla", "show_only_errors",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 36);
        assert_eq!(REGISTERED_CLASSES.len(), 32);
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(CLASSES[0].name, "DopesheetFilterPopoverBase");
        assert!(is_registered("DOPESHEET_HT_header"));
        assert!(!is_registered("DopesheetFilterPopoverBase"));
        assert_eq!(layout_node_count(), 355);
        assert!(layout_operator_targets().contains(&"grease_pencil.layer_add"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("DOPESHEET_PT_filters").unwrap();
        assert_eq!(class.bl_space_type, "DOPESHEET_EDITOR");
        assert_eq!(class.bl_region_type, "HEADER");
        assert_eq!(class.bl_label, "Filters");
        assert!(class_by_idname("DOPESHEET_PT_filters").is_some());
        assert!(!classes_in_space("DOPESHEET_EDITOR").is_empty());
    }

    #[test]
    fn filter_row_logic() {
        assert!(is_action_editor("DOPESHEET_EDITOR", "ACTION"));
        assert!(!is_action_editor("NLA_EDITOR", "ACTION"));
        assert_eq!(
            dopesheet_filter_properties("NLA_EDITOR", "ACTION", true),
            vec!["show_only_selected", "show_hidden", "use_minimal_grouping",
                 "show_missing_nla"]);
        assert_eq!(
            dopesheet_filter_properties("GRAPH_EDITOR", "FCURVES", false),
            vec!["show_only_selected", "show_hidden", "show_only_errors"]);
    }
}
