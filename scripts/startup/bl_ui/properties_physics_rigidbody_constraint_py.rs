//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_rigidbody_constraint.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_rigidbody_constraint.py";
pub const ORIGINAL_LINES: u32 = 554;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy rigid-body constraint objects not modelled";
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
        name: "PHYSICS_PT_rigidbody_constraint_panel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "physics", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "physics")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Rigid Body Constraint",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Rigid Body Constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.rigid_body_constraint and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "type", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_settings", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Settings"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.rigid_body_constraint and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.prop", "flow.column", "col.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "enabled", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "disable_collisions", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_breaking", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_breaking", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "breaking_threshold", text: "Threshold", icon: "" },
            ],
            checks: &[("rbc.type", "NotEq 'MOTOR'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("col", "flow.column()"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_breaking")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_objects", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Objects",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Objects"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.rigid_body_constraint and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "object1", text: "First", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "object2", text: "Second", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_override_iterations", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Override Iterations",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Override Iterations"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.rigid_body_constraint and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.row()", "self.layout.row"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout.row()", target: "use_override_solver_iterations", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "self.layout", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rbc.use_override_solver_iterations", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "solver_iterations", text: "Iterations", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("layout.active", "rbc.use_override_solver_iterations")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_limits", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Limits",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Limits"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "In {'GENERIC', 'GENERIC_SPRING', 'HINGE', 'SLIDER', 'PISTON'}"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type in {'GENERIC', 'GENERIC_SPRING', 'HINGE', 'SLIDER', 'PISTON'}) and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[""], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_limits_linear", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Linear",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_limits", bl_options: &[],
        attrs: &[("bl_label", "Linear"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_limits"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "In {'GENERIC', 'GENERIC_SPRING', 'SLIDER', 'PISTON'}"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type in {'GENERIC', 'GENERIC_SPRING', 'SLIDER', 'PISTON'}) and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_lin_x", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_lin_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_x_lower", text: "X Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_x_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_lin_x", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_lin_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_x_lower", text: "X Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_x_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_lin_y", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_lin_y", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_y_lower", text: "Y Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_y_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_lin_z", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_lin_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_z_lower", text: "Z Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_lin_z_upper", text: "Upper", icon: "" },
            ],
            checks: &[("rbc.type", "In {'PISTON', 'SLIDER'}"), ("rbc.type", "In {'GENERIC', 'GENERIC_SPRING'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_lin_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_lin_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_lin_y"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_lin_z")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_limits_angular", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Angular",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_limits", bl_options: &[],
        attrs: &[("bl_label", "Angular"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_limits"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "In {'GENERIC', 'GENERIC_SPRING', 'HINGE', 'PISTON'}"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type in {'GENERIC', 'GENERIC_SPRING', 'HINGE', 'PISTON'}) and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_ang_z", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_ang_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_z_lower", text: "Z Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_z_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_ang_x", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_ang_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_x_lower", text: "X Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_x_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_ang_x", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_ang_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_x_lower", text: "X Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_x_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_ang_y", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_ang_y", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_y_lower", text: "Y Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_y_upper", text: "Upper", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_limit_ang_z", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_limit_ang_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_z_lower", text: "Z Lower", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "limit_ang_z_upper", text: "Upper", icon: "" },
            ],
            checks: &[("rbc.type", "Eq 'HINGE'"), ("rbc.type", "Eq 'PISTON'"), ("rbc.type", "In {'GENERIC', 'GENERIC_SPRING'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_ang_z"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_ang_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_ang_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_ang_y"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_limit_ang_z")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_motor", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Motor",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Motor"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'MOTOR'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type == 'MOTOR') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[""], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_motor_angular", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Angular",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_motor", bl_options: &[],
        attrs: &[("bl_label", "Angular"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_motor"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'MOTOR'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type == 'MOTOR') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.row()", "self.layout.row"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout.row()", target: "use_motor_ang", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "self.layout", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "flow", target: "rbc.use_motor_ang", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "motor_ang_target_velocity", text: "Target Velocity", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "motor_ang_max_impulse", text: "Max Impulse", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("flow.active", "rbc.use_motor_ang"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_motor_linear", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Linear",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_motor", bl_options: &[],
        attrs: &[("bl_label", "Linear"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_motor"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'MOTOR'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and rbc and (rbc.type == 'MOTOR') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.row()", "self.layout.row"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout.row()", target: "use_motor_lin", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "self.layout", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "flow", target: "rbc.use_motor_lin", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "motor_lin_target_velocity", text: "Target Velocity", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "motor_lin_max_impulse", text: "Max Impulse", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("flow.active", "rbc.use_motor_lin"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_springs", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Springs",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint", bl_options: &[],
        attrs: &[("bl_label", "Springs"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'GENERIC_SPRING'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and ob.rigid_body_constraint and (rbc.type == 'GENERIC_SPRING') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "spring_type", text: "Type", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_springs_angular", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Angular",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_springs", bl_options: &[],
        attrs: &[("bl_label", "Angular"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_springs"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'GENERIC_SPRING'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and ob.rigid_body_constraint and (rbc.type == 'GENERIC_SPRING') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_ang_x", text: "X Angle", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_ang_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_ang_x", text: "X Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_ang_x", text: "Damping", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_ang_y", text: "Y Angle", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_ang_y", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_ang_y", text: "Y Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_ang_y", text: "Damping", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_ang_z", text: "Z Angle", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_ang_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_ang_z", text: "Z Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_ang_z", text: "Damping", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_ang_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_ang_y"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_ang_z")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_rigid_body_constraint_springs_linear", bases: &["PHYSICS_PT_rigidbody_constraint_panel", "Panel"],
        bl_idname: "", bl_label: "Linear",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_rigid_body_constraint_springs", bl_options: &[],
        attrs: &[("bl_label", "Linear"), ("bl_parent_id", "PHYSICS_PT_rigid_body_constraint_springs"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rbc.type", "Eq 'GENERIC_SPRING'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("rbc", "ob.rigid_body_constraint")],
            returns: &["ob and ob.rigid_body_constraint and (rbc.type == 'GENERIC_SPRING') and (context.engine in cls.COMPAT_ENGINES)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_x", text: "X Axis", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_x", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_x", text: "X Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_x", text: "Damping", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_y", text: "Y Axis", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_y", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_y", text: "Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_y", text: "Damping", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spring_z", text: "Z Axis", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rbc.use_spring_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_stiffness_z", text: "Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "spring_damping_z", text: "Damping", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("rbc", "ob.rigid_body_constraint"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_x"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_y"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "rbc.use_spring_z")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_rigid_body_constraint", "PHYSICS_PT_rigid_body_constraint_settings", "PHYSICS_PT_rigid_body_constraint_limits", "PHYSICS_PT_rigid_body_constraint_limits_angular", "PHYSICS_PT_rigid_body_constraint_limits_linear", "PHYSICS_PT_rigid_body_constraint_motor", "PHYSICS_PT_rigid_body_constraint_motor_angular", "PHYSICS_PT_rigid_body_constraint_motor_linear", "PHYSICS_PT_rigid_body_constraint_objects", "PHYSICS_PT_rigid_body_constraint_override_iterations", "PHYSICS_PT_rigid_body_constraint_springs", "PHYSICS_PT_rigid_body_constraint_springs_angular", "PHYSICS_PT_rigid_body_constraint_springs_linear", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PHYSICS_PT_rigid_body_constraint, PHYSICS_PT_rigid_body_constraint_settings, PHYSICS_PT_rigid_body_constraint_limits, PHYSICS_PT_rigid_body_constraint_limits_angular, PHYSICS_PT_rigid_body_constraint_limits_linear, PHYSICS_PT_rigid_body_constraint_motor, PHYSICS_PT_rigid_body_constraint_motor_angular, PHYSICS_PT_rigid_body_constraint_motor_linear, PHYSICS_PT_rigid_body_constraint_objects, PHYSICS_PT_rigid_body_constraint_override_iterations, PHYSICS_PT_rigid_body_constraint_springs, PHYSICS_PT_rigid_body_constraint_springs_angular, PHYSICS_PT_rigid_body_constraint_springs_linear)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 14); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PHYSICS_PT_rigidbody_constraint_panel"); assert!(class_by_name("PHYSICS_PT_rigidbody_constraint_panel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_rigidbody_constraint.py"); assert_eq!(ORIGINAL_LINES, 554); }
}
