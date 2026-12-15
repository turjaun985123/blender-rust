//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_rigidbody.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_rigidbody.py";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy rigid-body objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel"];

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
        name: "PHYSICS_PT_rigidbody_panel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "physics", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "physics")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Rigid Body",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Rigid Body"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["rigid_body_warning", "layout.row", "row.label", "rigid_body_warning", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "RIGHT", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "This object is part of a compound shape", icon: "STATUS_INFO" },
                LayoutNode { kind: "prop", receiver: "layout", target: "type", text: "Type", icon: "" },
            ],
            checks: &[("rbo", "Is None"), ("parent", "IsNot None"), ("parent.rigid_body", "IsNot None"), ("parent.rigid_body.collision_shape", "Eq 'COMPOUND'"), ("parent", "Is None"), ("parent.rigid_body", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("parent", "ob.parent"), ("rbo", "ob.rigid_body"), ("row", "layout.row()"), ("row.alignment", "RIGHT")],
            returns: &["", ""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_settings", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body", bl_options: &[],
        attrs: &[("bl_label", "Settings"), ("bl_parent_id", "PHYSICS_PT_rigid_body"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["rigid_body_warning", "layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "mass", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "enabled", text: "Dynamic", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "kinematic", text: "Animated", icon: "" },
            ],
            checks: &[("rbo", "Is None"), ("rbo.type", "Eq 'ACTIVE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbo", "ob.rigid_body"), ("col", "layout.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_collisions", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Collisions",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body", bl_options: &[],
        attrs: &[("bl_label", "Collisions"), ("bl_parent_id", "PHYSICS_PT_rigid_body"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("obj.parent.rigid_body.collision_shape", "Eq 'COMPOUND'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "rigid_body_warning", "rigid_body_warning", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "collision_shape", text: "Shape", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "mesh_source", text: "Source", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_deform", text: "Deforming", icon: "" },
            ],
            checks: &[("rbo.collision_shape", "Eq 'COMPOUND'"), ("parent", "IsNot None"), ("parent.rigid_body", "IsNot None"), ("parent.rigid_body.collision_shape", "Eq 'COMPOUND'"), ("child.rigid_body", "IsNot None"), ("rbo.collision_shape", "In {'MESH', 'CONVEX_HULL'}"), ("rbo.collision_shape", "Eq 'MESH'"), ("rbo.mesh_source", "Eq 'DEFORM'")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("parent", "ob.parent"), ("rbo", "ob.rigid_body"), ("layout.use_property_split", "True"), ("found", "False"), ("found", "True")],
            returns: &[], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_collisions_surface", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Surface Response",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_collisions", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Surface Response"), ("bl_parent_id", "PHYSICS_PT_rigid_body_collisions"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "friction", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "restitution", text: "Bounciness", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbo", "ob.rigid_body"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_collisions_sensitivity", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Sensitivity",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_collisions", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Sensitivity"), ("bl_parent_id", "PHYSICS_PT_rigid_body_collisions"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("obj.parent.rigid_body.collision_shape", "Eq 'COMPOUND'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "collision_margin", text: "Margin", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_margin", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "col", target: "rbo.use_margin", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "collision_margin", text: "Margin", icon: "" },
            ],
            checks: &[("rbo.collision_shape", "In {'MESH', 'CONE'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbo", "ob.rigid_body"), ("col", "layout.column()"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col.active", "rbo.use_margin")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_collisions_collections", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Collections",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_collisions", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Collections"), ("bl_parent_id", "PHYSICS_PT_rigid_body_collisions"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "collision_collections", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("rbo", "ob.rigid_body")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_dynamics", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Dynamics",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Dynamics"), ("bl_parent_id", "PHYSICS_PT_rigid_body"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.parent", "IsNot None"), ("obj.parent.rigid_body", "IsNot None"), ("obj.rigid_body.type", "Eq 'ACTIVE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["False", "obj and obj.rigid_body and (obj.rigid_body.type == 'ACTIVE') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "linear_damping", text: "Damping Translation", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "angular_damping", text: "Rotation", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbo", "ob.rigid_body"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_dynamics_deactivation", bases: &["PHYSICS_PT_rigidbody_panel", "Panel"],
        bl_idname: "", bl_label: "Deactivation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_dynamics", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Deactivation"), ("bl_parent_id", "PHYSICS_PT_rigid_body_dynamics"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.rigid_body.type", "Eq 'ACTIVE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.rigid_body and (obj.rigid_body.type == 'ACTIVE') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_deactivation", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("ob", "context.object"), ("rbo", "ob.rigid_body")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rbo.use_deactivation", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_start_deactivated", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "deactivate_linear_velocity", text: "Velocity Linear", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "deactivate_angular_velocity", text: "Angular", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbo", "ob.rigid_body"), ("layout.active", "rbo.use_deactivation"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "rigid_body_warning", args: &["layout", "text"], decorators: &[],
        calls: &["layout.row", "row.label"],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
            LayoutNode { kind: "set:alignment", receiver: "row", target: "RIGHT", text: "", icon: "" },
            LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "STATUS_ERROR" },
        ],
        checks: &[], assignments: &[("row", "layout.row()"), ("row.alignment", "RIGHT")],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_rigid_body", "PHYSICS_PT_rigid_body_settings", "PHYSICS_PT_rigid_body_collisions", "PHYSICS_PT_rigid_body_collisions_surface", "PHYSICS_PT_rigid_body_collisions_sensitivity", "PHYSICS_PT_rigid_body_collisions_collections", "PHYSICS_PT_rigid_body_dynamics", "PHYSICS_PT_rigid_body_dynamics_deactivation", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PHYSICS_PT_rigid_body, PHYSICS_PT_rigid_body_settings, PHYSICS_PT_rigid_body_collisions, PHYSICS_PT_rigid_body_collisions_surface, PHYSICS_PT_rigid_body_collisions_sensitivity, PHYSICS_PT_rigid_body_collisions_collections, PHYSICS_PT_rigid_body_dynamics, PHYSICS_PT_rigid_body_dynamics_deactivation)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 9); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PHYSICS_PT_rigidbody_panel"); assert!(class_by_name("PHYSICS_PT_rigidbody_panel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_rigidbody.py"); assert_eq!(ORIGINAL_LINES, 345); }
}
