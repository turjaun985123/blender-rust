//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_world.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_world.py";
pub const ORIGINAL_LINES: u32 = 282;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy world objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts", "rna_prop_ui: PropertyPanel", "bpy_extras.node_utils: find_node_input", "bl_ui.space_properties: PropertiesAnimationMixin"];

/// One node of a draw/layout tree, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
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
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum()
}

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "WorldButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "world", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "world")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.world and context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WORLD_PT_context_world", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_options", "HIDE_HEADER"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "world", text: "", icon: "" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "pin_id", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("world", "context.world"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_mist", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Mist Pass",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Mist Pass"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.world and engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "start", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "depth", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("world", "context.world"), ("col", "layout.column()"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WORLD_PT_animation", bases: &["WorldButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector", "layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "World", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Shader Node Tree", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("world", "context.world"), ("col", "layout.column()"), ("col", "layout.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "WORLD_PT_custom_props", bases: &["WorldButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH"), ("_context_path", "world"), ("_property_type", "bpy.types.World")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_surface", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Surface",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Surface"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.world and engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.separator", "ntree.get_output_node", "find_node_input", "layout.template_node_view", "layout.label", "layout.label"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "template_node_view", receiver: "layout", target: "ntree", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Incompatible output node", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "No output node", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("world", "context.world"), ("layout.use_property_split", "True"), ("ntree", "world.node_tree"), ("node", "ntree.get_output_node()"), ("input", "find_node_input()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_volume", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Volume",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Volume"), ("bl_translation_context", "i18n_contexts.id_id"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("world", "context.world")],
            returns: &["world and engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["ntree.get_output_node", "layout.operator", "find_node_input", "layout.template_node_view", "layout.label", "layout.label"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "world.convert_volume_to_mesh", text: "Convert Volume", icon: "WORLD" },
                LayoutNode { kind: "template_node_view", receiver: "layout", target: "ntree", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Incompatible output node", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "No output node", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("world", "context.world"), ("ntree", "world.node_tree"), ("node", "ntree.get_output_node()"), ("layout.use_property_split", "True"), ("input", "find_node_input()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_settings", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Settings"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("world", "context.world")],
            returns: &["world and engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_lightprobe", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Light Probe",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "EEVEE_WORLD_PT_settings", bl_options: &[],
        attrs: &[("bl_label", "Light Probe"), ("bl_parent_id", "EEVEE_WORLD_PT_settings"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "probe_resolution", text: "Resolution", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("world", "context.world"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_sun", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Sun",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "EEVEE_WORLD_PT_settings", bl_options: &[],
        attrs: &[("bl_label", "Sun"), ("bl_parent_id", "EEVEE_WORLD_PT_settings"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "sun_threshold", text: "Threshold", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "sun_angle", text: "Angle", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("world", "context.world"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_WORLD_PT_sun_shadow", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Shadow",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "EEVEE_WORLD_PT_sun", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Shadow"), ("bl_parent_id", "EEVEE_WORLD_PT_sun"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_sun_shadow", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("world", "context.world")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "col.separator", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_sun_shadow_jitter", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "world.use_sun_shadow_jitter", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "sun_shadow_jitter_overblur", text: "Overblur", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "sun_shadow_filter_radius", text: "Filter", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "sun_shadow_maximum_resolution", text: "Resolution Limit", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("world", "context.world"), ("col", "layout.column()"), ("row", "col.row()"), ("sub", "row.row()"), ("sub", "sub.row()"), ("sub.active", "world.use_sun_shadow_jitter"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WORLD_PT_viewport_display", bases: &["WorldButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Viewport Display"), ("bl_options", "DEFAULT_CLOSED"), ("bl_order", "10")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.world"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "color", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("world", "context.world")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["WORLD_PT_context_world", "EEVEE_WORLD_PT_surface", "EEVEE_WORLD_PT_volume", "EEVEE_WORLD_PT_mist", "EEVEE_WORLD_PT_settings", "EEVEE_WORLD_PT_lightprobe", "EEVEE_WORLD_PT_sun", "EEVEE_WORLD_PT_sun_shadow", "WORLD_PT_viewport_display", "WORLD_PT_animation", "WORLD_PT_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(WORLD_PT_context_world, EEVEE_WORLD_PT_surface, EEVEE_WORLD_PT_volume, EEVEE_WORLD_PT_mist, EEVEE_WORLD_PT_settings, EEVEE_WORLD_PT_lightprobe, EEVEE_WORLD_PT_sun, EEVEE_WORLD_PT_sun_shadow, WORLD_PT_viewport_display, WORLD_PT_animation, WORLD_PT_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 12); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "WorldButtonsPanel"); assert!(class_by_name("WorldButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_world.py"); assert_eq!(ORIGINAL_LINES, 282); }
}
