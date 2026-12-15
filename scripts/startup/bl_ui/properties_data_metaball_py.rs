//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_metaball.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_metaball.py";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
            checks: &[], assignments: &[],
            returns: &["context.meta_ball"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_metaball", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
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
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("mball", "context.meta_ball"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_metaball", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Metaball",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Metaball'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.separator", "col.prop", "col.separator", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "resolution", text: "Resolution Viewport", icon: "", args: "(mball, 'resolution', text='Resolution Viewport')" },
                LayoutNode { kind: "prop", receiver: "col", target: "render_resolution", text: "Render", icon: "", args: "(mball, 'render_resolution', text='Render')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "threshold", text: "Influence Threshold", icon: "", args: "(mball, 'threshold', text='Influence Threshold')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "update_method", text: "Update on Edit", icon: "", args: "(mball, 'update_method', text='Update on Edit')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mball", "context.meta_ball"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_mball_texture_space", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Texture Space",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Texture Space'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_auto_texspace", text: "", icon: "", args: "(mball, 'use_auto_texspace')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "texspace_location", text: "", icon: "", args: "(mball, 'texspace_location')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texspace_size", text: "", icon: "", args: "(mball, 'texspace_size')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mball", "context.meta_ball"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_metaball_element", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Active Element",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Active Element'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.meta_ball and context.meta_ball.elements.active"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.separator", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "sub.prop", "sub.prop", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "type", text: "", icon: "", args: "(metaelem, 'type')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "stiffness", text: "", icon: "", args: "(metaelem, 'stiffness')" },
                LayoutNode { kind: "prop", receiver: "col", target: "radius", text: "", icon: "", args: "(metaelem, 'radius')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_negative", text: "", icon: "", args: "(metaelem, 'use_negative')" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide", text: "", icon: "", args: "(metaelem, 'hide')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_x", text: "Size X", icon: "", args: "(metaelem, 'size_x', text='Size X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_y", text: "Y", icon: "", args: "(metaelem, 'size_y', text='Y')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_z", text: "Z", icon: "", args: "(metaelem, 'size_z', text='Z')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_x", text: "Size X", icon: "", args: "(metaelem, 'size_x', text='Size X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_x", text: "Size X", icon: "", args: "(metaelem, 'size_x', text='Size X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_y", text: "Y", icon: "", args: "(metaelem, 'size_y', text='Y')" },
            ],
            checks: &[("metaelem.type", "In {'CUBE', 'ELLIPSOID'}"), ("metaelem.type", "Eq 'CAPSULE'"), ("metaelem.type", "Eq 'PLANE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("metaelem", "context.meta_ball.elements.active"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_metaball_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "'meta_ball'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_metaball", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "'object.data'"), ("_property_type", "bpy.types.MetaBall")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_metaball", "DATA_PT_metaball", "DATA_PT_mball_texture_space", "DATA_PT_metaball_element", "DATA_PT_metaball_animation", "DATA_PT_custom_props_metaball"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_metaball, DATA_PT_metaball, DATA_PT_mball_texture_space, DATA_PT_metaball_element, DATA_PT_metaball_animation, DATA_PT_custom_props_metaball)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 7); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_metaball"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 30); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_metaball.py"); assert_eq!(ORIGINAL_LINES, 137); }
}
