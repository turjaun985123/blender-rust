//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_volume.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_volume.py";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.scene.render.engine")],
            returns: &["context.volume and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_volume", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("volume", "context.volume"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_file", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "OpenVDB File",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'OpenVDB File'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["volume.grids.load", "layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.separator", "layout.column", "col.label", "col.label"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "filepath", text: "", icon: "", args: "(volume, 'filepath', text='')" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "is_sequence", text: "", icon: "", args: "(volume, 'is_sequence')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_duration", text: "Frames", icon: "", args: "(volume, 'frame_duration', text='Frames')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "Start", icon: "", args: "(volume, 'frame_start', text='Start')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_offset", text: "Offset", icon: "", args: "(volume, 'frame_offset', text='Offset')" },
                LayoutNode { kind: "prop", receiver: "col", target: "sequence_mode", text: "Mode", icon: "", args: "(volume, 'sequence_mode', text='Mode')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Failed to load volume:", icon: "", args: "(text='Failed to load volume:')" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "error_msg", icon: "", args: "(text=error_msg)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("volume", "context.volume"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("col", "layout.column(align=True)"), ("error_msg", "volume.grids.error_message"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "VOLUME_UL_grids", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "grid", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.label", "layout.row", "row.label"],
            layout: &[
                LayoutNode { kind: "set:emboss", receiver: "layout", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "name", icon: "", args: "(text=name)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "set:active", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "data_type.name", icon: "", args: "(text=data_type.name)" },
            ],
            checks: &[], assignments: &[("name", "grid.name"), ("data_type", "grid.bl_rna.properties['data_type'].enum_items[grid.data_type]"), ("layout.emboss", "'NONE'"), ("row", "layout.row()"), ("row.alignment", "'RIGHT'"), ("row.active", "False")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_grids", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Grids",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Grids'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["volume.grids.load", "layout.template_list"],
            layout: &[
                LayoutNode { kind: "template_list", receiver: "layout", target: "'VOLUME_UL_grids'", text: "", icon: "", args: "('VOLUME_UL_grids', 'grids', volume, 'grids', volume.grids, 'active_index', rows=3)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("volume", "context.volume")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_render", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Render",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Render'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "space", text: "", icon: "", args: "(render, 'space')" },
                LayoutNode { kind: "prop", receiver: "col", target: "step_size", text: "", icon: "", args: "(render, 'step_size')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "clipping", text: "", icon: "", args: "(render, 'clipping')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "precision", text: "", icon: "", args: "(render, 'precision')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "velocity_grid", text: "", icon: "", args: "(volume, 'velocity_grid')" },
                LayoutNode { kind: "prop", receiver: "col", target: "velocity_unit", text: "", icon: "", args: "(volume, 'velocity_unit')" },
                LayoutNode { kind: "prop", receiver: "col", target: "velocity_scale", text: "", icon: "", args: "(volume, 'velocity_scale')" },
            ],
            checks: &[("scene.render.engine", "Eq 'CYCLES'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("volume", "context.volume"), ("render", "volume.render"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)"), ("col", "layout.column()"), ("col", "layout.column(align=False)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_viewport_display", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Viewport Display'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.row", "sub.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "wireframe_type", text: "", icon: "", args: "(display, 'wireframe_type')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "display.wireframe_type in {'BOXES', 'POINTS'}", text: "", icon: "", args: "display.wireframe_type in {'BOXES', 'POINTS'}" },
                LayoutNode { kind: "prop", receiver: "sub", target: "wireframe_detail", text: "Detail", icon: "", args: "(display, 'wireframe_detail', text='Detail')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "density", text: "", icon: "", args: "(display, 'density')" },
                LayoutNode { kind: "prop", receiver: "col", target: "interpolation_method", text: "", icon: "", args: "(display, 'interpolation_method')" },
            ],
            checks: &[("display.wireframe_type", "In {'BOXES', 'POINTS'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("volume", "context.volume"), ("display", "volume.display"), ("col", "layout.column(align=True)"), ("sub", "col.row()"), ("sub.active", "display.wireframe_type in {'BOXES', 'POINTS'}"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_viewport_display_slicing", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_volume_viewport_display", bl_options: &[],
        attrs: &[("bl_label", "''"), ("bl_parent_id", "'DATA_PT_volume_viewport_display'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "use_slice", text: "", icon: "", args: "(display, 'use_slice')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("volume", "context.volume"), ("display", "volume.display")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "display.use_slice", text: "", icon: "", args: "display.use_slice" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "slice_axis", text: "", icon: "", args: "(display, 'slice_axis')" },
                LayoutNode { kind: "prop", receiver: "col", target: "slice_depth", text: "", icon: "", args: "(display, 'slice_depth')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("volume", "context.volume"), ("display", "volume.display"), ("layout.active", "display.use_slice"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_volume_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_animated_id_context_property", "'volume'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_volume", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Volume")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_volume", "DATA_PT_volume_grids", "DATA_PT_volume_file", "DATA_PT_volume_viewport_display", "DATA_PT_volume_viewport_display_slicing", "DATA_PT_volume_render", "DATA_PT_volume_animation", "DATA_PT_custom_props_volume", "VOLUME_UL_grids"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_volume, DATA_PT_volume_grids, DATA_PT_volume_file, DATA_PT_volume_viewport_display, DATA_PT_volume_viewport_display_slicing, DATA_PT_volume_render, DATA_PT_volume_animation, DATA_PT_custom_props_volume, VOLUME_UL_grids)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 10); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_volume"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 52); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_volume.py"); assert_eq!(ORIGINAL_LINES, 239); }
}
