//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_mask_common.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_mask_common.py";
pub const ORIGINAL_LINES: u32 = 494;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy mask objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Menu, UIList", "bpy.app.translations: contexts as i18n_contexts", "bl_ui: anim"];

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
        name: "MASK_UL_layers", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.prop", "layout.row", "row.prop", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "", args: "(mask, 'name', text='', emboss=False, icon_value=icon)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "hide", text: "", icon: "", args: "(mask, 'hide', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "hide_select", text: "", icon: "", args: "(mask, 'hide_select', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "hide_render", text: "", icon: "", args: "(mask, 'hide_render', text='', emboss=False)" },
            ],
            checks: &[], assignments: &[("mask", "item"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_mask", bases: &[],
        bl_idname: "", bl_label: "Mask Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Mask Settings"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "", icon: "", args: "(mask, 'frame_start')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_end", text: "", icon: "", args: "(mask, 'frame_end')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("sc", "context.space_data"), ("mask", "sc.mask"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_layers", bases: &[],
        bl_idname: "", bl_label: "Mask Layers",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Mask Layers")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.template_list", "row.column", "sub.operator", "sub.operator", "sub.separator", "sub.operator", "sub.operator", "layout.row", "row.prop", "row.prop", "layout.prop", "layout.prop", "layout.column", "col.prop", "col.column", "sub.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'MASK_UL_layers'", text: "", icon: "", args: "('MASK_UL_layers', '', mask, 'layers', mask, 'active_layer_index', rows=rows)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "mask.layer_new", text: "", icon: "ADD", args: "('mask.layer_new', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "mask.layer_remove", text: "", icon: "REMOVE", args: "('mask.layer_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('mask.layer_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "mask.layer_move", text: "", icon: "TRIA_UP", args: "('mask.layer_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('mask.layer_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "mask.layer_move", text: "", icon: "TRIA_DOWN", args: "('mask.layer_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "alpha", text: "", icon: "", args: "(active_layer, 'alpha')" },
                LayoutNode { kind: "prop", receiver: "row", target: "invert", text: "", icon: "IMAGE_ALPHA", args: "(active_layer, 'invert', text='', icon='IMAGE_ALPHA')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "blend", text: "", icon: "", args: "(active_layer, 'blend')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "falloff", text: "", icon: "", args: "(active_layer, 'falloff')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_solver", text: "", icon: "", args: "(active_layer, 'fill_solver')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_fill_overlap", text: "Overlap", icon: "", args: "(active_layer, 'use_fill_overlap', text='Overlap')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill_holes", text: "Holes", icon: "", args: "(active_layer, 'use_fill_holes', text='Holes')" },
            ],
            checks: &[("active_layer.fill_solver", "NotEq 'SWEEP_LINE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("sc", "context.space_data"), ("mask", "sc.mask"), ("active_layer", "mask.layers.active"), ("rows", "4 if active_layer else 1"), ("row", "layout.row()"), ("sub", "row.column(align=True)"), ("sub.operator('mask.layer_move', icon='TRIA_UP', text='').direction", "'UP'"), ("sub.operator('mask.layer_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("row", "layout.row(align=True)"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "False"), ("sub", "col")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
    ClassDef {
        name: "MASK_PT_spline", bases: &[],
        bl_idname: "", bl_label: "Active Spline",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Active Spline")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("sc.mode", "Eq 'MASK'")], assignments: &[("sc", "context.space_data"), ("mask", "sc.mask")],
            returns: &["mask.layers.active and mask.layers.active.splines.active", "False"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset_mode", text: "", icon: "", args: "(spline, 'offset_mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "weight_interpolation", text: "Interpolation", icon: "", args: "(spline, 'weight_interpolation', text='Interpolation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_cyclic", text: "", icon: "", args: "(spline, 'use_cyclic')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill", text: "", icon: "", args: "(spline, 'use_fill')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_self_intersection_check", text: "", icon: "", args: "(spline, 'use_self_intersection_check')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("sc", "context.space_data"), ("mask", "sc.mask"), ("spline", "mask.layers.active.splines.active"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_point", bases: &[],
        bl_idname: "", bl_label: "Active Point",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Active Point")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("sc.mode", "Eq 'MASK'")], assignments: &[("sc", "context.space_data"), ("mask", "sc.mask"), ("mask_layer_active", "mask.layers.active")],
            returns: &["mask_layer_active and mask_layer_active.splines.active_point", "False"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "col.prop", "col.row", "row.prop", "col.prop_search", "col.prop_search", "col.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Parent:", icon: "", args: "(text='Parent:')" },
                LayoutNode { kind: "prop", receiver: "col", target: "id", text: "", icon: "", args: "(parent, 'id', text='')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "type", text: "", icon: "", args: "(parent, 'type', expand=True)" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "parent", text: "Object", icon: "OBJECT_DATA", args: "(parent, 'parent', tracking, 'objects', icon='OBJECT_DATA', text='Object')" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "sub_parent", text: "Track", icon: "ANIM_DATA", args: "(parent, 'sub_parent', ob, tracks_list, icon='ANIM_DATA', text='Track', text_ctxt=i18n_contexts.id_movieclip)" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "sub_parent", text: "Track", icon: "ANIM_DATA", args: "(parent, 'sub_parent', tracking, tracks_list, icon='ANIM_DATA', text='Track', text_ctxt=i18n_contexts.id_movieclip)" },
            ],
            checks: &[("parent.id_type", "Eq 'MOVIECLIP'"), ("parent.type", "Eq 'POINT_TRACK'"), ("parent.parent", "In tracking.objects")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("sc", "context.space_data"), ("mask", "sc.mask"), ("point", "mask.layers.active.splines.active_point"), ("parent", "point.parent"), ("col", "layout.column()"), ("clip", "parent.id"), ("tracking", "clip.tracking"), ("row", "col.row()"), ("tracks_list", "'tracks' if parent.type == 'POINT_TRACK' else 'plane_tracks'"), ("ob", "tracking.objects[parent.parent]")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
    ClassDef {
        name: "MASK_PT_animation", bases: &[],
        bl_idname: "", bl_label: "Animation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Animation"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "anim.draw_action_and_slot_selector_for_id"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("sc", "context.space_data"), ("mask", "sc.mask"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_display", bases: &[],
        bl_idname: "", bl_label: "Mask Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Mask Display")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "row.row", "sub.prop", "layout.row", "row.prop", "row.row", "sub.prop", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_mask_spline", text: "Spline", icon: "", args: "(space_data, 'show_mask_spline', text='Spline')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "space_data.show_mask_spline", text: "", icon: "", args: "space_data.show_mask_spline" },
                LayoutNode { kind: "prop", receiver: "sub", target: "mask_display_type", text: "", icon: "", args: "(space_data, 'mask_display_type', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_mask_overlay", text: "Overlay", icon: "", args: "(space_data, 'show_mask_overlay', text='Overlay')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "space_data.show_mask_overlay", text: "", icon: "", args: "space_data.show_mask_overlay" },
                LayoutNode { kind: "prop", receiver: "sub", target: "mask_overlay_mode", text: "", icon: "", args: "(space_data, 'mask_overlay_mode', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "row", target: "space_data.show_mask_overlay and space_data.mask_overlay_mode == 'COMBINED'", text: "", icon: "", args: "space_data.show_mask_overlay and space_data.mask_overlay_mode == 'COMBINED'" },
                LayoutNode { kind: "prop", receiver: "row", target: "blend_factor", text: "Blending Factor", icon: "", args: "(space_data, 'blend_factor', text='Blending Factor')" },
            ],
            checks: &[("space_data.mask_overlay_mode", "Eq 'COMBINED'")], assignments: &[("layout", "self.layout"), ("space_data", "context.space_data"), ("row", "layout.row(align=True)"), ("sub", "row.row()"), ("sub.active", "space_data.show_mask_spline"), ("row", "layout.row(align=True)"), ("sub", "row.row()"), ("sub.active", "space_data.show_mask_overlay"), ("row", "layout.row()"), ("row.active", "space_data.show_mask_overlay and space_data.mask_overlay_mode == 'COMBINED'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_transforms", bases: &[],
        bl_idname: "", bl_label: "Transforms",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "Mask",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Transforms"), ("bl_category", "Mask")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.column", "col.label", "col.operator", "col.operator", "col.operator", "col.operator"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Transform:", icon: "", args: "(text='Transform:')" },
                LayoutNode { kind: "operator", receiver: "col", target: "transform.translate", text: "", icon: "", args: "('transform.translate')" },
                LayoutNode { kind: "operator", receiver: "col", target: "transform.rotate", text: "", icon: "", args: "('transform.rotate')" },
                LayoutNode { kind: "operator", receiver: "col", target: "transform.resize", text: "Scale", icon: "", args: "('transform.resize', text='Scale')" },
                LayoutNode { kind: "set:mode", receiver: "col.operator('transform.transform', text='Scale Feather')", target: "'MASK_SHRINKFATTEN'", text: "", icon: "", args: "'MASK_SHRINKFATTEN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "transform.transform", text: "Scale Feather", icon: "", args: "('transform.transform', text='Scale Feather')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("col", "layout.column(align=True)"), ("col.operator('transform.transform', text='Scale Feather').mode", "'MASK_SHRINKFATTEN'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_PT_tools", bases: &[],
        bl_idname: "", bl_label: "Mask Tools",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "Mask",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Mask Tools"), ("bl_category", "Mask")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space_data.mode", "Eq 'MASK'")], assignments: &[("space_data", "context.space_data")],
            returns: &["space_data.mask and space_data.mode == 'MASK'"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.column", "col.label", "col.operator", "col.operator", "col.operator", "col.operator", "col.operator", "layout.column", "col.label", "col.row", "row.operator", "row.operator", "layout.column", "col.label", "col.row", "row.operator", "row.operator", "col.operator", "col.operator"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Spline:", icon: "", args: "(text='Spline:')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.delete", text: "", icon: "", args: "('mask.delete')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.cyclic_toggle", text: "", icon: "", args: "('mask.cyclic_toggle')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.switch_direction", text: "", icon: "", args: "('mask.switch_direction')" },
                LayoutNode { kind: "set:type", receiver: "col.operator('mask.handle_type_set')", target: "'VECTOR'", text: "", icon: "", args: "'VECTOR'" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.handle_type_set", text: "", icon: "", args: "('mask.handle_type_set')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.feather_weight_clear", text: "", icon: "", args: "('mask.feather_weight_clear')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Parenting:", icon: "", args: "(text='Parenting:')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "mask.parent_set", text: "Parent", icon: "", args: "('mask.parent_set', text='Parent')" },
                LayoutNode { kind: "operator", receiver: "row", target: "mask.parent_clear", text: "Clear", icon: "", args: "('mask.parent_clear', text='Clear')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Animation:", icon: "", args: "(text='Animation:')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "mask.shape_key_insert", text: "Insert Key", icon: "", args: "('mask.shape_key_insert', text='Insert Key')" },
                LayoutNode { kind: "operator", receiver: "row", target: "mask.shape_key_clear", text: "Clear Key", icon: "", args: "('mask.shape_key_clear', text='Clear Key')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.shape_key_feather_reset", text: "Reset Feather Animation", icon: "", args: "('mask.shape_key_feather_reset', text='Reset Feather Animation')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mask.shape_key_rekey", text: "Re-Key Shape Points", icon: "", args: "('mask.shape_key_rekey', text='Re-Key Shape Points')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("col", "layout.column(align=True)"), ("col.operator('mask.handle_type_set').type", "'VECTOR'"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_mask", bases: &["Menu"],
        bl_idname: "", bl_label: "Mask",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Mask")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.menu", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.menu", "layout.separator", "layout.menu", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_transform", text: "", icon: "", args: "('MASK_MT_transform')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.feather_weight_clear", text: "", icon: "", args: "('mask.feather_weight_clear')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.handle_type_set", text: "", icon: "", args: "('mask.handle_type_set')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.cyclic_toggle", text: "", icon: "", args: "('mask.cyclic_toggle')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.switch_direction", text: "", icon: "", args: "('mask.switch_direction')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.normals_make_consistent", text: "", icon: "", args: "('mask.normals_make_consistent')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.copy_splines", text: "", icon: "COPYDOWN", args: "('mask.copy_splines', icon='COPYDOWN')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.paste_splines", text: "", icon: "PASTEDOWN", args: "('mask.paste_splines', icon='PASTEDOWN')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.parent_clear", text: "", icon: "", args: "('mask.parent_clear')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.parent_set", text: "", icon: "", args: "('mask.parent_set')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_animation", text: "", icon: "", args: "('MASK_MT_animation')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "layout", target: "MASK_MT_visibility", text: "", icon: "", args: "('MASK_MT_visibility')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.delete", text: "", icon: "X", args: "('mask.delete', icon='X')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_add", bases: &["Menu"],
        bl_idname: "MASK_MT_add", bl_label: "Add",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "MASK_MT_add"), ("bl_label", "Add"), ("bl_translation_context", "i18n_contexts.operator_default")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.primitive_circle_add", text: "Circle", icon: "MESH_CIRCLE", args: "('mask.primitive_circle_add', text='Circle', icon='MESH_CIRCLE')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.primitive_square_add", text: "Square", icon: "MESH_PLANE", args: "('mask.primitive_square_add', text='Square', icon='MESH_PLANE')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_move_to_layer", bases: &["Menu"],
        bl_idname: "", bl_label: "Move to Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Move to Layer")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                LayoutNode { kind: "set:add_new_layer", receiver: "layout.operator('mask.move_to_layer', text='New Layer', icon='ADD')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.move_to_layer", text: "New Layer", icon: "ADD", args: "('mask.move_to_layer', text='New Layer', icon='ADD')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:target_layer_name", receiver: "layout.operator('mask.move_to_layer', text=layer.name, icon=icon)", target: "layer.name", text: "", icon: "", args: "layer.name" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.move_to_layer", text: "layer.name", icon: "icon", args: "('mask.move_to_layer', text=layer.name, icon=icon)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("mask", "context.space_data.mask"), ("layout.operator('mask.move_to_layer', text='New Layer', icon='ADD').add_new_layer", "True"), ("icon", "'NONE'"), ("layout.operator('mask.move_to_layer', text=layer.name, icon=icon).target_layer_name", "layer.name")],
            returns: &[""], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "MASK_MT_visibility", bases: &["Menu"],
        bl_idname: "", bl_label: "Show/Hide",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Show/Hide")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.hide_view_clear", text: "Reveal Hidden", icon: "", args: "('mask.hide_view_clear', text='Reveal Hidden')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:unselected", receiver: "layout.operator('mask.hide_view_set', text='Hide Selected')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.hide_view_set", text: "Hide Selected", icon: "", args: "('mask.hide_view_set', text='Hide Selected')" },
                LayoutNode { kind: "set:unselected", receiver: "layout.operator('mask.hide_view_set', text='Hide Unselected')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.hide_view_set", text: "Hide Unselected", icon: "", args: "('mask.hide_view_set', text='Hide Unselected')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('mask.hide_view_set', text='Hide Selected').unselected", "False"), ("layout.operator('mask.hide_view_set', text='Hide Unselected').unselected", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_transform", bases: &["Menu"],
        bl_idname: "", bl_label: "Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.translate", text: "", icon: "", args: "('transform.translate')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.rotate", text: "", icon: "", args: "('transform.rotate')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.resize", text: "", icon: "", args: "('transform.resize')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.tosphere", text: "", icon: "", args: "('transform.tosphere')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.shear", text: "", icon: "", args: "('transform.shear')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.push_pull", text: "", icon: "", args: "('transform.push_pull')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:mode", receiver: "layout.operator('transform.transform', text='Scale Feather')", target: "'MASK_SHRINKFATTEN'", text: "", icon: "", args: "'MASK_SHRINKFATTEN'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "transform.transform", text: "Scale Feather", icon: "", args: "('transform.transform', text='Scale Feather')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('transform.transform', text='Scale Feather').mode", "'MASK_SHRINKFATTEN'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_animation", bases: &["Menu"],
        bl_idname: "", bl_label: "Animation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Animation")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_clear", text: "", icon: "", args: "('mask.shape_key_clear')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_insert", text: "", icon: "", args: "('mask.shape_key_insert')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_feather_reset", text: "", icon: "", args: "('mask.shape_key_feather_reset')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_rekey", text: "", icon: "", args: "('mask.shape_key_rekey')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MASK_MT_select", bases: &["Menu"],
        bl_idname: "", bl_label: "Select",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Select")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator_menu_enum", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:action", receiver: "layout.operator('mask.select_all', text='All')", target: "'SELECT'", text: "", icon: "", args: "'SELECT'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_all", text: "All", icon: "", args: "('mask.select_all', text='All')" },
                LayoutNode { kind: "set:action", receiver: "layout.operator('mask.select_all', text='None')", target: "'DESELECT'", text: "", icon: "", args: "'DESELECT'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_all", text: "None", icon: "", args: "('mask.select_all', text='None')" },
                LayoutNode { kind: "set:action", receiver: "layout.operator('mask.select_all', text='Invert')", target: "'INVERT'", text: "", icon: "", args: "'INVERT'" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_all", text: "Invert", icon: "", args: "('mask.select_all', text='Invert')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_box", text: "", icon: "", args: "('mask.select_box')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_circle", text: "", icon: "", args: "('mask.select_circle')" },
                LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "mask.select_lasso", text: "", icon: "", args: "('mask.select_lasso', 'mode')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_more", text: "", icon: "", args: "('mask.select_more')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_less", text: "", icon: "", args: "('mask.select_less')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "mask.select_linked", text: "Select Linked", icon: "", args: "('mask.select_linked', text='Select Linked')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('mask.select_all', text='All').action", "'SELECT'"), ("layout.operator('mask.select_all', text='None').action", "'DESELECT'"), ("layout.operator('mask.select_all', text='Invert').action", "'INVERT'")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_mask_context_menu", args: &["layout", "_context"], decorators: &[],
        calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.copy_splines", text: "", icon: "COPYDOWN", args: "('mask.copy_splines', icon='COPYDOWN')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.paste_splines", text: "", icon: "PASTEDOWN", args: "('mask.paste_splines', icon='PASTEDOWN')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "mask.handle_type_set", text: "", icon: "", args: "('mask.handle_type_set', 'type')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.switch_direction", text: "", icon: "", args: "('mask.switch_direction')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.cyclic_toggle", text: "", icon: "", args: "('mask.cyclic_toggle')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_rekey", text: "Re-Key Shape Points", icon: "", args: "('mask.shape_key_rekey', text='Re-Key Shape Points')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.feather_weight_clear", text: "", icon: "", args: "('mask.feather_weight_clear')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.shape_key_feather_reset", text: "Reset Feather Animation", icon: "", args: "('mask.shape_key_feather_reset', text='Reset Feather Animation')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.parent_set", text: "", icon: "", args: "('mask.parent_set')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.parent_clear", text: "", icon: "", args: "('mask.parent_clear')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "mask.delete", text: "", icon: "X", args: "('mask.delete', icon='X')" },
        ],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["MASK_UL_layers", "MASK_MT_mask", "MASK_MT_add", "MASK_MT_move_to_layer", "MASK_MT_visibility", "MASK_MT_transform", "MASK_MT_animation", "MASK_MT_select", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(MASK_UL_layers, MASK_MT_mask, MASK_MT_add, MASK_MT_move_to_layer, MASK_MT_visibility, MASK_MT_transform, MASK_MT_animation, MASK_MT_select)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 16); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MASK_UL_layers"); assert!(class_by_name("MASK_UL_layers").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_mask_common.py"); assert_eq!(ORIGINAL_LINES, 494); }
}
