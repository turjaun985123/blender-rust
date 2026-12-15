//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_geometry_nodes.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_geometry_nodes.py";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy geometry-nodes physics objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bpy.app.translations: pgettext_iface as iface_, contexts as i18n_contexts"];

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
        name: "PHYSICS_PT_geometry_nodes", bases: &["Panel"],
        bl_idname: "", bl_label: "Simulation Nodes",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "physics", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "physics"), ("bl_label", "Simulation Nodes"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "geometry_nodes_objects", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["any"],
            layout: &[],
            checks: &[("modifier.type", "Eq 'NODES'")], assignments: &[],
            returns: &[], control_flow: &["for", "if", "listcomp"] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["any", "cls.geometry_nodes_objects"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["any(cls.geometry_nodes_objects(context))"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["len", "iface_", "iface_", "iface_", "iface_", "layout.operator", "layout.row", "row.operator", "row.operator", "layout.prop"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.simulation_nodes_cache_calculate_to_frame", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.simulation_nodes_cache_bake", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.simulation_nodes_cache_delete", text: "", icon: "TRASH" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_simulation_cache", text: "Cache", icon: "" },
            ],
            checks: &[("len(context.selected_editable_objects)", "Gt 1")], assignments: &[("layout", "self.layout"), ("calc_text", "iface_()"), ("bake_text", "iface_()"), ("calc_text", "iface_()"), ("bake_text", "iface_()"), ("layout.operator('object.simulation_nodes_cache_calculate_to_frame', text=calc_text, translate=False).selected", "True"), ("row", "layout.row()"), ("row.operator('object.simulation_nodes_cache_bake', text=bake_text, translate=False).selected", "True"), ("row.operator('object.simulation_nodes_cache_delete', text='', icon='TRASH').selected", "True"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("ob", "context.object")],
            returns: &[], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_geometry_nodes", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PHYSICS_PT_geometry_nodes,)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PHYSICS_PT_geometry_nodes"); assert!(class_by_name("PHYSICS_PT_geometry_nodes").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_geometry_nodes.py"); assert_eq!(ORIGINAL_LINES, 64); }
}
