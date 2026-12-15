//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_speaker.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_speaker.py";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.speaker and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_speaker", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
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
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("speaker", "context.speaker"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_speaker", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Sound",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Sound'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(speaker, 'sound', open='sound.open_mono')" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "muted", text: "", icon: "", args: "(speaker, 'muted')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "not speaker.muted", text: "", icon: "", args: "not speaker.muted" },
                LayoutNode { kind: "prop", receiver: "col", target: "volume", text: "", icon: "", args: "(speaker, 'volume', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "pitch", text: "", icon: "", args: "(speaker, 'pitch')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("speaker", "context.speaker"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("col.active", "not speaker.muted")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_distance", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Distance",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Distance'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "not speaker.muted", text: "", icon: "", args: "not speaker.muted" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "volume_min", text: "Volume Min", icon: "", args: "(speaker, 'volume_min', slider=True, text='Volume Min', text_ctxt=i18n_contexts.id_speaker)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "volume_max", text: "Max", icon: "", args: "(speaker, 'volume_max', slider=True, text='Max')" },
                LayoutNode { kind: "prop", receiver: "col", target: "attenuation", text: "", icon: "", args: "(speaker, 'attenuation')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "distance_max", text: "Max Distance", icon: "", args: "(speaker, 'distance_max', text='Max Distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "distance_reference", text: "Distance Reference", icon: "", args: "(speaker, 'distance_reference', text='Distance Reference')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("speaker", "context.speaker"), ("layout.active", "not speaker.muted"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_cone", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Cone",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Cone'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop", "col.separator", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "not speaker.muted", text: "", icon: "", args: "not speaker.muted" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "cone_angle_outer", text: "Angle Outer", icon: "", args: "(speaker, 'cone_angle_outer', text='Angle Outer')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "cone_angle_inner", text: "Inner", icon: "", args: "(speaker, 'cone_angle_inner', text='Inner')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "cone_volume_outer", text: "", icon: "", args: "(speaker, 'cone_volume_outer', slider=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("speaker", "context.speaker"), ("layout.active", "not speaker.muted"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_speaker_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_animated_id_context_property", "'speaker'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_speaker", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Speaker")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_speaker", "DATA_PT_speaker", "DATA_PT_distance", "DATA_PT_cone", "DATA_PT_speaker_animation", "DATA_PT_custom_props_speaker"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_speaker, DATA_PT_speaker, DATA_PT_distance, DATA_PT_cone, DATA_PT_speaker_animation, DATA_PT_custom_props_speaker)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 7); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_speaker"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 27); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_speaker.py"); assert_eq!(ORIGINAL_LINES, 157); }
}
