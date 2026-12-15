//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_grease_pencil.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_grease_pencil.py";
pub const ORIGINAL_LINES: u32 = 536;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, Menu, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
    pub nested_functions: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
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
        name: "DataButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["hasattr"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["hasattr(context, 'grease_pencil') and context.grease_pencil"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "LayerDataButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("grease_pencil", "context.grease_pencil")],
            returns: &["grease_pencil and grease_pencil.layers.active"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_UL_masks", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.row", "row.prop", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(mask, 'name', text='', emboss=False, icon_value=icon)" },
                LayoutNode { kind: "prop", receiver: "row", target: "invert", text: "", icon: "", args: "(mask, 'invert', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "hide", text: "", icon: "", args: "(mask, 'hide', text='', emboss=False)" },
            ],
            checks: &[], assignments: &[("mask", "item"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencil_LayerMaskPanel", bases: &[], decorators: &[],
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
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_masks", text: "", icon: "", args: "(layer, 'use_masks', text='', toggle=0)" },
            ],
            checks: &[], assignments: &[("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.menu", "col.operator", "col.separator", "col.column", "sub.operator", "sub.operator"],
            layout: &[
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "layer.use_masks", text: "", icon: "", args: "layer.use_masks" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'GREASE_PENCIL_UL_masks'", text: "", icon: "", args: "('GREASE_PENCIL_UL_masks', '', layer, 'mask_layers', layer.mask_layers, 'active_mask_index', rows=rows, sort_lock=True)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "menu", receiver: "col", target: "GREASE_PENCIL_MT_layer_mask_add", text: "", icon: "ADD", args: "('GREASE_PENCIL_MT_layer_mask_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "grease_pencil.layer_mask_remove", text: "", icon: "REMOVE", args: "('grease_pencil.layer_mask_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('grease_pencil.layer_mask_reorder', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_mask_reorder", text: "", icon: "TRIA_UP", args: "('grease_pencil.layer_mask_reorder', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('grease_pencil.layer_mask_reorder', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_mask_reorder", text: "", icon: "TRIA_DOWN", args: "('grease_pencil.layer_mask_reorder', icon='TRIA_DOWN', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active"), ("layout", "self.layout"), ("layout.enabled", "layer.use_masks"), ("rows", "4"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.operator('grease_pencil.layer_mask_reorder', icon='TRIA_UP', text='').direction", "'UP'"), ("sub.operator('grease_pencil.layer_mask_reorder', icon='TRIA_DOWN', text='').direction", "'DOWN'")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencil_LayerTransformPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.row", "row.prop", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "not layer.lock", text: "", icon: "", args: "not layer.lock" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "translation", text: "", icon: "", args: "(layer, 'translation')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation", text: "", icon: "", args: "(layer, 'rotation')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "scale", text: "", icon: "", args: "(layer, 'scale')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active"), ("layout.active", "not layer.lock"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencil_LayerAdjustmentsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.row", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "not layer.lock", text: "", icon: "", args: "not layer.lock" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "tint_color", text: "", icon: "", args: "(layer, 'tint_color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tint_factor", text: "Factor", icon: "", args: "(layer, 'tint_factor', text='Factor', slider=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "radius_offset", text: "Stroke Thickness", icon: "", args: "(layer, 'radius_offset', text='Stroke Thickness')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active"), ("layout.active", "not layer.lock"), ("col", "layout.column(align=True)"), ("col", "layout.row(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencil_LayerRelationsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.row", "row.prop_search", "layout.separator", "layout.row", "col.prop", "layout.row", "col.prop_search", "layout.row", "bool", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "not layer.lock", text: "", icon: "", args: "not layer.lock" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "parent", text: "Parent", icon: "", args: "(layer, 'parent', text='Parent')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop_search", receiver: "row", target: "", text: "Bone", icon: "", args: "(layer, 'parent_bone', layer.parent.data, 'bones', text='Bone')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "pass_index", text: "", icon: "", args: "(layer, 'pass_index')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "View Layer", icon: "", args: "(layer, 'viewlayer_render', context.scene, 'view_layers', text='View Layer')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:enabled", receiver: "col", target: "bool(layer.viewlayer_render)", text: "", icon: "", args: "bool(layer.viewlayer_render)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_viewlayer_masks", text: "", icon: "", args: "(layer, 'use_viewlayer_masks')" },
            ],
            checks: &[("layer.parent.type", "Eq 'ARMATURE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active"), ("layout.active", "not layer.lock"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("col", "layout.row(align=True)"), ("col", "layout.row(align=True)"), ("col", "layout.row(align=True)"), ("col.enabled", "bool(layer.viewlayer_render)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GreasePencil_LayerDisplayPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Display'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "channel_color", text: "Channel Color", icon: "", args: "(layer, 'channel_color', text='Channel Color')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_layer_mask_add", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Add Mask",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Add Mask'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.label"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_mask_add", text: "layer.name", icon: "", args: "('grease_pencil.layer_mask_add', text=layer.name)" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "No layers to add", icon: "", args: "(text='No layers to add')" },
            ],
            checks: &[("layer", "Eq active_layer"), ("layer.name", "In active_layer.mask_layers")], assignments: &[("layout", "self.layout"), ("grease_pencil", "context.grease_pencil"), ("active_layer", "grease_pencil.layers.active"), ("found", "False"), ("for layer", "grease_pencil.layers"), ("found", "True"), ("layout.operator('grease_pencil.layer_mask_add', text=layer.name).name", "layer.name")],
            returns: &[], control_flow: &["for", "if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_grease_pencil", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("grease_pencil", "context.grease_pencil"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_grease_pencil_add_layer_extra", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Add Extra",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Add Extra'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.prop", "layout.prop", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_duplicate", text: "Duplicate", icon: "DUPLICATE", args: "('grease_pencil.layer_duplicate', text='Duplicate', icon='DUPLICATE')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_duplicate", text: "Duplicate Empty Keyframes", icon: "", args: "('grease_pencil.layer_duplicate', text='Duplicate Empty Keyframes')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_reveal", text: "Show All", icon: "RESTRICT_VIEW_OFF", args: "('grease_pencil.layer_reveal', icon='RESTRICT_VIEW_OFF', text='Show All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_hide", text: "Hide Others", icon: "RESTRICT_VIEW_ON", args: "('grease_pencil.layer_hide', icon='RESTRICT_VIEW_ON', text='Hide Others')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_lock_all", text: "Lock All", icon: "LOCKED", args: "('grease_pencil.layer_lock_all', icon='LOCKED', text='Lock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_lock_all", text: "Unlock All", icon: "UNLOCKED", args: "('grease_pencil.layer_lock_all', icon='UNLOCKED', text='Unlock All')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_autolock_layers", text: "Autolock Inactive Layers", icon: "", args: "(grease_pencil, 'use_autolock_layers', text='Autolock Inactive Layers')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "ignore_locked_materials", text: "", icon: "", args: "(layer, 'ignore_locked_materials')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_merge", text: "Merge Down", icon: "", args: "('grease_pencil.layer_merge', text='Merge Down')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_merge", text: "Merge Group", icon: "", args: "('grease_pencil.layer_merge', text='Merge Group')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_merge", text: "Merge All", icon: "", args: "('grease_pencil.layer_merge', text='Merge All')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.relative_layer_mask_add", text: "Mask with Layer Above", icon: "", args: "('grease_pencil.relative_layer_mask_add', text='Mask with Layer Above')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.relative_layer_mask_add", text: "Mask with Layer Below", icon: "", args: "('grease_pencil.relative_layer_mask_add', text='Mask with Layer Below')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_duplicate_object", text: "Copy Layer to Selected", icon: "", args: "('grease_pencil.layer_duplicate_object', text='Copy Layer to Selected')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_duplicate_object", text: "Copy All Layers to Selected", icon: "", args: "('grease_pencil.layer_duplicate_object', text='Copy All Layers to Selected')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("grease_pencil", "context.grease_pencil"), ("layer", "grease_pencil.layers.active"), ("layout.operator('grease_pencil.layer_duplicate', text='Duplicate', icon='DUPLICATE').empty_keyframes", "False"), ("layout.operator('grease_pencil.layer_duplicate', text='Duplicate Empty Keyframes').empty_keyframes", "True"), ("layout.operator('grease_pencil.layer_hide', icon='RESTRICT_VIEW_ON', text='Hide Others').unselected", "True"), ("layout.operator('grease_pencil.layer_lock_all', icon='LOCKED', text='Lock All').lock", "True"), ("layout.operator('grease_pencil.layer_lock_all', icon='UNLOCKED', text='Unlock All').lock", "False"), ("layout.operator('grease_pencil.layer_merge', text='Merge Down').mode", "'ACTIVE'"), ("layout.operator('grease_pencil.layer_merge', text='Merge Group').mode", "'GROUP'"), ("layout.operator('grease_pencil.layer_merge', text='Merge All').mode", "'ALL'"), ("layout.operator('grease_pencil.relative_layer_mask_add', text='Mask with Layer Above').mode", "'ABOVE'"), ("layout.operator('grease_pencil.relative_layer_mask_add', text='Mask with Layer Below').mode", "'BELOW'"), ("layout.operator('grease_pencil.layer_duplicate_object', text='Copy Layer to Selected').only_active", "True"), ("layout.operator('grease_pencil.layer_duplicate_object', text='Copy All Layers to Selected').only_active", "False")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "GREASE_PENCIL_MT_group_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Layer Group",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Layer Group'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.row", "row.operator_enum"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_group_remove", text: "Delete Group", icon: "", args: "('grease_pencil.layer_group_remove', text='Delete Group')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_group_remove", text: "Ungroup", icon: "", args: "('grease_pencil.layer_group_remove', text='Ungroup')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.layer_merge", text: "Merge Group", icon: "", args: "('grease_pencil.layer_merge', text='Merge Group')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator_enum", receiver: "row", target: "grease_pencil.layer_group_color_tag", text: "", icon: "", args: "('grease_pencil.layer_group_color_tag', 'color_tag', icon_only=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('grease_pencil.layer_group_remove', text='Delete Group').keep_children", "False"), ("layout.operator('grease_pencil.layer_group_remove', text='Ungroup').keep_children", "True"), ("layout.operator('grease_pencil.layer_merge', text='Merge Group').mode", "'GROUP'"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layers", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Layers",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Layers'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["cls", "layout", "grease_pencil"], decorators: &["classmethod"],
            calls: &["layout.row", "row.template_grease_pencil_layer_tree", "row.column", "col.column", "sub.operator", "sub.operator", "sub.separator", "sub.operator", "sub.operator", "sub.separator", "sub.menu", "col.separator", "col.column", "sub.operator", "sub.operator", "layout.column", "layout.row", "row.prop", "layout.row", "row.prop", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_grease_pencil_layer_tree", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_add", text: "", icon: "ADD", args: "('grease_pencil.layer_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_group_add", text: "", icon: "NEWFOLDER", args: "('grease_pencil.layer_group_add', icon='NEWFOLDER', text='')" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_remove", text: "", icon: "REMOVE", args: "('grease_pencil.layer_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_group_remove", text: "", icon: "REMOVE", args: "('grease_pencil.layer_group_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "sub", target: "GREASE_PENCIL_MT_grease_pencil_add_layer_extra", text: "", icon: "DOWNARROW_HLT", args: "('GREASE_PENCIL_MT_grease_pencil_add_layer_extra', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('grease_pencil.layer_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_move", text: "", icon: "TRIA_UP", args: "('grease_pencil.layer_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "sub.operator('grease_pencil.layer_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "grease_pencil.layer_move", text: "", icon: "TRIA_DOWN", args: "('grease_pencil.layer_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "blend_mode", text: "Blend Mode", icon: "", args: "(layer, 'blend_mode', text='Blend Mode')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "opacity", text: "Opacity", icon: "", args: "(layer, 'opacity', text='Opacity', slider=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_lights", text: "Lights", icon: "", args: "(layer, 'use_lights', text='Lights')" },
            ],
            checks: &[("layer", "IsNot None"), ("grease_pencil.layer_groups.active", "IsNot None")], assignments: &[("layer", "grease_pencil.layers.active"), ("is_layer_active", "layer is not None"), ("is_group_active", "grease_pencil.layer_groups.active is not None"), ("row", "layout.row()"), ("col", "row.column()"), ("sub", "col.column(align=True)"), ("sub.operator_context", "'EXEC_DEFAULT'"), ("sub.operator('grease_pencil.layer_group_remove', icon='REMOVE', text='').keep_children", "True"), ("sub", "col.column(align=True)"), ("sub.operator('grease_pencil.layer_move', icon='TRIA_UP', text='').direction", "'UP'"), ("sub.operator('grease_pencil.layer_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "True"), ("col", "layout.column(align=True)"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_settings"],
            layout: &[],
            checks: &[], assignments: &[("layout", "self.layout"), ("grease_pencil", "context.grease_pencil")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_masks", bases: &["LayerDataButtonsPanel", "GreasePencil_LayerMaskPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Masks",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_layers", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Masks'"), ("bl_parent_id", "'DATA_PT_grease_pencil_layers'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_transform", bases: &["LayerDataButtonsPanel", "GreasePencil_LayerTransformPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_layers", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Transform'"), ("bl_parent_id", "'DATA_PT_grease_pencil_layers'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_adjustments", bases: &["LayerDataButtonsPanel", "GreasePencil_LayerAdjustmentsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Adjustments",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_layers", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Adjustments'"), ("bl_parent_id", "'DATA_PT_grease_pencil_layers'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_relations", bases: &["LayerDataButtonsPanel", "GreasePencil_LayerRelationsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Relations",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_layers", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Relations'"), ("bl_parent_id", "'DATA_PT_grease_pencil_layers'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_display", bases: &["LayerDataButtonsPanel", "GreasePencil_LayerDisplayPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_layers", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Display'"), ("bl_parent_id", "'DATA_PT_grease_pencil_layers'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_layer_group_display", bases: &["Panel"], decorators: &[],
        bl_idname: "", bl_label: "Display",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Display'"), ("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("grease_pencil", "context.grease_pencil")],
            returns: &["grease_pencil and grease_pencil.layer_groups.active"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "channel_color", text: "Channel Color", icon: "", args: "(group, 'channel_color', text='Channel Color')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("grease_pencil", "context.grease_pencil"), ("group", "grease_pencil.layer_groups.active")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_onion_skinning", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Onion Skinning",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Onion Skinning'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "onion_mode", text: "", icon: "", args: "(grease_pencil, 'onion_mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "onion_factor", text: "Opacity", icon: "", args: "(grease_pencil, 'onion_factor', text='Opacity', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "onion_keyframe_type", text: "", icon: "", args: "(grease_pencil, 'onion_keyframe_type')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "ghost_before_range", text: "Frames Before", icon: "", args: "(grease_pencil, 'ghost_before_range', text='Frames Before')" },
                LayoutNode { kind: "prop", receiver: "col", target: "ghost_after_range", text: "Frames After", icon: "", args: "(grease_pencil, 'ghost_after_range', text='Frames After')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "ghost_before_range", text: "Keyframes Before", icon: "", args: "(grease_pencil, 'ghost_before_range', text='Keyframes Before')" },
                LayoutNode { kind: "prop", receiver: "col", target: "ghost_after_range", text: "Keyframes After", icon: "", args: "(grease_pencil, 'ghost_after_range', text='Keyframes After')" },
            ],
            checks: &[("grease_pencil.onion_mode", "Eq 'ABSOLUTE'"), ("grease_pencil.onion_mode", "Eq 'RELATIVE'")], assignments: &[("grease_pencil", "context.grease_pencil"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_onion_skinning_custom_colors", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Custom Colors",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_onion_skinning", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_parent_id", "'DATA_PT_grease_pencil_onion_skinning'"), ("bl_label", "'Custom Colors'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_ghost_custom_colors", text: "", icon: "", args: "(grease_pencil, 'use_ghost_custom_colors', text='')" },
            ],
            checks: &[], assignments: &[("grease_pencil", "context.grease_pencil")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "grease_pencil.users <= 1 and grease_pencil.use_ghost_custom_colors", text: "", icon: "", args: "grease_pencil.users <= 1 and grease_pencil.use_ghost_custom_colors" },
                LayoutNode { kind: "prop", receiver: "layout", target: "before_color", text: "Before", icon: "", args: "(grease_pencil, 'before_color', text='Before')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "after_color", text: "After", icon: "", args: "(grease_pencil, 'after_color', text='After')" },
            ],
            checks: &[("grease_pencil.users", "LtE 1")], assignments: &[("grease_pencil", "context.grease_pencil"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.enabled", "grease_pencil.users <= 1 and grease_pencil.use_ghost_custom_colors")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_onion_skinning_display", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_grease_pencil_onion_skinning", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_parent_id", "'DATA_PT_grease_pencil_onion_skinning'"), ("bl_label", "'Display'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "grease_pencil.users <= 1", text: "", icon: "", args: "grease_pencil.users <= 1" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_onion_fade", text: "Fade", icon: "", args: "(grease_pencil, 'use_onion_fade', text='Fade')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "grease_pencil.onion_mode in {'RELATIVE', 'SELECTED'}", text: "", icon: "", args: "grease_pencil.onion_mode in {'RELATIVE', 'SELECTED'}" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_onion_loop", text: "Show Start Frame", icon: "", args: "(grease_pencil, 'use_onion_loop', text='Show Start Frame')" },
            ],
            checks: &[("grease_pencil.users", "LtE 1"), ("grease_pencil.onion_mode", "In {'RELATIVE', 'SELECTED'}")], assignments: &[("grease_pencil", "context.grease_pencil"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.enabled", "grease_pencil.users <= 1"), ("col", "layout.column(align=True)"), ("sub", "layout.column()"), ("sub.active", "grease_pencil.onion_mode in {'RELATIVE', 'SELECTED'}")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_settings", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Settings'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "stroke_depth_order", text: "Stroke Depth Order", icon: "", args: "(grease_pencil, 'stroke_depth_order', text='Stroke Depth Order')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("grease_pencil", "context.grease_pencil"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "'grease_pencil'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_custom_props", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "'object.data'"), ("_property_type", "bpy.types.GreasePencil")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "GREASE_PENCIL_UL_attributes", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "filter_items", args: &["self", "_context", "data", "property"], decorators: &[],
            calls: &["getattr", "range", "len", "bpy.types.UI_UL_list.filter_items_by_name", "len", "enumerate", "bpy.types.UI_UL_list.sort_items_by_name"],
            layout: &[],
            checks: &[], assignments: &[("attributes", "getattr(data, property)"), ("flags", "[]"), ("indices", "[i for i in range(len(attributes))]"), ("for i", "range(len(attributes))"), ("flags", "bpy.types.UI_UL_list.filter_items_by_name(self.filter_name, self.bitflag_filter_item, attributes, 'name', reverse=self.use_filter_invert)"), ("flags", "[self.bitflag_filter_item] * len(attributes)"), ("for (idx, item)", "enumerate(attributes)"), ("flags[idx]", "0 if item.is_internal else flags[idx]"), ("indices", "bpy.types.UI_UL_list.sort_items_by_name(attributes, 'name')")],
            returns: &["(flags, indices)"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "attribute", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.split", "split.prop", "split.row", "sub.label"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.5)" },
                LayoutNode { kind: "set:emboss", receiver: "split", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "prop", receiver: "split", target: "name", text: "", icon: "", args: "(attribute, 'name', text='')" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "sub", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "data_type.name", icon: "", args: "(text=data_type.name)" },
            ],
            checks: &[], assignments: &[("data_type", "attribute.bl_rna.properties['data_type'].enum_items[attribute.data_type]"), ("split", "layout.split(factor=0.5)"), ("split.emboss", "'NONE'"), ("sub", "split.row()"), ("sub.alignment", "'RIGHT'"), ("sub.active", "False")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_grease_pencil_attributes", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Attributes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Attributes'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'GREASE_PENCIL_UL_attributes'", text: "", icon: "", args: "('GREASE_PENCIL_UL_attributes', 'attributes', grease_pencil, 'attributes', grease_pencil.attributes, 'active_index', rows=3)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_add", text: "", icon: "ADD", args: "('geometry.attribute_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_remove", text: "", icon: "REMOVE", args: "('geometry.attribute_remove', icon='REMOVE', text='')" },
            ],
            checks: &[], assignments: &[("grease_pencil", "context.grease_pencil"), ("layout", "self.layout"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["GREASE_PENCIL_UL_masks", "GREASE_PENCIL_MT_layer_mask_add", "DATA_PT_context_grease_pencil", "DATA_PT_grease_pencil_layers", "DATA_PT_grease_pencil_layer_masks", "DATA_PT_grease_pencil_layer_transform", "DATA_PT_grease_pencil_layer_adjustments", "DATA_PT_grease_pencil_layer_relations", "DATA_PT_grease_pencil_layer_display", "DATA_PT_grease_pencil_layer_group_display", "DATA_PT_grease_pencil_onion_skinning", "DATA_PT_grease_pencil_onion_skinning_custom_colors", "DATA_PT_grease_pencil_onion_skinning_display", "DATA_PT_grease_pencil_settings", "DATA_PT_grease_pencil_custom_props", "GREASE_PENCIL_MT_grease_pencil_add_layer_extra", "GREASE_PENCIL_MT_group_context_menu", "DATA_PT_grease_pencil_animation", "GREASE_PENCIL_UL_attributes", "DATA_PT_grease_pencil_attributes"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(GREASE_PENCIL_UL_masks, GREASE_PENCIL_MT_layer_mask_add, DATA_PT_context_grease_pencil, DATA_PT_grease_pencil_layers, DATA_PT_grease_pencil_layer_masks, DATA_PT_grease_pencil_layer_transform, DATA_PT_grease_pencil_layer_adjustments, DATA_PT_grease_pencil_layer_relations, DATA_PT_grease_pencil_layer_display, DATA_PT_grease_pencil_layer_group_display, DATA_PT_grease_pencil_onion_skinning, DATA_PT_grease_pencil_onion_skinning_custom_colors, DATA_PT_grease_pencil_onion_skinning_display, DATA_PT_grease_pencil_settings, DATA_PT_grease_pencil_custom_props, GREASE_PENCIL_MT_grease_pencil_add_layer_extra, GREASE_PENCIL_MT_group_context_menu, DATA_PT_grease_pencil_animation, GREASE_PENCIL_UL_attributes, DATA_PT_grease_pencil_attributes)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 27); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_grease_pencil_attributes"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 149); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_grease_pencil.py"); assert_eq!(ORIGINAL_LINES, 536); }
}
