//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_grease_pencil_common.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_grease_pencil_common.py";
pub const ORIGINAL_LINES: u32 = 694;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy grease-pencil/annotation objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, UIList, GreasePencil, GreasePencilLayerGroup, GreasePencilLayer, GreasePencilTreeNode, UILayout", "bpy.app.translations: contexts as i18n_contexts, pgettext_iface as iface_"];

/// One node of a draw/layout tree, in source order. `args` is the full
/// argument list of the layout call, so nothing is truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its literal keyword arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static [(&'static str, &'static str)],
}

/// A method/function: signature, call sequence, layout tree, poll-style
/// comparisons, assignments and the control-flow constructs it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
}

/// Registration record for one declared class.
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
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| !c.bl_idname.is_empty() && c.bl_idname == idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            for node in method.layout {
                if node.kind == "operator" && !node.target.is_empty() {
                    out.push(node.target);
                }
            }
        }
    }
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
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


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "AnnotationDrawingToolsPanel", bases: &[],
        bl_idname: "", bl_label: "Annotation",
        bl_space_type: "", bl_region_type: "TOOLS",
        bl_context: "", bl_category: "Annotation",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Annotation"), ("bl_category", "Annotation"), ("bl_region_type", "TOOLS")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "col.row", "row.operator", "row.operator", "col.row", "row.operator", "row.operator", "col.separator", "col.label", "col.row", "row.prop_enum", "row.prop_enum"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Draw:", icon: "", args: "(text='Draw:')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:mode", receiver: "row.operator('gpencil.annotate', icon='GREASEPENCIL', text='Draw')", target: "'DRAW'", text: "", icon: "", args: "'DRAW'" },
                LayoutNode { kind: "operator", receiver: "row", target: "gpencil.annotate", text: "Draw", icon: "GREASEPENCIL", args: "('gpencil.annotate', icon='GREASEPENCIL', text='Draw')" },
                LayoutNode { kind: "set:mode", receiver: "row.operator('gpencil.annotate', icon='FORCE_CURVE', text='Erase')", target: "'ERASER'", text: "", icon: "", args: "'ERASER'" },
                LayoutNode { kind: "operator", receiver: "row", target: "gpencil.annotate", text: "Erase", icon: "FORCE_CURVE", args: "('gpencil.annotate', icon='FORCE_CURVE', text='Erase')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:mode", receiver: "row.operator('gpencil.annotate', icon='LINE_DATA', text='Line')", target: "'DRAW_STRAIGHT'", text: "", icon: "", args: "'DRAW_STRAIGHT'" },
                LayoutNode { kind: "operator", receiver: "row", target: "gpencil.annotate", text: "Line", icon: "LINE_DATA", args: "('gpencil.annotate', icon='LINE_DATA', text='Line')" },
                LayoutNode { kind: "set:mode", receiver: "row.operator('gpencil.annotate', icon='MESH_DATA', text='Poly')", target: "'DRAW_POLY'", text: "", icon: "", args: "'DRAW_POLY'" },
                LayoutNode { kind: "operator", receiver: "row", target: "gpencil.annotate", text: "Poly", icon: "MESH_DATA", args: "('gpencil.annotate', icon='MESH_DATA', text='Poly')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Stroke Placement:", icon: "", args: "(text='Stroke Placement:')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop_enum", receiver: "row", target: "annotation_stroke_placement_view2d", text: "", icon: "", args: "(tool_settings, 'annotation_stroke_placement_view2d', 'VIEW')" },
                LayoutNode { kind: "prop_enum", receiver: "row", target: "annotation_stroke_placement_view2d", text: "Image", icon: "", args: "(tool_settings, 'annotation_stroke_placement_view2d', 'IMAGE', text='Image')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("tool_settings", "context.tool_settings"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)"), ("row.operator('gpencil.annotate', icon='GREASEPENCIL', text='Draw').mode", "'DRAW'"), ("row.operator('gpencil.annotate', icon='FORCE_CURVE', text='Erase').mode", "'ERASER'"), ("row", "col.row(align=True)"), ("row.operator('gpencil.annotate', icon='LINE_DATA', text='Line').mode", "'DRAW_STRAIGHT'"), ("row.operator('gpencil.annotate', icon='MESH_DATA', text='Poly').mode", "'DRAW_POLY'"), ("row", "col.row(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencilSculptAdvancedPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Affect', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_edit_position", text: "Position", icon: "", args: "(gp_settings, 'use_edit_position', text='Position')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_edit_strength", text: "Strength", icon: "", args: "(gp_settings, 'use_edit_strength', text='Strength', text_ctxt=i18n_contexts.id_gpencil)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_edit_thickness", text: "Thickness", icon: "", args: "(gp_settings, 'use_edit_thickness', text='Thickness')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_edit_uv", text: "UV", icon: "", args: "(gp_settings, 'use_edit_uv', text='UV')" },
            ],
            checks: &[("tool", "In {'SMOOTH', 'RANDOMIZE'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("tool_settings", "context.scene.tool_settings"), ("brush", "tool_settings.gpencil_sculpt_paint.brush"), ("tool", "brush.gpencil_sculpt_brush_type"), ("gp_settings", "brush.gpencil_settings"), ("col", "layout.column(heading='Affect', align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "GreasePencilDisplayPanel", bases: &[],
        bl_idname: "", bl_label: "Brush Tip",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Brush Tip"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'SCULPT_GREASE_PENCIL'"), ("context.mode", "Eq 'WEIGHT_GREASE_PENCIL'"), ("ob.type", "Eq 'GREASEPENCIL'")], assignments: &[("ob", "context.active_object"), ("brush", "context.tool_settings.gpencil_sculpt_paint.brush"), ("brush", "context.tool_settings.gpencil_weight_paint.brush"), ("brush", "context.tool_settings.gpencil_paint.brush")],
            returns: &["True", "False"], control_flow: &["if"] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "show_brush", text: "", icon: "", args: "(settings, 'show_brush', text='')" },
            ],
            checks: &[("context.mode", "Eq 'PAINT_GREASE_PENCIL'"), ("context.mode", "Eq 'SCULPT_GREASE_PENCIL'"), ("context.mode", "Eq 'WEIGHT_GREASE_PENCIL'"), ("context.mode", "Eq 'VERTEX_GREASE_PENCIL'")], assignments: &[("tool_settings", "context.tool_settings"), ("settings", "tool_settings.gpencil_paint"), ("settings", "tool_settings.gpencil_sculpt_paint"), ("settings", "tool_settings.gpencil_weight_paint"), ("settings", "tool_settings.gpencil_vertex_paint"), ("brush", "settings.brush")],
            returns: &[""], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.row", "row.prop", "layout.row", "row.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_brush", text: "Display Cursor", icon: "", args: "(settings, 'show_brush', text='Display Cursor')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_brush", text: "Display Cursor", icon: "", args: "(settings, 'show_brush', text='Display Cursor')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "row", target: "settings.show_brush", text: "", icon: "", args: "settings.show_brush" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_lasso", text: "Show Fill Color While Drawing", icon: "", args: "(gp_settings, 'show_lasso', text='Show Fill Color While Drawing')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "settings.show_brush", text: "", icon: "", args: "settings.show_brush" },
                LayoutNode { kind: "prop", receiver: "col", target: "cursor_color_add", text: "Cursor Color", icon: "", args: "(brush, 'cursor_color_add', text='Cursor Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "cursor_color_subtract", text: "Inverse Color", icon: "", args: "(brush, 'cursor_color_subtract', text='Inverse Color')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "settings.show_brush", text: "", icon: "", args: "settings.show_brush" },
                LayoutNode { kind: "prop", receiver: "col", target: "cursor_color_add", text: "Cursor Color", icon: "", args: "(brush, 'cursor_color_add', text='Cursor Color')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_brush", text: "Display Cursor", icon: "", args: "(settings, 'show_brush', text='Display Cursor')" },
            ],
            checks: &[("context.mode", "Eq 'PAINT_GREASE_PENCIL'"), ("context.mode", "Eq 'SCULPT_GREASE_PENCIL'"), ("context.mode", "Eq 'WEIGHT_GREASE_PENCIL'"), ("context.mode", "Eq 'VERTEX_GREASE_PENCIL'"), ("ob.mode", "NotIn {'PAINT_GREASE_PENCIL', 'VERTEX_GREASE_PENCIL'}"), ("ob.mode", "Eq 'PAINT_GREASE_PENCIL'"), ("brush.gpencil_brush_type", "Eq 'DRAW'"), ("ob.mode", "Eq 'SCULPT_GREASE_PENCIL'"), ("brush.gpencil_sculpt_brush_type", "In {'THICKNESS', 'STRENGTH', 'PINCH', 'TWIST'}"), ("ob.mode", "Eq 'WEIGHT_GREASE_PENCIL'"), ("ob.mode", "Eq 'VERTEX_GREASE_PENCIL'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("tool_settings", "context.tool_settings"), ("settings", "tool_settings.gpencil_paint"), ("settings", "tool_settings.gpencil_sculpt_paint"), ("settings", "tool_settings.gpencil_weight_paint"), ("settings", "tool_settings.gpencil_vertex_paint"), ("brush", "settings.brush"), ("gp_settings", "brush.gpencil_settings"), ("ob", "context.active_object"), ("row", "layout.row(align=True)"), ("row.use_property_split", "False"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("row.active", "settings.show_brush"), ("col", "layout.column(align=True)"), ("col.active", "settings.show_brush"), ("col", "layout.column(align=True)"), ("col.active", "settings.show_brush"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "GreasePencilBrushFalloff", bases: &[],
        bl_idname: "", bl_label: "Falloff",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Falloff"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.template_curve_mapping"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "curve_distance_falloff_preset", text: "", icon: "", args: "(brush, 'curve_distance_falloff_preset', expand=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "curve_distance_falloff_preset", text: "", icon: "", args: "(brush, 'curve_distance_falloff_preset', text='')" },
                LayoutNode { kind: "template_curve_mapping", receiver: "layout", target: "brush", text: "", icon: "", args: "(brush, 'curve_distance_falloff', brush=True, use_negative_slope=True, show_presets=True)" },
            ],
            checks: &[("context.mode", "Eq 'PAINT_GREASE_PENCIL'"), ("context.mode", "Eq 'SCULPT_GREASE_PENCIL'"), ("context.mode", "Eq 'WEIGHT_GREASE_PENCIL'"), ("context.mode", "Eq 'VERTEX_GREASE_PENCIL'"), ("context.region.type", "Eq 'TOOL_HEADER'"), ("brush.curve_distance_falloff_preset", "Eq 'CUSTOM'")], assignments: &[("layout", "self.layout"), ("tool_settings", "context.tool_settings"), ("settings", "None"), ("settings", "tool_settings.gpencil_paint"), ("settings", "tool_settings.gpencil_sculpt_paint"), ("settings", "tool_settings.gpencil_weight_paint"), ("settings", "tool_settings.gpencil_vertex_paint"), ("brush", "settings.brush"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_move_to_layer", bases: &["Menu"],
        bl_idname: "", bl_label: "Move to Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Move to Layer")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "layout.operator", "layout.separator", "reversed", "draw_node"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "set:menu_idname", receiver: "layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')", target: "'GREASE_PENCIL_MT_move_to_layer_SEARCH'", text: "", icon: "", args: "'GREASE_PENCIL_MT_move_to_layer_SEARCH'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "set:add_new_layer", receiver: "layout.operator('grease_pencil.move_to_layer', text='New Layer', icon='ADD')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.move_to_layer", text: "New Layer", icon: "ADD", args: "('grease_pencil.move_to_layer', text='New Layer', icon='ADD')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("layout.operator_context", "Eq 'EXEC_REGION_WIN'")], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'GREASE_PENCIL_MT_move_to_layer_SEARCH'"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("grease_pencil", "context.active_object.data"), ("layout.operator('grease_pencil.move_to_layer', text='New Layer', icon='ADD').add_new_layer", "True")],
            returns: &[""], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_layer_group", bases: &["Menu"],
        bl_idname: "", bl_label: "Layer Group",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Layer Group")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "getattr", "isinstance", "reversed", "draw_node"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.move_to_layer", text: "New Layer", icon: "ADD", args: "('grease_pencil.move_to_layer', text='New Layer', icon='ADD')" },
                LayoutNode { kind: "set:add_new_layer", receiver: "op", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:target_group_name", receiver: "op", target: "target_group.name", text: "", icon: "", args: "target_group.name" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("op", "layout.operator('grease_pencil.move_to_layer', text='New Layer', icon='ADD')"), ("op.add_new_layer", "True"), ("target_group", "getattr(context, 'active_gpencil_layer_group', None)"), ("op.target_group_name", "target_group.name"), ("grease_pencil", "context.active_object.data")],
            returns: &[""], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_move_to_layer_SEARCH", bases: &["Menu"],
        bl_idname: "", bl_label: "Move to Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Move to Layer")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["reversed", "draw_node_for_search"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("grease_pencil", "context.active_object.data")],
            returns: &[], control_flow: &["for"] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_layer_active", bases: &["Menu"],
        bl_idname: "", bl_label: "Change Active Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Change Active Layer")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "range", "len", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_add", text: "New Layer", icon: "ADD", args: "('grease_pencil.layer_add', text='New Layer', icon='ADD')" },
                LayoutNode { kind: "set:new_layer_name", receiver: "nlop", target: "'Layer'", text: "", icon: "", args: "'Layer'" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:layer", receiver: "layout.operator('grease_pencil.layer_active', text=layer.name, icon=icon)", target: "i", text: "", icon: "", args: "i" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_active", text: "layer.name", icon: "icon", args: "('grease_pencil.layer_active', text=layer.name, icon=icon)" },
            ],
            checks: &[("layer", "Eq obd.layers.active")], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("obd", "context.active_object.data"), ("nlop", "layout.operator('grease_pencil.layer_add', text='New Layer', icon='ADD')"), ("nlop.new_layer_name", "'Layer'"), ("layer", "obd.layers[i]"), ("icon", "'GREASEPENCIL'"), ("icon", "'NONE'"), ("layout.operator('grease_pencil.layer_active', text=layer.name, icon=icon).layer", "i")],
            returns: &[""], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "GPENCIL_UL_annotation_layer", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.split", "split.prop", "split.prop", "layout.row", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.2)" },
                LayoutNode { kind: "prop", receiver: "split", target: "color", text: "", icon: "", args: "(gpl, 'color', text='', emboss=True)" },
                LayoutNode { kind: "prop", receiver: "split", target: "info", text: "", icon: "", args: "(gpl, 'info', text='', emboss=False)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_in_front", text: "", icon: "'XRAY' if gpl.show_in_front else 'FACESEL'", args: "(gpl, 'show_in_front', text='', icon='XRAY' if gpl.show_in_front else 'FACESEL', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "annotation_hide", text: "", icon: "", args: "(gpl, 'annotation_hide', text='', emboss=False)" },
            ],
            checks: &[], assignments: &[("gpl", "item"), ("layout.active", "False"), ("split", "layout.split(factor=0.2)"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
    ClassDef {
        name: "AnnotationDataPanel", bases: &[],
        bl_idname: "", bl_label: "Annotations",
        bl_space_type: "", bl_region_type: "UI",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Annotations"), ("bl_region_type", "UI"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "show_annotation", text: "", icon: "", args: "(space, 'show_annotation', text='')" },
            ],
            checks: &[("space.type", "NotIn {'VIEW_3D', 'TOPBAR', 'SEQUENCE_EDITOR', 'IMAGE_EDITOR', 'NODE_EDITOR', 'PROPERTIES'}")], assignments: &[("space", "context.space_data")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "col.row", "row.prop", "layout.row", "row.label", "layout.row", "row.template_ID", "self.draw_layers"],
            layout: &[
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Data Source:", icon: "", args: "(text='Data Source:')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "annotation_source", text: "", icon: "", args: "(space, 'annotation_source', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "No annotation source", icon: "", args: "(text='No annotation source')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "gpd_owner", text: "", icon: "", args: "(gpd_owner, 'annotation', new='gpencil.annotation_add', unlink='gpencil.data_unlink')" },
            ],
            checks: &[("space.type", "Eq 'CLIP_EDITOR'"), ("context.annotation_data_owner", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_decorate", "False"), ("space", "context.space_data"), ("is_clip_editor", "space.type == 'CLIP_EDITOR'"), ("gpd_owner", "context.annotation_data_owner"), ("gpd", "context.annotation_data"), ("col", "layout.column()"), ("row", "col.row()"), ("row", "layout.row()"), ("row.active", "False"), ("row", "layout.row()")],
            returns: &[""], control_flow: &["if"] },
        MethodDef { name: "draw_layers", args: &["self", "context", "layout", "gpd"], decorators: &[],
            calls: &["layout.row", "row.column", "len", "col.template_list", "row.column", "col.column", "sub.operator", "sub.operator", "len", "col.separator", "col.column", "sub.operator", "sub.operator", "layout.prop", "layout.prop", "layout.prop", "layout.row", "iface_", "iface_", "iface_('Frame: {:d} ({:s})')().format", "iface_", "iface_", "row.prop", "row.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'GPENCIL_UL_annotation_layer'", text: "", icon: "", args: "('GPENCIL_UL_annotation_layer', '', gpd, 'layers', gpd.layers, 'active_index', rows=layer_rows, sort_reverse=True, sort_lock=True)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "gpencil.layer_annotation_add", text: "", icon: "ADD", args: "('gpencil.layer_annotation_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "gpencil.layer_annotation_remove", text: "", icon: "REMOVE", args: "('gpencil.layer_annotation_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:type", receiver: "sub.operator('gpencil.layer_annotation_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "gpencil.layer_annotation_move", text: "", icon: "TRIA_UP", args: "('gpencil.layer_annotation_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:type", receiver: "sub.operator('gpencil.layer_annotation_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "gpencil.layer_annotation_move", text: "", icon: "TRIA_DOWN", args: "('gpencil.layer_annotation_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "annotation_opacity", text: "Opacity", icon: "", args: "(gpl, 'annotation_opacity', text='Opacity', slider=True)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "thickness", text: "", icon: "", args: "(gpl, 'thickness')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "annotation_thickness", text: "Thickness", icon: "", args: "(tool_settings, 'annotation_thickness', text='Thickness')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "row", target: "not gpl.lock", text: "", icon: "", args: "not gpl.lock" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_frame", text: "lock_label", icon: "UNLOCKED", args: "(gpl, 'lock_frame', text=lock_label, icon='UNLOCKED', translate=False)" },
                LayoutNode { kind: "operator", receiver: "row", target: "gpencil.annotation_active_frame_delete", text: "", icon: "X", args: "('gpencil.annotation_active_frame_delete', text='', icon='X')" },
            ],
            checks: &[("len(gpd.layers)", "GtE 2"), ("len(gpd.layers)", "Gt 1")], assignments: &[("row", "layout.row()"), ("col", "row.column()"), ("layer_rows", "5"), ("layer_rows", "3"), ("col", "row.column()"), ("sub", "col.column(align=True)"), ("gpl", "context.active_annotation_layer"), ("sub", "col.column(align=True)"), ("sub.operator('gpencil.layer_annotation_move', icon='TRIA_UP', text='').type", "'UP'"), ("sub.operator('gpencil.layer_annotation_move', icon='TRIA_DOWN', text='').type", "'DOWN'"), ("tool_settings", "context.tool_settings"), ("row", "layout.row(align=True)"), ("row.active", "not gpl.lock"), ("lock_status", "iface_('Locked') if gpl.lock_frame else iface_('Unlocked')"), ("lock_label", "iface_('Frame: {:d} ({:s})').format(gpl.active_frame.frame_number, lock_status)"), ("lock_label", "iface_('Lock Frame')")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
    ClassDef {
        name: "AnnotationOnionSkin", bases: &[],
        bl_idname: "", bl_label: "Onion Skin",
        bl_space_type: "", bl_region_type: "UI",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Onion Skin"), ("bl_region_type", "UI"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("context.annotation_data_owner", "Is None"), ("type(context.annotation_data_owner)", "Is bpy.types.Object"), ("gpl", "Is None")], assignments: &[("gpl", "context.active_annotation_layer")],
            returns: &["False", "False", "False", "True"], control_flow: &["if"] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_annotation_onion_skinning", text: "", icon: "", args: "(gpl, 'use_annotation_onion_skinning', text='')" },
            ],
            checks: &[], assignments: &[("gpl", "context.active_annotation_layer")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.split", "split.column", "sub.row", "row.prop", "sub.prop", "split.column", "sub.row", "row.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "annotation_onion_use_custom_color", text: "", icon: "", args: "(gpl, 'annotation_onion_use_custom_color')" },
                LayoutNode { kind: "split", receiver: "col", target: "", text: "", icon: "", args: "(factor=0.5)" },
                LayoutNode { kind: "set:active", receiver: "split", target: "gpl.use_annotation_onion_skinning", text: "", icon: "", args: "gpl.use_annotation_onion_skinning" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "annotation_onion_before_color", text: "", icon: "", args: "(gpl, 'annotation_onion_before_color', text='')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "annotation_onion_before_range", text: "Before", icon: "", args: "(gpl, 'annotation_onion_before_range', text='Before')" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "annotation_onion_after_color", text: "", icon: "", args: "(gpl, 'annotation_onion_after_color', text='')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "annotation_onion_after_range", text: "After", icon: "", args: "(gpl, 'annotation_onion_after_range', text='After')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_decorate", "False"), ("gpl", "context.active_annotation_layer"), ("col", "layout.column()"), ("split", "col.split(factor=0.5)"), ("split.active", "gpl.use_annotation_onion_skinning"), ("sub", "split.column(align=True)"), ("row", "sub.row(align=True)"), ("sub", "split.column(align=True)"), ("row", "sub.row(align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "GreasePencilMaterialsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "len", "row.template_list", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "col.separator", "col.operator", "col.operator", "col.separator", "col.column", "sub.operator", "sub.operator", "layout.row", "row.template_ID", "row.prop", "layout.row", "row.operator", "row.operator", "row.operator", "len", "len", "layout.column", "col.prop", "col.prop", "row.template_ID"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'GPENCIL_UL_matslots'", text: "", icon: "", args: "('GPENCIL_UL_matslots', '', ob, 'material_slots', ob, 'active_material_index', rows=rows)" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_add", text: "", icon: "ADD", args: "('object.material_slot_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_remove", text: "", icon: "REMOVE", args: "('object.material_slot_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "GREASE_PENCIL_MT_material_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('GREASE_PENCIL_MT_material_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.material_slot_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_UP", args: "('object.material_slot_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.material_slot_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_DOWN", args: "('object.material_slot_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:affect_visibility", receiver: "sub.operator('grease_pencil.material_isolate', icon='RESTRICT_VIEW_ON', text='')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.material_isolate", text: "", icon: "RESTRICT_VIEW_ON", args: "('grease_pencil.material_isolate', icon='RESTRICT_VIEW_ON', text='')" },
                LayoutNode { kind: "set:affect_visibility", receiver: "sub.operator('grease_pencil.material_isolate', icon='LOCKED', text='')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.material_isolate", text: "", icon: "LOCKED", args: "('grease_pencil.material_isolate', icon='LOCKED', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "ob", text: "", icon: "", args: "(ob, 'active_material', new='material.new', live_icon=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "link", text: "", icon: "icon_link", args: "(slot, 'link', icon=icon_link, icon_only=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.stroke_material_set", text: "Assign", icon: "", args: "('grease_pencil.stroke_material_set', text='Assign')" },
                LayoutNode { kind: "set:deselect", receiver: "row.operator('grease_pencil.material_select', text='Select')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.material_select", text: "Select", icon: "", args: "('grease_pencil.material_select', text='Select')" },
                LayoutNode { kind: "set:deselect", receiver: "row.operator('grease_pencil.material_select', text='Deselect')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "row", target: "grease_pencil.material_select", text: "Deselect", icon: "", args: "('grease_pencil.material_select', text='Deselect')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "color", text: "Stroke Color", icon: "", args: "(gpcolor, 'color', text='Stroke Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_color", text: "Fill Color", icon: "", args: "(gpcolor, 'fill_color', text='Fill Color')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "space", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[("self.bl_space_type", "Eq 'PROPERTIES'"), ("self.bl_space_type", "Eq 'VIEW_3D'"), ("len(ob.material_slots)", "Gt 1"), ("brush", "IsNot None"), ("slot.link", "Eq 'DATA'"), ("ob.mode", "Eq 'EDIT'"), ("brush", "IsNot None"), ("gp_settings.use_material_pin", "Is False"), ("len(ob.material_slots)", "Gt 0"), ("ob.active_material_index", "GtE 0"), ("len(ob.material_slots)", "Gt 0"), ("ob.active_material_index", "GtE 0"), ("ma", "IsNot None"), ("ma.grease_pencil", "IsNot None"), ("gpcolor.stroke_style", "Eq 'SOLID'"), ("gpcolor.fill_style", "Eq 'SOLID'")], assignments: &[("layout", "self.layout"), ("show_full_ui", "self.bl_space_type == 'PROPERTIES'"), ("is_view3d", "self.bl_space_type == 'VIEW_3D'"), ("tool_settings", "context.scene.tool_settings"), ("gpencil_paint", "tool_settings.gpencil_paint"), ("brush", "gpencil_paint.brush if gpencil_paint else None"), ("ob", "context.object"), ("row", "layout.row()"), ("is_sortable", "len(ob.material_slots) > 1"), ("rows", "7"), ("gp_settings", "brush.gpencil_settings"), ("row.enabled", "False"), ("col", "row.column(align=True)"), ("col.operator('object.material_slot_move', icon='TRIA_UP', text='').direction", "'UP'"), ("col.operator('object.material_slot_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("sub", "col.column(align=True)"), ("sub.operator('grease_pencil.material_isolate', icon='RESTRICT_VIEW_ON', text='').affect_visibility", "True"), ("sub.operator('grease_pencil.material_isolate', icon='LOCKED', text='').affect_visibility", "False"), ("row", "layout.row()"), ("slot", "context.material_slot"), ("icon_link", "'MESH_DATA' if slot.link == 'DATA' else 'OBJECT_DATA'"), ("row", "layout.row(align=True)"), ("row.operator('grease_pencil.material_select', text='Select').deselect", "False"), ("row.operator('grease_pencil.material_select', text='Deselect').deselect", "True"), ("ma", "None"), ("gp_settings", "brush.gpencil_settings"), ("ma", "ob.material_slots[ob.active_material_index].material"), ("ma", "gp_settings.material"), ("ma", "ob.material_slots[ob.active_material_index].material"), ("gpcolor", "ma.grease_pencil"), ("col", "layout.column(align=True)"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
    ClassDef {
        name: "GreasePencilSimplifyPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "simplify_gpencil", text: "", icon: "", args: "(rd, 'simplify_gpencil', text='')" },
            ],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.use_simplify and rd.simplify_gpencil", text: "", icon: "", args: "rd.use_simplify and rd.simplify_gpencil" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_onplay", text: "", icon: "", args: "(rd, 'simplify_gpencil_onplay')" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_view_fill", text: "", icon: "", args: "(rd, 'simplify_gpencil_view_fill')" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_modifier", text: "", icon: "", args: "(rd, 'simplify_gpencil_modifier')" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_shader_fx", text: "", icon: "", args: "(rd, 'simplify_gpencil_shader_fx')" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_tint", text: "", icon: "", args: "(rd, 'simplify_gpencil_tint')" },
                LayoutNode { kind: "prop", receiver: "col", target: "simplify_gpencil_antialiasing", text: "", icon: "", args: "(rd, 'simplify_gpencil_antialiasing')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("layout.active", "rd.use_simplify and rd.simplify_gpencil"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_snap", bases: &["Menu"],
        bl_idname: "", bl_label: "Snap",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Snap")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.snap_to_grid", text: "Selection to Grid", icon: "", args: "('grease_pencil.snap_to_grid', text='Selection to Grid')" },
                LayoutNode { kind: "set:use_offset", receiver: "layout.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.snap_to_cursor", text: "Selection to Cursor", icon: "", args: "('grease_pencil.snap_to_cursor', text='Selection to Cursor')" },
                LayoutNode { kind: "set:use_offset", receiver: "layout.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.snap_to_cursor", text: "Selection to Cursor (Keep Offset)", icon: "", args: "('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.snap_cursor_to_selected", text: "Cursor to Selected", icon: "", args: "('grease_pencil.snap_cursor_to_selected', text='Cursor to Selected')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "view3d.snap_cursor_to_center", text: "Cursor to World Origin", icon: "", args: "('view3d.snap_cursor_to_center', text='Cursor to World Origin')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "view3d.snap_cursor_to_grid", text: "Cursor to Grid", icon: "", args: "('view3d.snap_cursor_to_grid', text='Cursor to Grid')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor').use_offset", "False"), ("layout.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)').use_offset", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_snap_pie", bases: &["Menu"],
        bl_idname: "", bl_label: "Snap",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Snap")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator", "pie.operator", "pie.separator", "pie.operator", "pie.separator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "pie", target: "view3d.snap_cursor_to_grid", text: "Cursor to Grid", icon: "CURSOR", args: "('view3d.snap_cursor_to_grid', text='Cursor to Grid', icon='CURSOR')" },
                LayoutNode { kind: "operator", receiver: "pie", target: "grease_pencil.snap_to_grid", text: "Selection to Grid", icon: "RESTRICT_SELECT_OFF", args: "('grease_pencil.snap_to_grid', text='Selection to Grid', icon='RESTRICT_SELECT_OFF')" },
                LayoutNode { kind: "operator", receiver: "pie", target: "grease_pencil.snap_cursor_to_selected", text: "Cursor to Selected", icon: "CURSOR", args: "('grease_pencil.snap_cursor_to_selected', text='Cursor to Selected', icon='CURSOR')" },
                LayoutNode { kind: "set:use_offset", receiver: "pie.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor', icon='RESTRICT_SELECT_OFF')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "pie", target: "grease_pencil.snap_to_cursor", text: "Selection to Cursor", icon: "RESTRICT_SELECT_OFF", args: "('grease_pencil.snap_to_cursor', text='Selection to Cursor', icon='RESTRICT_SELECT_OFF')" },
                LayoutNode { kind: "set:use_offset", receiver: "pie.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)', icon='RESTRICT_SELECT_OFF')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "pie", target: "grease_pencil.snap_to_cursor", text: "Selection to Cursor (Keep Offset)", icon: "RESTRICT_SELECT_OFF", args: "('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)', icon='RESTRICT_SELECT_OFF')" },
                LayoutNode { kind: "separator", receiver: "pie", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "pie", target: "view3d.snap_cursor_to_center", text: "Cursor to World Origin", icon: "CURSOR", args: "('view3d.snap_cursor_to_center', text='Cursor to World Origin', icon='CURSOR')" },
                LayoutNode { kind: "separator", receiver: "pie", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("pie", "layout.menu_pie()"), ("pie.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor', icon='RESTRICT_SELECT_OFF').use_offset", "False"), ("pie.operator('grease_pencil.snap_to_cursor', text='Selection to Cursor (Keep Offset)', icon='RESTRICT_SELECT_OFF').use_offset", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_draw_delete", bases: &["Menu"],
        bl_idname: "", bl_label: "Delete",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Delete")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "set:type", receiver: "layout.operator('grease_pencil.delete_frame', text='Delete Active Keyframe (Active Layer)')", target: "'ACTIVE_FRAME'", text: "", icon: "", args: "'ACTIVE_FRAME'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.delete_frame", text: "Delete Active Keyframe (Active Layer)", icon: "", args: "('grease_pencil.delete_frame', text='Delete Active Keyframe (Active Layer)')" },
                LayoutNode { kind: "set:type", receiver: "layout.operator('grease_pencil.delete_frame', text='Delete Active Keyframes (All Layers)')", target: "'ALL_FRAMES'", text: "", icon: "", args: "'ALL_FRAMES'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.delete_frame", text: "Delete Active Keyframes (All Layers)", icon: "", args: "('grease_pencil.delete_frame', text='Delete Active Keyframes (All Layers)')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("layout.operator('grease_pencil.delete_frame', text='Delete Active Keyframe (Active Layer)').type", "'ACTIVE_FRAME'"), ("layout.operator('grease_pencil.delete_frame', text='Delete Active Keyframes (All Layers)').type", "'ALL_FRAMES'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_stroke_simplify", bases: &["Menu"],
        bl_idname: "", bl_label: "Simplify Stroke",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Simplify Stroke")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator_enum"],
            layout: &[
                LayoutNode { kind: "operator_enum", receiver: "layout", target: "grease_pencil.stroke_simplify", text: "", icon: "", args: "('grease_pencil.stroke_simplify', 'mode')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_node", args: &["node", "layout", "grease_pencil"], decorators: &[],
        calls: &["isinstance", "layout.context_pointer_set", "layout.menu", "isinstance", "layout.operator"],
        layout: &[
            LayoutNode { kind: "context_pointer_set", receiver: "layout", target: "active_gpencil_layer_group", text: "", icon: "", args: "('active_gpencil_layer_group', node)" },
            LayoutNode { kind: "menu", receiver: "layout", target: "GREASE_PENCIL_MT_layer_group", text: "node.name", icon: "", args: "('GREASE_PENCIL_MT_layer_group', text=node.name)" },
            LayoutNode { kind: "set:target_layer_name", receiver: "layout.operator('grease_pencil.move_to_layer', text=node.name, icon=icon)", target: "node.name", text: "", icon: "", args: "node.name" },
            LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.move_to_layer", text: "node.name", icon: "icon", args: "('grease_pencil.move_to_layer', text=node.name, icon=icon)" },
        ],
        checks: &[("node", "Eq grease_pencil.layers.active")], assignments: &[("icon", "'GREASEPENCIL'"), ("icon", "'NONE'"), ("layout.operator('grease_pencil.move_to_layer', text=node.name, icon=icon).target_layer_name", "node.name")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "draw_node_for_search", args: &["node", "layout", "grease_pencil"], decorators: &[],
        calls: &["isinstance", "layout.operator", "iface_('Add New Layer to {:s}')().format", "iface_", "reversed", "draw_node_for_search", "isinstance", "layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.move_to_layer", text: "iface_('Add New Layer to {:s}').format(node.name)", icon: "ADD", args: "('grease_pencil.move_to_layer', text=iface_('Add New Layer to {:s}').format(node.name), icon='ADD', translate=False)" },
            LayoutNode { kind: "set:add_new_layer", receiver: "op", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "set:target_group_name", receiver: "op", target: "node.name", text: "", icon: "", args: "node.name" },
            LayoutNode { kind: "set:target_layer_name", receiver: "layout.operator('grease_pencil.move_to_layer', text=node.name, icon=icon)", target: "node.name", text: "", icon: "", args: "node.name" },
            LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.move_to_layer", text: "node.name", icon: "icon", args: "('grease_pencil.move_to_layer', text=node.name, icon=icon)" },
        ],
        checks: &[("node", "Eq grease_pencil.layers.active")], assignments: &[("op", "layout.operator('grease_pencil.move_to_layer', text=iface_('Add New Layer to {:s}').format(node.name), icon='ADD', translate=False)"), ("op.add_new_layer", "True"), ("op.target_group_name", "node.name"), ("icon", "'GREASEPENCIL'"), ("icon", "'NONE'"), ("layout.operator('grease_pencil.move_to_layer', text=node.name, icon=icon).target_layer_name", "node.name")],
        returns: &[], control_flow: &["for", "if"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["GPENCIL_UL_annotation_layer", "GREASE_PENCIL_MT_move_to_layer", "GREASE_PENCIL_MT_move_to_layer_SEARCH", "GREASE_PENCIL_MT_layer_group", "GREASE_PENCIL_MT_layer_active", "GREASE_PENCIL_MT_snap", "GREASE_PENCIL_MT_snap_pie", "GREASE_PENCIL_MT_draw_delete", "GREASE_PENCIL_MT_stroke_simplify", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(GPENCIL_UL_annotation_layer, GREASE_PENCIL_MT_move_to_layer, GREASE_PENCIL_MT_move_to_layer_SEARCH, GREASE_PENCIL_MT_layer_group, GREASE_PENCIL_MT_layer_active, GREASE_PENCIL_MT_snap, GREASE_PENCIL_MT_snap_pie, GREASE_PENCIL_MT_draw_delete, GREASE_PENCIL_MT_stroke_simplify)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 17); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AnnotationDrawingToolsPanel"); assert!(class_by_name("AnnotationDrawingToolsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_grease_pencil_common.py"); assert_eq!(ORIGINAL_LINES, 694); }
}
