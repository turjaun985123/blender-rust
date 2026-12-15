//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_image.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_image.py";
pub const ORIGINAL_LINES: u32 = 1923;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy image/UV/mask/paint/brush objects not modelled";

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


/// Zoom ratios offered by the view-zoom menu, as (numerator, denominator).
pub const VIEW_ZOOM_RATIOS: &[(u32, u32)] =
    &[(1, 8), (1, 4), (1, 2), (1, 1), (2, 1), (4, 1), (8, 1)];

/// Whether a UV select-mode button is drawn depressed.
pub fn uv_select_mode_depressed(uv_select_mode: &str, button_mode: &str) -> bool {
    uv_select_mode == button_mode
}

/// The UDIM tiles panel only polls for a tiled image.
pub fn udim_tiles_poll(has_image: bool, image_source: &str) -> bool {
    has_image && image_source == "TILED"
}

/// Compositor gizmos show only for a compositing image in view/mask mode.
pub fn compositor_gizmos_visible(
    has_image: bool,
    image_type: &str,
    ui_mode: &str,
) -> bool {
    has_image && image_type == "COMPOSITING"
        && matches!(ui_mode, "VIEW" | "MASK")
}

/// The "Show Same Material" toggle needs a brush plus a paint object or
/// paint mode.
pub fn show_uv_local_view_visible(
    has_brush: bool,
    has_paint_object: bool,
    space_mode: &str,
) -> bool {
    has_brush && (has_paint_object || space_mode == "PAINT")
}

pub const IMPORTS: &[&str] = &[
    "bpy.types: AssetShelf, Header, Menu, Panel, UIList",
    "bl_ui.properties_paint_common: UnifiedPaintPanel, brush_texture_settings, brush_basic_texpaint_settings, brush_settings, brush_settings_advanced, draw_color_settings, ClonePanel, BrushSelectPanel, TextureMaskPanel, ColorPalettePanel, StrokePanel, SmoothStrokePanel, ShapePanel, DisplayPanel, BrushAssetShelf",
    "bl_ui.properties_grease_pencil_common: AnnotationDataPanel",
    "bl_ui.space_toolsystem_common: ToolActivePanelHelper",
    "bpy.app.translations: contexts as i18n_contexts, pgettext_iface as iface_",
    "bl_ui.properties_mask_common: MASK_PT_mask, MASK_PT_layers, MASK_PT_spline, MASK_PT_point, MASK_PT_animation, MASK_PT_display",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "IMAGE_MT_view", "IMAGE_MT_view_zoom", "IMAGE_MT_select", "IMAGE_MT_select_all_by_trait",
    "IMAGE_MT_select_linked", "IMAGE_MT_image", "IMAGE_MT_image_transform", "IMAGE_MT_image_invert",
    "IMAGE_MT_uvs", "IMAGE_MT_uvs_showhide", "IMAGE_MT_uvs_transform", "IMAGE_MT_uvs_snap",
    "IMAGE_MT_uvs_mirror", "IMAGE_MT_uvs_align", "IMAGE_MT_uvs_merge", "IMAGE_MT_uvs_split",
    "IMAGE_MT_uvs_unwrap", "IMAGE_MT_uvs_select_mode", "IMAGE_MT_uvs_context_menu",
    "IMAGE_MT_mask_context_menu", "IMAGE_MT_pivot_pie", "IMAGE_MT_uvs_snap_pie", "IMAGE_MT_view_pie",
    "IMAGE_HT_tool_header", "IMAGE_HT_header", "IMAGE_MT_editor_menus", "IMAGE_PT_active_tool",
    "IMAGE_PT_mask", "IMAGE_PT_mask_layers", "IMAGE_PT_active_mask_spline", "IMAGE_PT_active_mask_point",
    "IMAGE_PT_mask_animation", "IMAGE_PT_snapping", "IMAGE_PT_proportional_edit", "IMAGE_PT_image_properties",
    "IMAGE_UL_render_slots", "IMAGE_PT_render_slots", "IMAGE_UL_udim_tiles", "IMAGE_PT_udim_tiles",
    "IMAGE_PT_view_display", "IMAGE_PT_paint_select", "IMAGE_PT_paint_settings", "IMAGE_PT_paint_color",
    "IMAGE_PT_paint_swatches", "IMAGE_PT_paint_settings_advanced", "IMAGE_PT_paint_clone",
    "IMAGE_PT_tools_brush_texture", "IMAGE_PT_tools_mask_texture", "IMAGE_PT_paint_stroke",
    "IMAGE_PT_paint_stroke_smooth_stroke", "IMAGE_PT_tools_brush_shape", "IMAGE_PT_tools_brush_display",
    "IMAGE_PT_tools_imagepaint_symmetry", "IMAGE_PT_uv_sculpt_options", "IMAGE_PT_uv_sculpt_curve",
    "IMAGE_PT_view_histogram", "IMAGE_PT_view_waveform", "IMAGE_PT_view_vectorscope", "IMAGE_PT_sample_line",
    "IMAGE_PT_scope_sample", "IMAGE_PT_uv_cursor", "IMAGE_PT_annotation", "IMAGE_PT_gizmo_display",
    "IMAGE_PT_overlay", "IMAGE_PT_overlay_guides", "IMAGE_PT_overlay_uv_stretch",
    "IMAGE_PT_overlay_uv_edit_geometry", "IMAGE_PT_overlay_uv_display", "IMAGE_PT_overlay_image",
    "IMAGE_PT_overlay_render_guides", "IMAGE_PT_overlay_mask", "IMAGE_AST_brush_paint",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "ImagePaintPanel", bases: &[
            "UnifiedPaintPanel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "BrushButtonsPanel", bases: &[
            "UnifiedPaintPanel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "BrushButtonsPanel", name: "poll",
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
                assignments: &[
                    ("tool_settings", "context.tool_settings.image_paint"),
                ],
                returns: &[
                    "tool_settings.brush",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_active_tool", bases: &[
            "Panel", "ToolActivePanelHelper",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Tool'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_MT_view", bases: &[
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
                owner: "IMAGE_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop",
                    "layout.separator", "layout.prop", "layout.prop", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.menu", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.prop", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "show_region_toolbar", text: "", icon: "", args: "(sima, 'show_region_toolbar')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "show_region_ui", text: "", icon: "", args: "(sima, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "show_region_tool_header", text: "", icon: "", args: "(sima, 'show_region_tool_header')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "show_region_asset_shelf", text: "", icon: "", args: "(sima, 'show_region_asset_shelf')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "show_region_hud", text: "", icon: "", args: "(sima, 'show_region_hud')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "use_realtime_update", text: "", icon: "", args: "(sima, 'use_realtime_update')" },
                    LayoutNode { kind: "prop", receiver: "layout <- uv", target: "show_metadata", text: "", icon: "", args: "(uv, 'show_metadata')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_selected", text: "Frame Selected", icon: "", args: "('image.view_selected', text='Frame Selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_all", text: "", icon: "", args: "('image.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_center_cursor", text: "Center View to Cursor", icon: "", args: "('image.view_center_cursor', text='Center View to Cursor')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_view_zoom", text: "", icon: "", args: "('IMAGE_MT_view_zoom')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.render_border", text: "", icon: "", args: "('image.render_border')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.clear_render_border", text: "", icon: "", args: "('image.clear_render_border')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.cycle_render_slot", text: "Render Slot Cycle Next", icon: "", args: "('image.cycle_render_slot', text='Render Slot Cycle Next')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.cycle_render_slot", text: "Render Slot Cycle Previous", icon: "", args: "('image.cycle_render_slot', text='Render Slot Cycle Previous')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "show_uv_local_view", text: "Show Same Material", icon: "", args: "(tool_settings, 'show_uv_local_view', text='Show Same Material')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("sima.mode", "Eq 'PAINT'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uv", "sima.uv_editor"),
                    ("tool_settings", "context.tool_settings"), ("paint", "tool_settings.image_paint"),
                    ("show_uvedit", "sima.show_uvedit"), ("show_render", "sima.show_render"),
                    ("show_maskedit", "sima.show_maskedit"),
                    ("layout.operator('image.cycle_render_slot', text='Render Slot Cycle Previous').reverse", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "show_region_toolbar", "show_region_ui", "show_region_tool_header",
                    "show_region_asset_shelf", "show_region_hud", "use_realtime_update", "show_metadata",
                    "image.view_selected", "Frame Selected", "image.view_all", "image.view_center_cursor",
                    "Center View to Cursor", "IMAGE_MT_view_zoom", "image.render_border",
                    "image.clear_render_border", "image.cycle_render_slot", "Render Slot Cycle Next",
                    "Render Slot Cycle Previous", "PAINT", "show_uv_local_view", "Show Same Material",
                    "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_view_zoom", bases: &[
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
                owner: "IMAGE_MT_view_zoom", name: "draw",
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
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_zoom_ratio", text: "'{:g}% ({:d}:{:d})'.format(percent, a, b)", icon: "'LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE'", args: "('image.view_zoom_ratio', text='{:g}% ({:d}:{:d})'.format(percent, a, b), translate=False, icon='LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_zoom_in", text: "", icon: "", args: "('image.view_zoom_in')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_zoom_out", text: "", icon: "", args: "('image.view_zoom_out')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_all", text: "Zoom to Fit", icon: "", args: "('image.view_all', text='Zoom to Fit')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.view_zoom_border", text: "Zoom Region...", icon: "", args: "('image.view_zoom_border', text='Zoom Region...')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("current_zoom", "context.space_data.zoom_percentage"),
                    ("ratios", "((1, 8), (1, 4), (1, 2), (1, 1), (2, 1), (4, 1), (8, 1))"),
                    ("for (a, b)", "ratios"), ("ratio", "a / b"), ("percent", "ratio * 100.0"),
                    ("layout.operator('image.view_zoom_ratio', text='{:g}% ({:d}:{:d})'.format(percent, a, b), translate=False, icon='LAYER_ACTIVE' if isclose(percent, current_zoom, abs_tol=0.5) else 'NONE').ratio", "ratio"),
                    ("layout.operator('image.view_all', text='Zoom to Fit').fit_view", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "For", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "image.view_zoom_ratio", "{:g}% ({:d}:{:d})", "LAYER_ACTIVE", "NONE", "image.view_zoom_in",
                    "image.view_zoom_out", "image.view_all", "Zoom to Fit", "image.view_zoom_border",
                    "Zoom Region...",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_select", bases: &[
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
                owner: "IMAGE_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator_menu_enum", "layout.menu", "layout.separator", "layout.operator",
                    "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_all", text: "All", icon: "", args: "('uv.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_all", text: "None", icon: "", args: "('uv.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_all", text: "Invert", icon: "", args: "('uv.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_box", text: "", icon: "", args: "('uv.select_box')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_box", text: "Box Select Pinned", icon: "", args: "('uv.select_box', text='Box Select Pinned')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_circle", text: "", icon: "", args: "('uv.select_circle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "uv.select_lasso", text: "Lasso Select", icon: "", args: "('uv.select_lasso', 'mode', text='Lasso Select')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_more", text: "More", icon: "", args: "('uv.select_more', text='More')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_less", text: "Less", icon: "", args: "('uv.select_less', text='Less')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "uv.select_similar", text: "Select Similar", icon: "", args: "('uv.select_similar', 'type', text='Select Similar')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_select_linked", text: "", icon: "", args: "('IMAGE_MT_select_linked')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_split", text: "", icon: "", args: "('uv.select_split')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_select_all_by_trait", text: "", icon: "", args: "('IMAGE_MT_select_all_by_trait')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('uv.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('uv.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('uv.select_all', text='Invert').action", "'INVERT'"),
                    ("layout.operator('uv.select_box').pinned", "False"),
                    ("layout.operator('uv.select_box', text='Box Select Pinned').pinned", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT", "uv.select_box",
                    "Box Select Pinned", "uv.select_circle", "uv.select_lasso", "mode", "Lasso Select",
                    "uv.select_more", "More", "uv.select_less", "Less", "uv.select_similar", "type",
                    "Select Similar", "IMAGE_MT_select_linked", "uv.select_split",
                    "IMAGE_MT_select_all_by_trait",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_select_all_by_trait", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select All by Trait",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select All by Trait'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_select_all_by_trait", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_tile", text: "Tile", icon: "", args: "('uv.select_tile', text='Tile')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_pinned", text: "Pinned", icon: "", args: "('uv.select_pinned', text='Pinned')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_overlap", text: "Overlap", icon: "", args: "('uv.select_overlap', text='Overlap')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_by_winding", text: "Winding", icon: "", args: "('uv.select_by_winding', text='Winding')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.select_tile", "Tile", "uv.select_pinned", "Pinned", "uv.select_overlap", "Overlap",
                    "uv.select_by_winding", "Winding",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_select_linked", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select Linked",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select Linked'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_select_linked", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_linked", text: "Linked", icon: "", args: "('uv.select_linked', text='Linked')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.shortest_path_select", text: "Shortest Path", icon: "", args: "('uv.shortest_path_select', text='Shortest Path')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.select_linked", "Linked", "uv.shortest_path_select", "Shortest Path",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_image", bases: &[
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
                owner: "IMAGE_MT_image", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "sys", "_bpy: _ghost_backend",
                ],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "_ghost_backend", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.operator", "layout.menu",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.new", text: "New...", icon: "FILE_NEW", args: "('image.new', text='New...', text_ctxt=i18n_contexts.id_image, icon='FILE_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.open", text: "Open...", icon: "FILE_FOLDER", args: "('image.open', text='Open...', icon='FILE_FOLDER')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.read_viewlayers", text: "", icon: "", args: "('image.read_viewlayers')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.replace", text: "Replace...", icon: "", args: "('image.replace', text='Replace...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.reload", text: "Reload", icon: "FILE_REFRESH", args: "('image.reload', text='Reload', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.external_edit", text: "Edit Externally", icon: "", args: "('image.external_edit', text='Edit Externally')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.clipboard_copy", text: "Copy", icon: "COPYDOWN", args: "('image.clipboard_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.clipboard_paste", text: "Paste", icon: "PASTEDOWN", args: "('image.clipboard_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.save", text: "Save", icon: "FILE_TICK", args: "('image.save', text='Save', icon='FILE_TICK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.save_as", text: "Save As...", icon: "", args: "('image.save_as', text='Save As...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.save_as", text: "Save a Copy...", icon: "", args: "('image.save_as', text='Save a Copy...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.save_sequence", text: "", icon: "", args: "('image.save_sequence')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.save_all_modified", text: "Save All Images", icon: "", args: "('image.save_all_modified', text='Save All Images')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_image_invert", text: "", icon: "", args: "('IMAGE_MT_image_invert')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.resize", text: "Resize...", icon: "", args: "('image.resize', text='Resize...')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_image_transform", text: "", icon: "", args: "('IMAGE_MT_image_transform')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.unpack", text: "Unpack", icon: "", args: "('image.unpack', text='Unpack')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.pack", text: "Pack", icon: "", args: "('image.pack', text='Pack')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "palette.extract_from_image", text: "Extract Palette", icon: "", args: "('palette.extract_from_image', text='Extract Palette')" },
                ],
                checks: &[
                    ("sys.platform[:3]", "Eq 'win'"), ("sys.platform", "Eq 'darwin'"),
                    ("_ghost_backend()", "Eq 'WAYLAND'"), ("ima.source", "Eq 'SEQUENCE'"),
                    ("context.area.ui_type", "Eq 'IMAGE_EDITOR'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("ima", "sima.image"),
                    ("show_render", "sima.show_render"), ("has_image_clipboard", "False"),
                    ("has_image_clipboard", "True"), ("has_image_clipboard", "True"),
                    ("layout.operator('image.save_as', text='Save a Copy...').copy", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "Delete",
                ],
                nested: &[],
                strings: &[
                    "image.new", "New...", "FILE_NEW", "image.open", "Open...", "FILE_FOLDER",
                    "image.read_viewlayers", "image.replace", "Replace...", "image.reload", "Reload",
                    "FILE_REFRESH", "image.external_edit", "Edit Externally", "win", "darwin", "WAYLAND",
                    "image.clipboard_copy", "Copy", "COPYDOWN", "image.clipboard_paste", "Paste", "PASTEDOWN",
                    "image.save", "Save", "FILE_TICK", "image.save_as", "Save As...", "Save a Copy...",
                    "SEQUENCE", "image.save_sequence", "image.save_all_modified", "Save All Images",
                    "IMAGE_MT_image_invert", "image.resize", "Resize...", "IMAGE_MT_image_transform",
                    "image.unpack", "Unpack", "image.pack", "Pack", "IMAGE_EDITOR",
                    "palette.extract_from_image", "Extract Palette",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_image_transform", bases: &[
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
                owner: "IMAGE_MT_image_transform", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.flip", text: "Flip Horizontally", icon: "", args: "('image.flip', text='Flip Horizontally')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.flip", text: "Flip Vertically", icon: "", args: "('image.flip', text='Flip Vertically')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.rotate_orthogonal", text: "Rotate 90° Clockwise", icon: "", args: "('image.rotate_orthogonal', text='Rotate 90° Clockwise')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.rotate_orthogonal", text: "Rotate 90° Counter-Clockwise", icon: "", args: "('image.rotate_orthogonal', text='Rotate 90° Counter-Clockwise')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.rotate_orthogonal", text: "Rotate 180°", icon: "", args: "('image.rotate_orthogonal', text='Rotate 180°')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('image.flip', text='Flip Horizontally').use_flip_x", "True"),
                    ("layout.operator('image.flip', text='Flip Vertically').use_flip_y", "True"),
                    ("layout.operator('image.rotate_orthogonal', text='Rotate 90° Clockwise').degrees", "'90'"),
                    ("layout.operator('image.rotate_orthogonal', text='Rotate 90° Counter-Clockwise').degrees", "'270'"),
                    ("layout.operator('image.rotate_orthogonal', text='Rotate 180°').degrees", "'180'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "image.flip", "Flip Horizontally", "Flip Vertically", "image.rotate_orthogonal",
                    "Rotate 90° Clockwise", "90", "Rotate 90° Counter-Clockwise", "270", "Rotate 180°", "180",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_image_invert", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Invert",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Invert'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_image_invert", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.invert", text: "Invert Image Colors", icon: "IMAGE_RGB", args: "('image.invert', text='Invert Image Colors', icon='IMAGE_RGB')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.invert", text: "Invert Red Channel", icon: "RGB_RED", args: "('image.invert', text='Invert Red Channel', icon='RGB_RED')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.invert", text: "Invert Green Channel", icon: "RGB_GREEN", args: "('image.invert', text='Invert Green Channel', icon='RGB_GREEN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.invert", text: "Invert Blue Channel", icon: "RGB_BLUE", args: "('image.invert', text='Invert Blue Channel', icon='RGB_BLUE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.invert", text: "Invert Alpha Channel", icon: "IMAGE_ALPHA", args: "('image.invert', text='Invert Alpha Channel', icon='IMAGE_ALPHA')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("props", "layout.operator('image.invert', text='Invert Image Colors', icon='IMAGE_RGB')"),
                    ("props.invert_r", "True"), ("props.invert_g", "True"), ("props.invert_b", "True"),
                    ("layout.operator('image.invert', text='Invert Red Channel', icon='RGB_RED').invert_r", "True"),
                    ("layout.operator('image.invert', text='Invert Green Channel', icon='RGB_GREEN').invert_g", "True"),
                    ("layout.operator('image.invert', text='Invert Blue Channel', icon='RGB_BLUE').invert_b", "True"),
                    ("layout.operator('image.invert', text='Invert Alpha Channel', icon='IMAGE_ALPHA').invert_a", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "image.invert", "Invert Image Colors", "IMAGE_RGB", "Invert Red Channel", "RGB_RED",
                    "Invert Green Channel", "RGB_GREEN", "Invert Blue Channel", "RGB_BLUE",
                    "Invert Alpha Channel", "IMAGE_ALPHA",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_showhide", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Show/Hide Faces",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Show/Hide Faces'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_showhide", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.reveal", text: "", icon: "", args: "('uv.reveal')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.hide", text: "Hide Selected", icon: "", args: "('uv.hide', text='Hide Selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.hide", text: "Hide Unselected", icon: "", args: "('uv.hide', text='Hide Unselected')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('uv.hide', text='Hide Selected').unselected", "False"),
                    ("layout.operator('uv.hide', text='Hide Unselected').unselected", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.reveal", "uv.hide", "Hide Selected", "Hide Unselected",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_transform", bases: &[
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
                owner: "IMAGE_MT_uvs_transform", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.translate", text: "", icon: "", args: "('transform.translate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.rotate", text: "", icon: "", args: "('transform.rotate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.resize", text: "", icon: "", args: "('transform.resize')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.shear", text: "", icon: "", args: "('transform.shear')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.vert_slide", text: "", icon: "", args: "('transform.vert_slide')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.edge_slide", text: "", icon: "", args: "('transform.edge_slide')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.randomize_uv_transform", text: "", icon: "", args: "('uv.randomize_uv_transform')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "transform.translate", "transform.rotate", "transform.resize", "transform.shear",
                    "transform.vert_slide", "transform.edge_slide", "uv.randomize_uv_transform",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_snap", bases: &[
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
                owner: "IMAGE_MT_uvs_snap", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_selected", text: "Selected to Pixels", icon: "", args: "('uv.snap_selected', text='Selected to Pixels')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_selected", text: "Selected to Cursor", icon: "", args: "('uv.snap_selected', text='Selected to Cursor')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_selected", text: "Selected to Cursor (Offset)", icon: "", args: "('uv.snap_selected', text='Selected to Cursor (Offset)')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_selected", text: "Selected to Adjacent Unselected", icon: "", args: "('uv.snap_selected', text='Selected to Adjacent Unselected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_cursor", text: "Cursor to Pixels", icon: "", args: "('uv.snap_cursor', text='Cursor to Pixels')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_cursor", text: "Cursor to Selected", icon: "", args: "('uv.snap_cursor', text='Cursor to Selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_cursor", text: "Cursor to Origin", icon: "", args: "('uv.snap_cursor', text='Cursor to Origin')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator('uv.snap_selected', text='Selected to Pixels').target", "'PIXELS'"),
                    ("layout.operator('uv.snap_selected', text='Selected to Cursor').target", "'CURSOR'"),
                    ("layout.operator('uv.snap_selected', text='Selected to Cursor (Offset)').target", "'CURSOR_OFFSET'"),
                    ("layout.operator('uv.snap_selected', text='Selected to Adjacent Unselected').target", "'ADJACENT_UNSELECTED'"),
                    ("layout.operator('uv.snap_cursor', text='Cursor to Pixels').target", "'PIXELS'"),
                    ("layout.operator('uv.snap_cursor', text='Cursor to Selected').target", "'SELECTED'"),
                    ("layout.operator('uv.snap_cursor', text='Cursor to Origin').target", "'ORIGIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "EXEC_REGION_WIN", "uv.snap_selected", "Selected to Pixels", "PIXELS",
                    "Selected to Cursor", "CURSOR", "Selected to Cursor (Offset)", "CURSOR_OFFSET",
                    "Selected to Adjacent Unselected", "ADJACENT_UNSELECTED", "uv.snap_cursor",
                    "Cursor to Pixels", "Cursor to Selected", "SELECTED", "Cursor to Origin", "ORIGIN",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_mirror", bases: &[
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
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Mirror'"), ("bl_translation_context", "i18n_contexts.operator_default"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_mirror", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.copy_mirrored_faces", text: "", icon: "", args: "('uv.copy_mirrored_faces')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.mirror", text: "X Axis", icon: "", args: "('transform.mirror', text='X Axis')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.mirror", text: "Y Axis", icon: "", args: "('transform.mirror', text='Y Axis')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator('transform.mirror', text='X Axis').constraint_axis[0]", "True"),
                    ("layout.operator('transform.mirror', text='Y Axis').constraint_axis[1]", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.copy_mirrored_faces", "EXEC_REGION_WIN", "transform.mirror", "X Axis", "Y Axis",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_align", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Align",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Align'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_align", name: "draw",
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
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "uv.align", text: "", icon: "", args: "('uv.align', 'axis')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.align", "axis",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_merge", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Merge",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Merge'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_merge", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.weld", text: "At Center", icon: "", args: "('uv.weld', text='At Center')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.snap_selected", text: "At Cursor", icon: "", args: "('uv.snap_selected', text='At Cursor')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.remove_doubles", text: "By Distance", icon: "", args: "('uv.remove_doubles', text='By Distance')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('uv.snap_selected', text='At Cursor').target", "'CURSOR'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.weld", "At Center", "uv.snap_selected", "At Cursor", "CURSOR", "uv.remove_doubles",
                    "By Distance",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_split", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Split",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Split'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_split", name: "draw",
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
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.select_split", text: "Selection", icon: "", args: "('uv.select_split', text='Selection')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.select_split", "Selection",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_unwrap", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Unwrap",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Unwrap'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_unwrap", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.unwrap", text: "Unwrap Angle Based", icon: "", args: "('uv.unwrap', text='Unwrap Angle Based')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.unwrap", text: "Unwrap Conformal", icon: "", args: "('uv.unwrap', text='Unwrap Conformal')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.unwrap", text: "Unwrap Minimum Stretch", icon: "", args: "('uv.unwrap', text='Unwrap Minimum Stretch')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.smart_project", text: "Smart UV Project...", icon: "", args: "('uv.smart_project', text='Smart UV Project...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.lightmap_pack", text: "Lightmap Pack...", icon: "", args: "('uv.lightmap_pack', text='Lightmap Pack...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.follow_active_quads", text: "Follow Active Quads...", icon: "", args: "('uv.follow_active_quads', text='Follow Active Quads...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.cube_project", text: "", icon: "", args: "('uv.cube_project')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.cylinder_project", text: "", icon: "", args: "('uv.cylinder_project')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.sphere_project", text: "", icon: "", args: "('uv.sphere_project')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('uv.unwrap', text='Unwrap Angle Based').method", "'ANGLE_BASED'"),
                    ("layout.operator('uv.unwrap', text='Unwrap Conformal').method", "'CONFORMAL'"),
                    ("layout.operator('uv.unwrap', text='Unwrap Minimum Stretch').method", "'MINIMUM_STRETCH'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv.unwrap", "Unwrap Angle Based", "ANGLE_BASED", "Unwrap Conformal", "CONFORMAL",
                    "Unwrap Minimum Stretch", "MINIMUM_STRETCH", "INVOKE_DEFAULT", "uv.smart_project",
                    "Smart UV Project...", "uv.lightmap_pack", "Lightmap Pack...", "uv.follow_active_quads",
                    "Follow Active Quads...", "EXEC_REGION_WIN", "uv.cube_project", "uv.cylinder_project",
                    "uv.sphere_project",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "UV",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'UV'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.prop_menu_enum", "layout.prop",
                    "layout.separator", "layout.menu", "layout.menu", "layout.separator", "layout.operator",
                    "layout.separator", "layout.prop", "layout.menu", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.menu", "layout.operator",
                    "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.menu", "layout.separator", "layout.operator",
                    "layout.separator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_transform", text: "", icon: "", args: "('IMAGE_MT_uvs_transform')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_mirror", text: "", icon: "", args: "('IMAGE_MT_uvs_mirror')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_snap", text: "", icon: "", args: "('IMAGE_MT_uvs_snap')" },
                    LayoutNode { kind: "prop_menu_enum", receiver: "layout <- uv", target: "pixel_round_mode", text: "", icon: "", args: "(uv, 'pixel_round_mode')" },
                    LayoutNode { kind: "prop", receiver: "layout <- uv", target: "lock_bounds", text: "", icon: "", args: "(uv, 'lock_bounds')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_merge", text: "", icon: "", args: "('IMAGE_MT_uvs_merge')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_split", text: "", icon: "", args: "('IMAGE_MT_uvs_split')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.rip_move", text: "Rip UVs and Move", icon: "", args: "('uv.rip_move', text='Rip UVs and Move')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- uv", target: "use_live_unwrap", text: "", icon: "", args: "(uv, 'use_live_unwrap')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_unwrap", text: "", icon: "", args: "('IMAGE_MT_uvs_unwrap')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pin", text: "", icon: "", args: "('uv.pin')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pin", text: "Unpin", icon: "", args: "('uv.pin', text='Unpin')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pin", text: "Invert Pins", icon: "", args: "('uv.pin', text='Invert Pins')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.mark_seam", text: "", icon: "EDGE_SEAM", args: "('uv.mark_seam', icon='EDGE_SEAM')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.mark_seam", text: "Clear Seam", icon: "", args: "('uv.mark_seam', text='Clear Seam')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.seams_from_islands", text: "", icon: "", args: "('uv.seams_from_islands')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pack_islands", text: "", icon: "", args: "('uv.pack_islands')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.average_islands_scale", text: "", icon: "", args: "('uv.average_islands_scale')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.arrange_islands", text: "", icon: "", args: "('uv.arrange_islands')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.custom_region_set", text: "", icon: "", args: "('uv.custom_region_set')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "prop", receiver: "layout <- context.tool_settings", target: "use_uv_custom_region", text: "Custom Region", icon: "", args: "(context.tool_settings, 'use_uv_custom_region', text='Custom Region', toggle=True)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.minimize_stretch", text: "", icon: "", args: "('uv.minimize_stretch')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.stitch", text: "", icon: "", args: "('uv.stitch')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_align", text: "", icon: "", args: "('IMAGE_MT_uvs_align')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.align_rotation", text: "", icon: "", args: "('uv.align_rotation')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "uv.move_on_axis", text: "Move on Axis", icon: "", args: "('uv.move_on_axis', 'type', text='Move on Axis')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.copy", text: "", icon: "COPYDOWN", args: "('uv.copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.paste", text: "", icon: "PASTEDOWN", args: "('uv.paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_showhide", text: "", icon: "", args: "('IMAGE_MT_uvs_showhide')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.reset", text: "", icon: "", args: "('uv.reset')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uv", "sima.uv_editor"),
                    ("layout.operator('uv.pin').clear", "False"),
                    ("layout.operator('uv.pin', text='Unpin').clear", "True"),
                    ("layout.operator('uv.pin', text='Invert Pins').invert", "True"),
                    ("layout.operator('uv.mark_seam', icon='EDGE_SEAM').clear", "False"),
                    ("layout.operator('uv.mark_seam', text='Clear Seam').clear", "True"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "IMAGE_MT_uvs_transform", "IMAGE_MT_uvs_mirror", "IMAGE_MT_uvs_snap", "pixel_round_mode",
                    "lock_bounds", "IMAGE_MT_uvs_merge", "IMAGE_MT_uvs_split", "uv.rip_move",
                    "Rip UVs and Move", "use_live_unwrap", "IMAGE_MT_uvs_unwrap", "uv.pin", "Unpin",
                    "Invert Pins", "uv.mark_seam", "EDGE_SEAM", "Clear Seam", "uv.seams_from_islands",
                    "INVOKE_REGION_WIN", "uv.pack_islands", "EXEC_REGION_WIN", "uv.average_islands_scale",
                    "uv.arrange_islands", "uv.custom_region_set", "use_uv_custom_region", "Custom Region",
                    "uv.minimize_stretch", "uv.stitch", "IMAGE_MT_uvs_align", "uv.align_rotation",
                    "uv.move_on_axis", "type", "Move on Axis", "uv.copy", "COPYDOWN", "uv.paste", "PASTEDOWN",
                    "IMAGE_MT_uvs_showhide", "uv.reset",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_select_mode", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "UV Select Mode",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'UV Select Mode'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_select_mode", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_value", text: "Vertex", icon: "VERTEXSEL", args: "('wm.context_set_value', text='Vertex', icon='VERTEXSEL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_value", text: "Edge", icon: "EDGESEL", args: "('wm.context_set_value', text='Edge', icon='EDGESEL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_value", text: "Face", icon: "FACESEL", args: "('wm.context_set_value', text='Face', icon='FACESEL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_string", text: "Vertex", icon: "UV_VERTEXSEL", args: "('wm.context_set_string', text='Vertex', icon='UV_VERTEXSEL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_string", text: "Edge", icon: "UV_EDGESEL", args: "('wm.context_set_string', text='Edge', icon='UV_EDGESEL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_set_string", text: "Face", icon: "UV_FACESEL", args: "('wm.context_set_string', text='Face', icon='UV_FACESEL')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "use_uv_select_island", text: "Island", icon: "", args: "(tool_settings, 'use_uv_select_island', text='Island')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("tool_settings", "context.tool_settings"),
                    ("props", "layout.operator('wm.context_set_value', text='Vertex', icon='VERTEXSEL')"),
                    ("props.value", "'(True, False, False)'"),
                    ("props.data_path", "'tool_settings.mesh_select_mode'"),
                    ("props", "layout.operator('wm.context_set_value', text='Edge', icon='EDGESEL')"),
                    ("props.value", "'(False, True, False)'"),
                    ("props.data_path", "'tool_settings.mesh_select_mode'"),
                    ("props", "layout.operator('wm.context_set_value', text='Face', icon='FACESEL')"),
                    ("props.value", "'(False, False, True)'"),
                    ("props.data_path", "'tool_settings.mesh_select_mode'"),
                    ("props", "layout.operator('wm.context_set_string', text='Vertex', icon='UV_VERTEXSEL')"),
                    ("props.value", "'VERTEX'"), ("props.data_path", "'tool_settings.uv_select_mode'"),
                    ("props", "layout.operator('wm.context_set_string', text='Edge', icon='UV_EDGESEL')"),
                    ("props.value", "'EDGE'"), ("props.data_path", "'tool_settings.uv_select_mode'"),
                    ("props", "layout.operator('wm.context_set_string', text='Face', icon='UV_FACESEL')"),
                    ("props.value", "'FACE'"), ("props.data_path", "'tool_settings.uv_select_mode'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "INVOKE_REGION_WIN", "wm.context_set_value", "Vertex", "VERTEXSEL", "(True, False, False)",
                    "tool_settings.mesh_select_mode", "Edge", "EDGESEL", "(False, True, False)", "Face",
                    "FACESEL", "(False, False, True)", "wm.context_set_string", "UV_VERTEXSEL", "VERTEX",
                    "tool_settings.uv_select_mode", "UV_EDGESEL", "EDGE", "UV_FACESEL", "FACE",
                    "use_uv_select_island", "Island",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "UV",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'UV'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_uvs_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator_enum", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.operator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.unwrap", text: "", icon: "", args: "('uv.unwrap')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.follow_active_quads", text: "", icon: "", args: "('uv.follow_active_quads')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pin", text: "", icon: "", args: "('uv.pin')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.pin", text: "Unpin", icon: "", args: "('uv.pin', text='Unpin')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_snap", text: "", icon: "", args: "('IMAGE_MT_uvs_snap')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.mirror", text: "Mirror X", icon: "", args: "('transform.mirror', text='Mirror X')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.mirror", text: "Mirror Y", icon: "", args: "('transform.mirror', text='Mirror Y')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "uv.align", text: "", icon: "", args: "('uv.align', 'axis')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.vert_slide", text: "", icon: "", args: "('transform.vert_slide')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.edge_slide", text: "", icon: "", args: "('transform.edge_slide')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_merge", text: "", icon: "", args: "('IMAGE_MT_uvs_merge')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "uv.stitch", text: "", icon: "", args: "('uv.stitch')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs_split", text: "", icon: "", args: "('IMAGE_MT_uvs_split')" },
                ],
                checks: &[
                    ("uv_select_mode", "Eq 'VERTEX'"), ("uv_select_mode", "Eq 'EDGE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("ts", "context.tool_settings"),
                    ("(is_vert_mode, is_edge_mode, _)", "ts.mesh_select_mode"),
                    ("uv_select_mode", "ts.uv_select_mode"), ("is_vert_mode", "uv_select_mode == 'VERTEX'"),
                    ("is_edge_mode", "uv_select_mode == 'EDGE'"), ("layout.operator('uv.pin').clear", "False"),
                    ("layout.operator('uv.pin', text='Unpin').clear", "True"),
                    ("layout.operator('transform.mirror', text='Mirror X').constraint_axis[0]", "True"),
                    ("layout.operator('transform.mirror', text='Mirror Y').constraint_axis[1]", "True"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "VERTEX", "EDGE", "uv.unwrap", "uv.follow_active_quads", "uv.pin", "Unpin",
                    "IMAGE_MT_uvs_snap", "transform.mirror", "Mirror X", "Mirror Y", "uv.align", "axis",
                    "INVOKE_DEFAULT", "transform.vert_slide", "transform.edge_slide", "EXEC_REGION_WIN",
                    "IMAGE_MT_uvs_merge", "INVOKE_REGION_WIN", "uv.stitch", "IMAGE_MT_uvs_split",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_pivot_pie", bases: &[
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
                owner: "IMAGE_MT_pivot_pie", name: "draw",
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
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', value='BOUNDING_BOX_CENTER')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', value='CURSOR')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', value='INDIVIDUAL_ORIGINS')" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', value='MEDIAN_POINT')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"), ("sima", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "pivot_point", "BOUNDING_BOX_CENTER", "CURSOR", "INDIVIDUAL_ORIGINS", "MEDIAN_POINT",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_uvs_snap_pie", bases: &[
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
                owner: "IMAGE_MT_uvs_snap_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator",
                    "pie.operator", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_cursor", text: "Cursor to Pixels", icon: "PIVOT_CURSOR", args: "('uv.snap_cursor', text='Cursor to Pixels', icon='PIVOT_CURSOR')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_selected", text: "Selected to Pixels", icon: "RESTRICT_SELECT_OFF", args: "('uv.snap_selected', text='Selected to Pixels', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_cursor", text: "Cursor to Selected", icon: "PIVOT_CURSOR", args: "('uv.snap_cursor', text='Cursor to Selected', icon='PIVOT_CURSOR')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_selected", text: "Selected to Cursor", icon: "RESTRICT_SELECT_OFF", args: "('uv.snap_selected', text='Selected to Cursor', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_selected", text: "Selected to Cursor (Offset)", icon: "RESTRICT_SELECT_OFF", args: "('uv.snap_selected', text='Selected to Cursor (Offset)', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_selected", text: "Selected to Adjacent Unselected", icon: "RESTRICT_SELECT_OFF", args: "('uv.snap_selected', text='Selected to Adjacent Unselected', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "uv.snap_cursor", text: "Cursor to Origin", icon: "PIVOT_CURSOR", args: "('uv.snap_cursor', text='Cursor to Origin', icon='PIVOT_CURSOR')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("pie.operator('uv.snap_cursor', text='Cursor to Pixels', icon='PIVOT_CURSOR').target", "'PIXELS'"),
                    ("pie.operator('uv.snap_selected', text='Selected to Pixels', icon='RESTRICT_SELECT_OFF').target", "'PIXELS'"),
                    ("pie.operator('uv.snap_cursor', text='Cursor to Selected', icon='PIVOT_CURSOR').target", "'SELECTED'"),
                    ("pie.operator('uv.snap_selected', text='Selected to Cursor', icon='RESTRICT_SELECT_OFF').target", "'CURSOR'"),
                    ("pie.operator('uv.snap_selected', text='Selected to Cursor (Offset)', icon='RESTRICT_SELECT_OFF').target", "'CURSOR_OFFSET'"),
                    ("pie.operator('uv.snap_selected', text='Selected to Adjacent Unselected', icon='RESTRICT_SELECT_OFF').target", "'ADJACENT_UNSELECTED'"),
                    ("pie.operator('uv.snap_cursor', text='Cursor to Origin', icon='PIVOT_CURSOR').target", "'ORIGIN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "EXEC_REGION_WIN", "uv.snap_cursor", "Cursor to Pixels", "PIVOT_CURSOR", "PIXELS",
                    "uv.snap_selected", "Selected to Pixels", "RESTRICT_SELECT_OFF", "Cursor to Selected",
                    "SELECTED", "Selected to Cursor", "CURSOR", "Selected to Cursor (Offset)", "CURSOR_OFFSET",
                    "Selected to Adjacent Unselected", "ADJACENT_UNSELECTED", "Cursor to Origin", "ORIGIN",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_view_pie", bases: &[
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
                owner: "IMAGE_MT_view_pie", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.separator",
                    "pie.separator", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "image.view_all", text: "", icon: "", args: "('image.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "image.view_selected", text: "Frame Selected", icon: "ZOOM_SELECTED", args: "('image.view_selected', text='Frame Selected', icon='ZOOM_SELECTED')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "image.view_center_cursor", text: "Center View to Cursor", icon: "", args: "('image.view_center_cursor', text='Center View to Cursor')" },
                    LayoutNode { kind: "separator", receiver: "pie", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "pie", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "image.view_zoom_ratio", text: "Zoom 1:1", icon: "", args: "('image.view_zoom_ratio', text='Zoom 1:1')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "image.view_all", text: "Frame All Fit", icon: "", args: "('image.view_all', text='Frame All Fit')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
                    ("show_uvedit", "sima.show_uvedit"), ("show_maskedit", "sima.show_maskedit"),
                    ("pie", "layout.menu_pie()"),
                    ("pie.operator('image.view_zoom_ratio', text='Zoom 1:1').ratio", "1"),
                    ("pie.operator('image.view_all', text='Frame All Fit').fit_view", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "image.view_all", "image.view_selected", "Frame Selected", "ZOOM_SELECTED",
                    "image.view_center_cursor", "Center View to Cursor", "image.view_zoom_ratio", "Zoom 1:1",
                    "Frame All Fit",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_HT_tool_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "TOOL_HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'TOOL_HEADER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_HT_tool_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.draw_tool_settings", "layout.separator_spacer", "self.draw_mode_settings",
                ],
                layout: &[
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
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
            MethodDef {
                owner: "IMAGE_HT_tool_header", name: "draw_tool_settings",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_toolsystem_common: ToolSelectPanelHelper",
                ],
                calls: &[
                    "ToolSelectPanelHelper.draw_active_tool_header", "getattr", "draw_fn", "layout.popover",
                    "layout.popover", "layout.popover", "layout.popover", "layout.popover", "layout.popover",
                ],
                layout: &[
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_paint_settings_advanced", text: "", icon: "", args: "('IMAGE_PT_paint_settings_advanced')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_tools_brush_texture", text: "", icon: "", args: "('IMAGE_PT_tools_brush_texture')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_tools_mask_texture", text: "", icon: "", args: "('IMAGE_PT_tools_mask_texture')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_paint_stroke", text: "", icon: "", args: "('IMAGE_PT_paint_stroke')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_tools_brush_shape", text: "", icon: "", args: "('IMAGE_PT_tools_brush_shape')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "IMAGE_PT_tools_brush_display", text: "", icon: "", args: "('IMAGE_PT_tools_brush_display')" },
                ],
                checks: &[
                    ("tool", "Is None"), ("draw_fn", "IsNot None"), ("tool_mode", "Eq 'PAINT'"),
                    ("tool", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("tool", "ToolSelectPanelHelper.draw_active_tool_header(context, layout)"),
                    ("tool_mode", "context.mode if tool is None else tool.mode"),
                    ("draw_fn", "getattr(_draw_tool_settings_context_mode, tool_mode, None)"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp", "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PAINT", "IMAGE_PT_paint_settings_advanced", "IMAGE_PT_tools_brush_texture",
                    "IMAGE_PT_tools_mask_texture", "IMAGE_PT_paint_stroke", "IMAGE_PT_tools_brush_shape",
                    "IMAGE_PT_tools_brush_display",
                ],
            },
            MethodDef {
                owner: "IMAGE_HT_tool_header", name: "draw_mode_settings",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "bl_ui.space_toolsystem_common: ToolSelectPanelHelper",
                ],
                calls: &[
                    "ToolSelectPanelHelper.tool_active_from_context", "layout.popover_group",
                ],
                layout: &[
                    LayoutNode { kind: "popover_group", receiver: "layout", target: "", text: "", icon: "", args: "(space_type='IMAGE_EDITOR', region_type='UI', context='.imagepaint_2d', category='')" },
                ],
                checks: &[
                    ("tool", "Is None"), ("tool_mode", "Eq 'PAINT'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("tool", "ToolSelectPanelHelper.tool_active_from_context(context)"),
                    ("tool_mode", "context.mode if tool is None else tool.mode"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp", "If",
                ],
                nested: &[],
                strings: &[
                    "PAINT", "IMAGE_EDITOR", "UI", ".imagepaint_2d", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "_draw_tool_settings_context_mode", bases: &[],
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
                owner: "_draw_tool_settings_context_mode", name: "UV",
                args: &[
                    "context", "layout", "tool",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "UnifiedPaintPanel.prop_unified", "UnifiedPaintPanel.prop_unified",
                ],
                layout: &[],
                checks: &[
                    ("context.mode", "Eq 'EDIT_MESH'"),
                ],
                assignments: &[
                    ("tool_settings", "context.tool_settings"), ("uv_sculpt", "tool_settings.uv_sculpt"),
                    ("brush", "uv_sculpt.brush"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "EDIT_MESH", "size", "use_pressure_size", "use_unified_size", "strength",
                    "use_pressure_strength", "use_unified_strength",
                ],
            },
            MethodDef {
                owner: "_draw_tool_settings_context_mode", name: "PAINT",
                args: &[
                    "context", "layout", "tool",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "BrushAssetShelf.draw_popup_selector", "brush_basic_texpaint_settings",
                ],
                layout: &[],
                checks: &[
                    ("tool", "Is None"), ("brush", "Is None"),
                ],
                assignments: &[
                    ("paint", "context.tool_settings.image_paint"), ("brush", "paint.brush"),
                ],
                returns: &[
                    "", "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_HT_header", name: "draw_xform_template",
                args: &[
                    "layout", "context",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "len", "next", "iter", "iface_", "layout.row", "row.prop", "row.row",
                    "sub.popover", "layout.row", "row.prop", "row.row", "sub.prop_with_popover",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_uv", text: "", icon: "", args: "(tool_settings, 'use_snap_uv', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "IMAGE_PT_snapping", text: "text", icon: "act_snap_icon", args: "(panel='IMAGE_PT_snapping', icon=act_snap_icon, text=text)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_proportional_edit", text: "", icon: "'PROP_CON' if tool_settings.use_proportional_connected else 'PROP_ON'", args: "(tool_settings, 'use_proportional_edit', icon_only=True, icon='PROP_CON' if tool_settings.use_proportional_connected else 'PROP_ON')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "tool_settings.use_proportional_edit", text: "", icon: "", args: "tool_settings.use_proportional_edit" },
                    LayoutNode { kind: "prop_with_popover", receiver: "sub <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', text='', icon_only=True, panel='IMAGE_PT_proportional_edit')" },
                ],
                checks: &[
                    ("len(snap_uv_elements)", "Eq 1"),
                ],
                assignments: &[
                    ("sima", "context.space_data"), ("show_uvedit", "sima.show_uvedit"),
                    ("tool_settings", "context.tool_settings"),
                    ("snap_uv_elements", "tool_settings.snap_uv_element"), ("text", "''"),
                    ("elem", "next(iter(snap_uv_elements))"),
                    ("act_snap_icon", "tool_settings.bl_rna.properties['snap_uv_element'].enum_items[elem].icon"),
                    ("text", "iface_('Mix', i18n_contexts.id_image)"), ("act_snap_icon", "'NONE'"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "tool_settings.use_proportional_edit"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "pivot_point", "", "snap_uv_element", "Mix", "NONE", "use_snap_uv", "IMAGE_PT_snapping",
                    "use_proportional_edit", "PROP_CON", "PROP_ON", "proportional_edit_falloff",
                    "IMAGE_PT_proportional_edit",
                ],
            },
            MethodDef {
                owner: "IMAGE_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.prop", "layout.prop",
                    "layout.template_edit_mode_selection", "layout.row", "row.operator", "row.operator",
                    "row.operator", "layout.prop", "layout.prop", "IMAGE_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "IMAGE_HT_header.draw_xform_template", "layout.template_ID",
                    "layout.template_ID", "layout.prop", "layout.row", "row.prop", "row.row",
                    "sub.prop_with_popover", "layout.prop", "layout.separator_spacer", "layout.row",
                    "row.prop", "row.row", "sub.popover", "layout.row", "row.prop", "row.row", "sub.popover",
                    "layout.prop_search", "layout.row", "row.prop", "layout.row", "row.prop",
                    "layout.template_image_layers", "layout.row", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "ui_mode", text: "", icon: "", args: "(sima, 'ui_mode', text='')" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "use_uv_select_sync", text: "", icon: "", args: "(tool_settings, 'use_uv_select_sync', text='')" },
                    LayoutNode { kind: "template_edit_mode_selection", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "uv.select_mode", text: "", icon: "UV_VERTEXSEL", args: "('uv.select_mode', text='', icon='UV_VERTEXSEL', depress=uv_select_mode == 'VERTEX')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "uv.select_mode", text: "", icon: "UV_EDGESEL", args: "('uv.select_mode', text='', icon='UV_EDGESEL', depress=uv_select_mode == 'EDGE')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "uv.select_mode", text: "", icon: "UV_FACESEL", args: "('uv.select_mode', text='', icon='UV_FACESEL', depress=uv_select_mode == 'FACE')" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "use_uv_select_island", text: "", icon: "", args: "(tool_settings, 'use_uv_select_island', icon_only=True)" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "uv_sticky_select_mode", text: "", icon: "", args: "(tool_settings, 'uv_sticky_select_mode', icon_only=True)" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'image', new='image.new', open='image.open')" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'mask', new='mask.new')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "pivot_point", text: "", icon: "", args: "(sima, 'pivot_point', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_proportional_edit_mask", text: "", icon: "", args: "(tool_settings, 'use_proportional_edit_mask', text='', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "tool_settings.use_proportional_edit_mask", text: "", icon: "", args: "tool_settings.use_proportional_edit_mask" },
                    LayoutNode { kind: "prop_with_popover", receiver: "sub <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', text='', icon_only=True, panel='IMAGE_PT_proportional_edit')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sima", target: "use_image_pin", text: "", icon: "", args: "(sima, 'use_image_pin', text='', emboss=False)" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- sima", target: "show_gizmo", text: "", icon: "GIZMO", args: "(sima, 'show_gizmo', icon='GIZMO', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "sima.show_gizmo", text: "", icon: "", args: "sima.show_gizmo" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "IMAGE_PT_gizmo_display", text: "", icon: "", args: "(panel='IMAGE_PT_gizmo_display', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "show_overlays", text: "", icon: "OVERLAY", args: "(overlay, 'show_overlays', icon='OVERLAY', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "IMAGE_PT_overlay", text: "", icon: "", args: "(panel='IMAGE_PT_overlay', text='')" },
                    LayoutNode { kind: "prop_search", receiver: "layout <- mesh.uv_layers", target: "active", text: "", icon: "GROUP_UVS", args: "(mesh.uv_layers, 'active', mesh, 'uv_layers', text='', icon='GROUP_UVS')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- sima", target: "show_sequencer_scene", text: "", icon: "", args: "(sima, 'show_sequencer_scene', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- sima", target: "show_stereo_3d", text: "", icon: "", args: "(sima, 'show_stereo_3d', text='')" },
                    LayoutNode { kind: "template_image_layers", receiver: "layout", target: "ima", text: "", icon: "", args: "(ima, iuser)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- sima", target: "display_channels", text: "", icon: "", args: "(sima, 'display_channels', icon_only=True)" },
                ],
                checks: &[
                    ("sima.mode", "NotEq 'UV'"), ("uv_select_mode", "Eq 'VERTEX'"),
                    ("uv_select_mode", "Eq 'EDGE'"), ("uv_select_mode", "Eq 'FACE'"),
                    ("seq_scene", "NotEq scene"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("overlay", "sima.overlay"),
                    ("ima", "sima.image"), ("iuser", "sima.image_user"),
                    ("tool_settings", "context.tool_settings"), ("show_render", "sima.show_render"),
                    ("show_uvedit", "sima.show_uvedit"), ("show_maskedit", "sima.show_maskedit"),
                    ("row", "layout.row(align=True)"), ("uv_select_mode", "tool_settings.uv_select_mode[:]"),
                    ("row.operator('uv.select_mode', text='', icon='UV_VERTEXSEL', depress=uv_select_mode == 'VERTEX').type", "'VERTEX'"),
                    ("row.operator('uv.select_mode', text='', icon='UV_EDGESEL', depress=uv_select_mode == 'EDGE').type", "'EDGE'"),
                    ("row.operator('uv.select_mode', text='', icon='UV_FACESEL', depress=uv_select_mode == 'FACE').type", "'FACE'"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "tool_settings.use_proportional_edit_mask"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "sima.show_gizmo"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub.active", "overlay.show_overlays"),
                    ("mesh", "context.edit_object.data"), ("seq_scene", "context.sequencer_scene"),
                    ("scene", "context.scene"), ("row", "layout.row()"), ("row", "layout.row()"),
                    ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "UV", "ui_mode", "", "use_uv_select_sync", "uv.select_mode", "UV_VERTEXSEL", "VERTEX",
                    "UV_EDGESEL", "EDGE", "UV_FACESEL", "FACE", "use_uv_select_island",
                    "uv_sticky_select_mode", "image", "image.new", "image.open", "mask", "mask.new",
                    "pivot_point", "use_proportional_edit_mask", "proportional_edit_falloff",
                    "IMAGE_PT_proportional_edit", "use_image_pin", "show_gizmo", "GIZMO",
                    "IMAGE_PT_gizmo_display", "show_overlays", "OVERLAY", "IMAGE_PT_overlay", "active",
                    "uv_layers", "GROUP_UVS", "show_sequencer_scene", "show_stereo_3d", "display_channels",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "IMAGE_MT_editor_menus",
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
            ("bl_idname", "'IMAGE_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_view", text: "", icon: "", args: "('IMAGE_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_select", text: "", icon: "", args: "('IMAGE_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_select", text: "", icon: "", args: "('MASK_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_image", text: "* Image", icon: "", args: "('IMAGE_MT_image', text='* Image')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_image", text: "Image", icon: "", args: "('IMAGE_MT_image', text='Image')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "IMAGE_MT_uvs", text: "", icon: "", args: "('IMAGE_MT_uvs')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_add", text: "", icon: "", args: "('MASK_MT_add')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_mask", text: "", icon: "", args: "('MASK_MT_mask')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("ima", "sima.image"),
                    ("show_uvedit", "sima.show_uvedit"), ("show_maskedit", "sima.show_maskedit"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "IMAGE_MT_view", "IMAGE_MT_select", "MASK_MT_select", "IMAGE_MT_image", "* Image", "Image",
                    "IMAGE_MT_uvs", "MASK_MT_add", "MASK_MT_mask",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_MT_mask_context_menu", bases: &[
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
                owner: "IMAGE_MT_mask_context_menu", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima.show_maskedit",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_MT_mask_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    ".properties_mask_common: draw_mask_context_menu",
                ],
                calls: &[
                    "draw_mask_context_menu",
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
        name: "IMAGE_PT_mask", bases: &[
            "MASK_PT_mask", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Mask",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_mask_layers", bases: &[
            "MASK_PT_layers", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Mask",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_active_mask_spline", bases: &[
            "MASK_PT_spline", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Mask",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_active_mask_point", bases: &[
            "MASK_PT_point", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Mask",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_mask_animation", bases: &[
            "MASK_PT_animation", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Mask",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Mask'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_snapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Snapping",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Snapping'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_snapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.prop", "col.label", "col.row", "bool",
                    "tool_settings.snap_uv_element.difference", "row.prop", "col.separator", "col.label",
                    "col.row", "row.prop", "row.prop", "row.prop", "col.label", "col.row", "row.prop",
                    "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Snap Target", icon: "", args: "(text='Snap Target')" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "snap_uv_element", text: "", icon: "", args: "(tool_settings, 'snap_uv_element', expand=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Snap Base", icon: "", args: "(text='Snap Base')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "bool(tool_settings.snap_uv_element.difference({'INCREMENT', 'GRID'}))", text: "", icon: "", args: "bool(tool_settings.snap_uv_element.difference({'INCREMENT', 'GRID'}))" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "snap_target", text: "", icon: "", args: "(tool_settings, 'snap_target', expand=True)" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Affect", icon: "", args: "(text='Affect')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_translate", text: "Move", icon: "", args: "(tool_settings, 'use_snap_translate', text='Move', text_ctxt=i18n_contexts.operator_default, toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_rotate", text: "Rotate", icon: "", args: "(tool_settings, 'use_snap_rotate', text='Rotate', text_ctxt=i18n_contexts.operator_default, toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_scale", text: "Scale", icon: "", args: "(tool_settings, 'use_snap_scale', text='Scale', text_ctxt=i18n_contexts.operator_default, toggle=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Rotation Increment", icon: "", args: "(text='Rotation Increment')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "snap_angle_increment_2d", text: "", icon: "", args: "(tool_settings, 'snap_angle_increment_2d', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "snap_angle_increment_2d_precision", text: "", icon: "", args: "(tool_settings, 'snap_angle_increment_2d_precision', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("tool_settings", "context.tool_settings"), ("layout", "self.layout"),
                    ("col", "layout.column()"), ("row", "col.row(align=True)"),
                    ("row.active", "bool(tool_settings.snap_uv_element.difference({'INCREMENT', 'GRID'}))"),
                    ("row", "col.row(align=True)"), ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Snap Target", "snap_uv_element", "Snap Base", "INCREMENT", "GRID", "snap_target",
                    "Affect", "use_snap_translate", "Move", "use_snap_rotate", "Rotate", "use_snap_scale",
                    "Scale", "Rotation Increment", "snap_angle_increment_2d", "",
                    "snap_angle_increment_2d_precision",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_proportional_edit", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Proportional Editing",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Proportional Editing'"), ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_proportional_edit", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.separator", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "use_proportional_connected", text: "", icon: "", args: "(tool_settings, 'use_proportional_connected')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_edit_falloff", text: "", icon: "", args: "(tool_settings, 'proportional_edit_falloff', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "proportional_size", text: "", icon: "", args: "(tool_settings, 'proportional_size')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_proportional_connected", "proportional_edit_falloff", "proportional_size",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_image_properties", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Image",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Image",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Image'"),
            ("bl_label", "'Image'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_image_properties", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima.image",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_image_properties", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_image",
                ],
                layout: &[
                    LayoutNode { kind: "template_image", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'image', iuser, multiview=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("iuser", "sima.image_user"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "image",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_view_display", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Display",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_label", "'Display'"),
            ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_view_display", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and (sima.image or sima.show_uvedit)",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_view_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.row", "row.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- ima", target: "display_aspect", text: "Aspect Ratio", icon: "", args: "(ima, 'display_aspect', text='Aspect Ratio')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "ima.source != 'TILED'", text: "", icon: "", args: "ima.source != 'TILED'" },
                    LayoutNode { kind: "prop", receiver: "row <- sima", target: "show_repeat", text: "Repeat Image", icon: "", args: "(sima, 'show_repeat', text='Repeat Image')" },
                    LayoutNode { kind: "prop", receiver: "col <- uvedit", target: "show_pixel_coords", text: "Pixel Coordinates", icon: "", args: "(uvedit, 'show_pixel_coords', text='Pixel Coordinates')" },
                ],
                checks: &[
                    ("ima.source", "NotEq 'TILED'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("sima", "context.space_data"), ("ima", "sima.image"), ("show_uvedit", "sima.show_uvedit"),
                    ("uvedit", "sima.uv_editor"), ("col", "layout.column()"), ("row", "col.row()"),
                    ("row.active", "ima.source != 'TILED'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "display_aspect", "Aspect Ratio", "TILED", "show_repeat", "Repeat Image",
                    "show_pixel_coords", "Pixel Coordinates",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_UL_render_slots", bases: &[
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
                owner: "IMAGE_UL_render_slots", name: "draw_item",
                args: &[
                    "self", "_context", "layout", "_data", "item", "_icon", "_active_data", "_active_propname",
                    "_index",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- slot", target: "name", text: "", icon: "", args: "(slot, 'name', text='', emboss=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("slot", "item"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "name", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_render_slots", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Render Slots",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Image",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Image'"),
            ("bl_label", "'Render Slots'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_render_slots", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and sima.image and sima.show_render",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_render_slots", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.column", "col.template_list", "row.column", "col.operator",
                    "col.operator", "col.separator", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "col", target: "IMAGE_UL_render_slots", text: "", icon: "", args: "('IMAGE_UL_render_slots', 'render_slots', ima, 'render_slots', ima.render_slots, 'active_index', rows=3)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "image.add_render_slot", text: "", icon: "ADD", args: "('image.add_render_slot', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "image.remove_render_slot", text: "", icon: "REMOVE", args: "('image.remove_render_slot', icon='REMOVE', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "image.clear_render_slot", text: "", icon: "X", args: "('image.clear_render_slot', icon='X', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("ima", "sima.image"),
                    ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "IMAGE_UL_render_slots", "render_slots", "active_index", "image.add_render_slot", "ADD",
                    "", "image.remove_render_slot", "REMOVE", "image.clear_render_slot", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_UL_udim_tiles", bases: &[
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
                owner: "IMAGE_UL_udim_tiles", name: "draw_item",
                args: &[
                    "self", "_context", "layout", "_data", "item", "_icon", "_active_data", "_active_propname",
                    "_index",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- tile", target: "label", text: "", icon: "", args: "(tile, 'label', text='', emboss=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("tile", "item"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "label", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_udim_tiles", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "UDIM Tiles",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Image",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Image'"),
            ("bl_label", "'UDIM Tiles'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_udim_tiles", name: "poll",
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
                    ("sima.image.source", "Eq 'TILED'"),
                ],
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and sima.image and (sima.image.source == 'TILED')",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "TILED",
                ],
            },
            MethodDef {
                owner: "IMAGE_PT_udim_tiles", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.column", "col.template_list", "row.column", "col.column",
                    "sub.operator", "sub.operator", "layout.column", "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "col", target: "IMAGE_UL_udim_tiles", text: "", icon: "", args: "('IMAGE_UL_udim_tiles', '', ima, 'tiles', ima.tiles, 'active_index', rows=4)" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "image.tile_add", text: "", icon: "ADD", args: "('image.tile_add', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "image.tile_remove", text: "", icon: "REMOVE", args: "('image.tile_remove', icon='REMOVE', text='')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "image.tile_fill", text: "", icon: "", args: "('image.tile_fill')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("ima", "sima.image"),
                    ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"),
                    ("sub", "col.column(align=True)"), ("tile", "ima.tiles.active"),
                    ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "IMAGE_UL_udim_tiles", "", "tiles", "active_index", "image.tile_add", "ADD",
                    "image.tile_remove", "REMOVE", "image.tile_fill",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_paint_select", bases: &[
            "Panel", "ImagePaintPanel", "BrushSelectPanel",
        ],
        bl_idname: "",
        bl_label: "Brush Asset",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Brush Asset'"), ("bl_context", "'.paint_common_2d'"), ("bl_category", "'Tool'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_paint_select", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.active_tool_uses_brushes", "cls.get_brush_mode",
                ],
                layout: &[],
                checks: &[
                    ("cls.get_brush_mode(context)", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "cls.active_tool_uses_brushes(context) and cls.get_brush_mode(context) is not None",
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
        name: "IMAGE_PT_paint_settings", bases: &[
            "Panel", "ImagePaintPanel",
        ],
        bl_idname: "",
        bl_label: "Brush Settings",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_category", "'Tool'"), ("bl_label", "'Brush Settings'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_paint_settings", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.paint_settings_from_active_tool", "cls.active_tool_uses_brushes",
                ],
                layout: &[],
                checks: &[
                    ("settings.brush", "IsNot None"),
                ],
                assignments: &[
                    ("settings", "cls.paint_settings_from_active_tool(context)"),
                ],
                returns: &[
                    "cls.active_tool_uses_brushes(context) and settings and (settings.brush is not None)",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_paint_settings", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.paint_settings_from_active_tool", "brush_settings", "layout.column",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("settings", "self.paint_settings_from_active_tool(context)"), ("brush", "settings.brush"),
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
        name: "IMAGE_PT_paint_settings_advanced", bases: &[
            "Panel", "ImagePaintPanel",
        ],
        bl_idname: "",
        bl_label: "Advanced",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_parent_id", "'IMAGE_PT_paint_settings'"),
            ("bl_category", "'Tool'"), ("bl_label", "'Advanced'"), ("bl_ui_units_x", "12"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_paint_settings_advanced", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.paint_settings_from_active_tool",
                ],
                layout: &[],
                checks: &[
                    ("settings.brush", "IsNot None"),
                ],
                assignments: &[
                    ("settings", "cls.paint_settings_from_active_tool(context)"),
                ],
                returns: &[
                    "settings and settings.brush is not None",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_paint_settings_advanced", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.paint_settings_from_active_tool", "brush_settings_advanced", "layout.column",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("settings", "self.paint_settings_from_active_tool(context)"), ("brush", "settings.brush"),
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
        name: "IMAGE_PT_paint_color", bases: &[
            "Panel", "ImagePaintPanel",
        ],
        bl_idname: "",
        bl_label: "Color Picker",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_parent_id", "'IMAGE_PT_paint_settings'"),
            ("bl_category", "'Tool'"), ("bl_label", "'Color Picker'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_paint_color", name: "poll",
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
                assignments: &[
                    ("settings", "context.tool_settings.image_paint"), ("brush", "settings.brush"),
                    ("capabilities", "brush.image_paint_capabilities"),
                ],
                returns: &[
                    "False", "capabilities.has_color",
                ],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_paint_color", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "draw_color_settings",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("settings", "context.tool_settings.image_paint"),
                    ("brush", "settings.brush"),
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
        name: "IMAGE_PT_paint_swatches", bases: &[
            "Panel", "ImagePaintPanel", "ColorPalettePanel",
        ],
        bl_idname: "",
        bl_label: "Color Palette",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_category", "'Tool'"), ("bl_context", "'.paint_common_2d'"),
            ("bl_parent_id", "'IMAGE_PT_paint_settings'"), ("bl_label", "'Color Palette'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_paint_clone", bases: &[
            "Panel", "ImagePaintPanel", "ClonePanel",
        ],
        bl_idname: "",
        bl_label: "Clone from Image/UV Map",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_category", "'Tool'"), ("bl_context", "'.paint_common_2d'"),
            ("bl_parent_id", "'IMAGE_PT_paint_settings'"), ("bl_label", "'Clone from Image/UV Map'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_tools_brush_display", bases: &[
            "Panel", "BrushButtonsPanel", "DisplayPanel",
        ],
        bl_idname: "",
        bl_label: "Cursor",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_parent_id", "'IMAGE_PT_paint_settings'"),
            ("bl_category", "'Tool'"), ("bl_label", "'Cursor'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
            ("bl_ui_units_x", "15"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_tools_brush_texture", bases: &[
            "BrushButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Texture",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Texture'"), ("bl_context", "'.paint_common_2d'"),
            ("bl_parent_id", "'IMAGE_PT_paint_settings'"), ("bl_category", "'Tool'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_tools_brush_texture", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.template_ID_preview", "brush_texture_settings",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID_preview", receiver: "col", target: "tex_slot", text: "", icon: "", args: "(tex_slot, 'texture', new='texture.new', rows=3, cols=8)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings.image_paint"),
                    ("brush", "tool_settings.brush"), ("tex_slot", "brush.texture_slot"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "texture", "texture.new",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_tools_mask_texture", bases: &[
            "Panel", "BrushButtonsPanel", "TextureMaskPanel",
        ],
        bl_idname: "",
        bl_label: "Texture Mask",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_parent_id", "'IMAGE_PT_paint_settings'"),
            ("bl_category", "'Tool'"), ("bl_label", "'Texture Mask'"), ("bl_ui_units_x", "12"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_paint_stroke", bases: &[
            "BrushButtonsPanel", "Panel", "StrokePanel",
        ],
        bl_idname: "",
        bl_label: "Stroke",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Stroke'"), ("bl_context", "'.paint_common_2d'"),
            ("bl_parent_id", "'IMAGE_PT_paint_settings'"), ("bl_category", "'Tool'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_paint_stroke_smooth_stroke", bases: &[
            "Panel", "BrushButtonsPanel", "SmoothStrokePanel",
        ],
        bl_idname: "",
        bl_label: "Stabilize Stroke",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_stroke",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_context", "'.paint_common_2d'"), ("bl_label", "'Stabilize Stroke'"),
            ("bl_parent_id", "'IMAGE_PT_paint_stroke'"), ("bl_category", "'Tool'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_tools_brush_shape", bases: &[
            "BrushButtonsPanel", "Panel", "ShapePanel",
        ],
        bl_idname: "",
        bl_label: "Shape",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".paint_common_2d",
        bl_category: "Tool",
        bl_parent_id: "IMAGE_PT_paint_settings",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Shape'"), ("bl_context", "'.paint_common_2d'"),
            ("bl_parent_id", "'IMAGE_PT_paint_settings'"), ("bl_category", "'Tool'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_PT_tools_imagepaint_symmetry", bases: &[
            "BrushButtonsPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Tiling",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: ".imagepaint_2d",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_context", "'.imagepaint_2d'"), ("bl_label", "'Tiling'"), ("bl_category", "'Tool'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_tools_imagepaint_symmetry", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- ipaint", target: "tile_x", text: "X", icon: "", args: "(ipaint, 'tile_x', text='X', toggle=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- ipaint", target: "tile_y", text: "Y", icon: "", args: "(ipaint, 'tile_y', text='Y', toggle=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("ipaint", "tool_settings.image_paint"), ("col", "layout.column(align=True)"),
                    ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "tile_x", "X", "tile_y", "Y",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_uv_sculpt_curve", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Falloff",
        bl_space_type: "TOPBAR",
        bl_region_type: "HEADER",
        bl_context: ".uv_sculpt",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TOPBAR'"), ("bl_region_type", "'HEADER'"), ("bl_context", "'.uv_sculpt'"),
            ("bl_label", "'Falloff'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_uv_sculpt_curve", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "layout.column", "col.template_curve_mapping",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- props", target: "curve_distance_falloff_preset", text: "", icon: "", args: "(props, 'curve_distance_falloff_preset', expand=True)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_curve_mapping", receiver: "col", target: "props", text: "", icon: "", args: "(props, 'curve_distance_falloff')" },
                ],
                checks: &[
                    ("props.curve_distance_falloff_preset", "Eq 'CUSTOM'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("props", "context.scene.tool_settings.uv_sculpt"),
                    ("col", "layout.column()"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "curve_distance_falloff_preset", "CUSTOM", "curve_distance_falloff",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_uv_sculpt_options", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Options",
        bl_space_type: "TOPBAR",
        bl_region_type: "HEADER",
        bl_context: ".uv_sculpt",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TOPBAR'"), ("bl_region_type", "'HEADER'"), ("bl_context", "'.uv_sculpt'"),
            ("bl_label", "'Options'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_uv_sculpt_options", name: "draw",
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
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "uv_sculpt_lock_borders", text: "", icon: "", args: "(tool_settings, 'uv_sculpt_lock_borders')" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "uv_sculpt_all_islands", text: "", icon: "", args: "(tool_settings, 'uv_sculpt_all_islands')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("tool_settings", "context.tool_settings"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv_sculpt_lock_borders", "uv_sculpt_all_islands",
                ],
            },
        ],
    },
    ClassDef {
        name: "ImageScopesPanel", bases: &[],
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
                owner: "ImageScopesPanel", name: "poll",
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
                    ("sima.mode", "Eq 'PAINT'"), ("ob.mode", "In {'TEXTURE_PAINT', 'EDIT'}"),
                ],
                assignments: &[
                    ("sima", "context.space_data"), ("ob", "context.active_object"),
                ],
                returns: &[
                    "False", "False", "False", "True",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PAINT", "TEXTURE_PAINT", "EDIT",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_view_histogram", bases: &[
            "ImageScopesPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Histogram",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Scopes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Scopes'"),
            ("bl_label", "'Histogram'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_view_histogram", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_histogram", "layout.row", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_histogram", receiver: "layout", target: "sima.scopes", text: "", icon: "", args: "(sima.scopes, 'histogram')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- hist", target: "mode", text: "", icon: "", args: "(hist, 'mode', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- hist", target: "show_line", text: "", icon: "", args: "(hist, 'show_line', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
                    ("hist", "sima.scopes.histogram"), ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "histogram", "mode", "show_line", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_view_waveform", bases: &[
            "ImageScopesPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Waveform",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Scopes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Scopes'"),
            ("bl_label", "'Waveform'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_view_waveform", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_waveform", "layout.split", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_waveform", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'scopes')" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.75)" },
                    LayoutNode { kind: "prop", receiver: "row <- sima.scopes", target: "waveform_alpha", text: "", icon: "", args: "(sima.scopes, 'waveform_alpha')" },
                    LayoutNode { kind: "prop", receiver: "row <- sima.scopes", target: "waveform_mode", text: "", icon: "", args: "(sima.scopes, 'waveform_mode', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
                    ("row", "layout.split(factor=0.75)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "scopes", "waveform_alpha", "waveform_mode", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_view_vectorscope", bases: &[
            "ImageScopesPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Vectorscope",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Scopes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Scopes'"),
            ("bl_label", "'Vectorscope'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_view_vectorscope", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_vectorscope", "layout.split", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_vectorscope", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'scopes')" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.75)" },
                    LayoutNode { kind: "prop", receiver: "row <- sima.scopes", target: "vectorscope_alpha", text: "", icon: "", args: "(sima.scopes, 'vectorscope_alpha')" },
                    LayoutNode { kind: "prop", receiver: "row <- sima.scopes", target: "vectorscope_mode", text: "", icon: "", args: "(sima.scopes, 'vectorscope_mode', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
                    ("row", "layout.split(factor=0.75)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "scopes", "vectorscope_alpha", "vectorscope_mode", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_sample_line", bases: &[
            "ImageScopesPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Sample Line",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Scopes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Scopes'"),
            ("bl_label", "'Sample Line'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_sample_line", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.template_histogram", "layout.row", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "image.sample_line", text: "", icon: "", args: "('image.sample_line')" },
                    LayoutNode { kind: "template_histogram", receiver: "layout", target: "sima", text: "", icon: "", args: "(sima, 'sample_histogram')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- hist", target: "mode", text: "", icon: "", args: "(hist, 'mode', expand=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- hist", target: "show_line", text: "", icon: "", args: "(hist, 'show_line', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
                    ("hist", "sima.sample_histogram"), ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "image.sample_line", "sample_histogram", "mode", "show_line", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_scope_sample", bases: &[
            "ImageScopesPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Samples",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Scopes",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Scopes'"),
            ("bl_label", "'Samples'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_scope_sample", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                    LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- sima.scopes", target: "use_full_resolution", text: "", icon: "", args: "(sima.scopes, 'use_full_resolution')" },
                    LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "not sima.scopes.use_full_resolution", text: "", icon: "", args: "not sima.scopes.use_full_resolution" },
                    LayoutNode { kind: "prop", receiver: "col <- sima.scopes", target: "accuracy", text: "", icon: "", args: "(sima.scopes, 'accuracy')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"),
                    ("sima", "context.space_data"), ("col", "flow.column()"), ("col", "flow.column()"),
                    ("col.active", "not sima.scopes.use_full_resolution"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_full_resolution", "accuracy",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_uv_cursor", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "2D Cursor",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
            ("bl_label", "'2D Cursor'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_uv_cursor", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and (sima.show_uvedit or sima.show_maskedit)",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_uv_cursor", name: "draw",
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
                    LayoutNode { kind: "prop", receiver: "col <- sima", target: "cursor_location", text: "Location", icon: "", args: "(sima, 'cursor_location', text='Location')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"),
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
        name: "IMAGE_PT_gizmo_display", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Gizmos",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Gizmos'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_gizmo_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.separator", "col.column", "colsub.prop", "col.column",
                    "colsub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Viewport Gizmos", icon: "", args: "(text='Viewport Gizmos')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "view.show_gizmo", text: "", icon: "", args: "view.show_gizmo" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "colsub <- view", target: "show_gizmo_navigate", text: "Navigate", icon: "", args: "(view, 'show_gizmo_navigate', text='Navigate')" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "colsub <- view", target: "show_gizmo_active_node", text: "", icon: "", args: "(view, 'show_gizmo_active_node')" },
                ],
                checks: &[
                    ("image", "IsNot None"), ("image.type", "Eq 'COMPOSITING'"),
                    ("view.ui_mode", "In ('VIEW', 'MASK')"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("view", "context.space_data"), ("col", "layout.column()"),
                    ("col.active", "view.show_gizmo"), ("colsub", "col.column()"), ("image", "view.image"),
                    ("show_compositor_gizmos", "image is not None and image.type == 'COMPOSITING' and (view.ui_mode in ('VIEW', 'MASK'))"),
                    ("colsub", "col.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp", "If",
                ],
                nested: &[],
                strings: &[
                    "Viewport Gizmos", "show_gizmo_navigate", "Navigate", "COMPOSITING", "VIEW", "MASK",
                    "show_gizmo_active_node",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Overlays",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Overlays'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay", name: "draw",
                args: &[
                    "self", "context",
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
        name: "IMAGE_PT_overlay_guides", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Guides",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Guides'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_guides", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.prop", "row.row", "sub.prop", "layout.row().prop", "layout.row",
                    "layout.row", "row.prop", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "show_grid_background", text: "Grid", icon: "", args: "(overlay, 'show_grid_background', text='Grid')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "sub <- uvedit", target: "show_grid_over_image", text: "Over Image", icon: "", args: "(uvedit, 'show_grid_over_image', text='Over Image')" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "sima.image is not None", text: "", icon: "", args: "sima.image is not None" },
                    LayoutNode { kind: "prop", receiver: "layout.row() <- uvedit", target: "grid_shape_source", text: "", icon: "", args: "(uvedit, 'grid_shape_source', expand=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- uvedit", target: "custom_grid_subdivisions", text: "Fixed Subdivisions", icon: "", args: "(uvedit, 'custom_grid_subdivisions', text='Fixed Subdivisions')" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "uvedit.grid_shape_source == 'FIXED'", text: "", icon: "", args: "uvedit.grid_shape_source == 'FIXED'" },
                    LayoutNode { kind: "prop", receiver: "layout <- uvedit", target: "tile_grid_shape", text: "Tiles", icon: "", args: "(uvedit, 'tile_grid_shape', text='Tiles')" },
                ],
                checks: &[
                    ("sima.image", "IsNot None"), ("uvedit.grid_shape_source", "Eq 'FIXED'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("overlay", "sima.overlay"),
                    ("uvedit", "sima.uv_editor"), ("layout.active", "overlay.show_overlays"),
                    ("row", "layout.row()"), ("sub", "row.row()"), ("sub.active", "sima.image is not None"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("row", "layout.row()"), ("row.active", "uvedit.grid_shape_source == 'FIXED'"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "show_grid_background", "Grid", "show_grid_over_image", "Over Image", "grid_shape_source",
                    "custom_grid_subdivisions", "Fixed Subdivisions", "FIXED", "tile_grid_shape", "Tiles",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_uv_stretch", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "UV Stretch",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'UV Stretch'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_stretch", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and sima.show_uvedit",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_stretch", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.row().prop", "row.row", "row.row", "subrow.prop", "subrow.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row.row() <- uvedit", target: "show_stretch", text: "", icon: "", args: "(uvedit, 'show_stretch', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "subrow", target: "uvedit.show_stretch", text: "", icon: "", args: "uvedit.show_stretch" },
                    LayoutNode { kind: "prop", receiver: "subrow <- uvedit", target: "display_stretch_type", text: "", icon: "", args: "(uvedit, 'display_stretch_type', text='')" },
                    LayoutNode { kind: "prop", receiver: "subrow <- uvedit", target: "stretch_opacity", text: "Opacity", icon: "", args: "(uvedit, 'stretch_opacity', text='Opacity')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uvedit", "sima.uv_editor"),
                    ("overlay", "sima.overlay"), ("layout.active", "overlay.show_overlays"),
                    ("row", "layout.row(align=True)"), ("subrow", "row.row()"),
                    ("subrow.active", "uvedit.show_stretch"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_stretch", "", "display_stretch_type", "stretch_opacity", "Opacity",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_uv_edit_geometry", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Geometry",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Geometry'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_edit_geometry", name: "poll",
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
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and sima.show_uvedit",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_edit_geometry", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.row", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- uvedit", target: "uv_opacity", text: "", icon: "", args: "(uvedit, 'uv_opacity')" },
                    LayoutNode { kind: "prop", receiver: "col <- uvedit", target: "edge_display_type", text: "", icon: "", args: "(uvedit, 'edge_display_type', text='')" },
                    LayoutNode { kind: "prop", receiver: "col <- uvedit", target: "show_modified_edges", text: "Modified Edges", icon: "", args: "(uvedit, 'show_modified_edges', text='Modified Edges')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "not uvedit.show_stretch", text: "", icon: "", args: "not uvedit.show_stretch" },
                    LayoutNode { kind: "prop", receiver: "row <- uvedit", target: "show_faces", text: "Faces", icon: "", args: "(uvedit, 'show_faces', text='Faces')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uvedit", "sima.uv_editor"),
                    ("overlay", "sima.overlay"), ("layout.active", "overlay.show_overlays"),
                    ("col", "layout.column()"), ("row", "col.row()"),
                    ("row.active", "not uvedit.show_stretch"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "uv_opacity", "edge_display_type", "", "show_modified_edges", "Modified Edges",
                    "show_faces", "Faces",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_uv_display", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Geometry",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Geometry'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_display", name: "poll",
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
                    ("sima.mode", "In {'UV', 'PAINT'}"),
                ],
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima and sima.mode in {'UV', 'PAINT'} and (not (sima.show_uvedit or sima.show_render))",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "UV", "PAINT",
                ],
            },
            MethodDef {
                owner: "IMAGE_PT_overlay_uv_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.prop", "row.row", "sub.prop", "sub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- uvedit", target: "show_uv", text: "", icon: "", args: "(uvedit, 'show_uv', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "uvedit.show_uv", text: "", icon: "", args: "uvedit.show_uv" },
                    LayoutNode { kind: "prop", receiver: "sub <- uvedit", target: "uv_face_opacity", text: "Faces", icon: "", args: "(uvedit, 'uv_face_opacity', text='Faces')" },
                    LayoutNode { kind: "prop", receiver: "sub <- uvedit", target: "uv_edge_opacity", text: "Edges", icon: "", args: "(uvedit, 'uv_edge_opacity', text='Edges')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uvedit", "sima.uv_editor"),
                    ("overlay", "sima.overlay"), ("layout.active", "overlay.show_overlays"),
                    ("col", "layout.column()"), ("row", "col.row(align=True)"), ("sub", "row.row()"),
                    ("sub.active", "uvedit.show_uv"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_uv", "", "uv_face_opacity", "Faces", "uv_edge_opacity", "Edges",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_image", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Image",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Image'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_image", name: "draw",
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
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "prop", receiver: "layout <- uvedit", target: "show_metadata", text: "", icon: "", args: "(uvedit, 'show_metadata')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("uvedit", "sima.uv_editor"),
                    ("overlay", "sima.overlay"), ("layout.active", "overlay.show_overlays"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_metadata",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_render_guides", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Guides",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Guides'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_render_guides", name: "poll",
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
                    ("sima.mode", "In {'MASK', 'VIEW'}"), ("(image := sima.image)", "IsNot None"),
                    ("image.source", "Eq 'VIEWER'"), ("image.type", "Eq 'COMPOSITING'"),
                ],
                assignments: &[
                    ("sima", "context.space_data"),
                ],
                returns: &[
                    "sima.mode in {'MASK', 'VIEW'} and (image := sima.image) is not None and (image.source == 'VIEWER') and (image.type == 'COMPOSITING')",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "MASK", "VIEW", "VIEWER", "COMPOSITING",
                ],
            },
            MethodDef {
                owner: "IMAGE_PT_overlay_render_guides", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "layout.prop", "layout.row", "row.prop", "row.row", "subrow.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "layout <- overlay", target: "show_text_info", text: "", icon: "", args: "(overlay, 'show_text_info')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "show_render_size", text: "", icon: "", args: "(overlay, 'show_render_size')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "subrow", target: "overlay.show_render_size", text: "", icon: "", args: "overlay.show_render_size" },
                    LayoutNode { kind: "prop", receiver: "subrow <- overlay", target: "passepartout_alpha", text: "Passepartout", icon: "", args: "(overlay, 'passepartout_alpha', text='Passepartout')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sima", "context.space_data"), ("overlay", "sima.overlay"),
                    ("layout.active", "overlay.show_overlays"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("subrow", "row.row()"),
                    ("subrow.active", "overlay.show_render_size"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_text_info", "show_render_size", "passepartout_alpha", "Passepartout",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_overlay_mask", bases: &[
            "MASK_PT_display", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "IMAGE_PT_overlay",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'IMAGE_PT_overlay'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_PT_overlay_mask", name: "poll",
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
                    ("si.mode", "Eq 'MASK'"),
                ],
                assignments: &[
                    ("si", "context.space_data"),
                ],
                returns: &[
                    "si.mode == 'MASK'",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "MASK",
                ],
            },
        ],
    },
    ClassDef {
        name: "IMAGE_PT_annotation", bases: &[
            "AnnotationDataPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "ImageAssetShelf", bases: &[
            "BrushAssetShelf",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'IMAGE_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "IMAGE_AST_brush_paint", bases: &[
            "ImageAssetShelf", "AssetShelf",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "IMAGE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("mode_prop", "'use_paint_image'"), ("brush_type_prop", "'image_brush_type'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "IMAGE_AST_brush_paint", name: "poll",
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
                    ("context.space_data.mode", "Eq 'PAINT'"),
                ],
                assignments: &[],
                returns: &[
                    "context.space_data and context.space_data.mode == 'PAINT'",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PAINT",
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
        assert_eq!(CLASSES.len(), 77);
        assert_eq!(REGISTERED_CLASSES.len(), 72);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "ImagePaintPanel");
        assert!(is_registered("IMAGE_MT_view"));
        assert!(!is_registered("ImagePaintPanel"));
        assert_eq!(layout_node_count(), 452);
        assert!(layout_operator_targets().contains(&"image.view_selected"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("ImagePaintPanel").unwrap();
        assert_eq!(class.bl_space_type, "IMAGE_EDITOR");
        assert_eq!(class.bl_region_type, "UI");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("ImagePaintPanel").is_some());
        assert!(!classes_in_space("IMAGE_EDITOR").is_empty());
    }

    #[test]
    fn image_mode_logic() {
        assert_eq!(VIEW_ZOOM_RATIOS.len(), 7);
        assert!(uv_select_mode_depressed("VERTEX", "VERTEX"));
        assert!(!uv_select_mode_depressed("EDGE", "FACE"));
        assert!(udim_tiles_poll(true, "TILED"));
        assert!(!udim_tiles_poll(true, "FILE"));
        assert!(!udim_tiles_poll(false, "TILED"));
        assert!(compositor_gizmos_visible(true, "COMPOSITING", "MASK"));
        assert!(!compositor_gizmos_visible(true, "COMPOSITING", "UV"));
        assert!(show_uv_local_view_visible(true, false, "PAINT"));
        assert!(!show_uv_local_view_visible(true, false, "VIEW"));
        assert!(!show_uv_local_view_visible(false, true, "PAINT"));
    }
}
