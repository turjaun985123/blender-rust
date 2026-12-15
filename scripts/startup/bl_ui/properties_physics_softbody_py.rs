//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_softbody.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_softbody.py";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy soft-body objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bl_ui.properties_physics_common: point_cache_ui, effector_weights_ui"];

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
        name: "PhysicButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "physics", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "physics")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "In COMPAT_OB_TYPES"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.type in COMPAT_OB_TYPES and (context.engine in cls.COMPAT_ENGINES) and context.soft_body"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Soft Body",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Soft Body"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "collision_collection", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_object", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Object",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Object"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "col.separator", "flow.column", "col.prop", "col.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "friction", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "mass", text: "", icon: "" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_mass", text: "Control Point", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("ob", "context.object"), ("layout.enabled", "softbody_panel_enabled()"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_simulation", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Simulation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Simulation"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "speed", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.enabled", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_cache", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Cache",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Cache"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["point_cache_ui", "softbody_panel_enabled"],
            layout: &[],
            checks: &[], assignments: &[("md", "context.soft_body")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_goal", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Goal",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Goal"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_goal", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("softbody", "context.soft_body.settings"), ("self.layout.active", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_goal and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "prop_search", receiver: "layout", target: "vertex_group_goal", text: "Vertex Group", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("ob", "context.object"), ("layout.active", "softbody.use_goal and softbody_panel_enabled(md)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_goal_strengths", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Strengths",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_goal", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Strengths"), ("bl_parent_id", "PHYSICS_PT_softbody_goal"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "col.separator", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_goal and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "goal_default", text: "Default", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "goal_min", text: "Min", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "goal_max", text: "Max", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody.use_goal and softbody_panel_enabled(md)"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_goal_settings", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_goal", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Settings"), ("bl_parent_id", "PHYSICS_PT_softbody_goal"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_goal and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "goal_spring", text: "Stiffness", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "goal_friction", text: "Damping", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody.use_goal and softbody_panel_enabled(md)"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_edge", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Edges",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Edges"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_edges", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("softbody", "context.soft_body.settings"), ("self.layout.active", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop_search", "col.separator", "col.prop", "col.prop", "col.separator", "flow.column", "col.prop", "col.prop", "col.prop", "col.separator", "flow.column", "col.prop", "col.separator", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_edges and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_spring", text: "Springs", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "pull", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "push", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "damping", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "plastic", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "bend", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "spring_length", text: "Length", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_edge_collision", text: "Edge", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_face_collision", text: "Face", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("ob", "context.object"), ("layout.active", "softbody.use_edges and softbody_panel_enabled(md)"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_edge_aerodynamics", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Aerodynamics",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_edge", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Aerodynamics"), ("bl_parent_id", "PHYSICS_PT_softbody_edge"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "softbody_panel_enabled", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "flow", target: "softbody.use_edges and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "aerodynamics_type", text: "Type", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "aero", text: "Factor", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow()"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("flow.active", "softbody.use_edges and softbody_panel_enabled(md)"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_edge_stiffness", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Stiffness",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_edge", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Stiffness"), ("bl_parent_id", "PHYSICS_PT_softbody_edge"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_stiff_quads", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("softbody", "context.soft_body.settings"), ("self.layout.active", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_edges and softbody.use_stiff_quads and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "shear", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody.use_edges and softbody.use_stiff_quads and softbody_panel_enabled(md)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_collision", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Self Collision",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Self Collision"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_self_collision", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("softbody", "context.soft_body.settings"), ("self.layout.active", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.prop", "layout.separator", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody.use_self_collision and softbody_panel_enabled(md)", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "collision_type", text: "Calculation Type", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "ball_size", text: "Ball Size", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "ball_stiff", text: "Stiffness", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "ball_damp", text: "Dampening", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody.use_self_collision and softbody_panel_enabled(md)"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_solver", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Solver",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Solver"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "step_min", text: "Step Size Min", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "step_max", text: "Max", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_auto_step", text: "Auto-Step", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "error_threshold", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody_panel_enabled()"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_solver_diagnostics", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Diagnostics",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_solver", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Diagnostics"), ("bl_parent_id", "PHYSICS_PT_softbody_solver"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_diagnose", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_estimate_matrix", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody_panel_enabled()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_solver_helpers", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Helpers",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody_solver", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Helpers"), ("bl_parent_id", "PHYSICS_PT_softbody_solver"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["softbody_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "softbody_panel_enabled()", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "choke", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "fuzzy", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.soft_body"), ("softbody", "md.settings"), ("layout.active", "softbody_panel_enabled()"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_softbody_field_weights", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Field Weights",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_softbody", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Field Weights"), ("bl_parent_id", "PHYSICS_PT_softbody"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["effector_weights_ui"],
            layout: &[],
            checks: &[], assignments: &[("md", "context.soft_body"), ("softbody", "md.settings")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "softbody_panel_enabled", args: &["md"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("md.point_cache.is_baked", "Is False")], assignments: &[],
        returns: &["md.point_cache.is_baked is False"], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_softbody", "PHYSICS_PT_softbody_object", "PHYSICS_PT_softbody_simulation", "PHYSICS_PT_softbody_cache", "PHYSICS_PT_softbody_goal", "PHYSICS_PT_softbody_goal_settings", "PHYSICS_PT_softbody_goal_strengths", "PHYSICS_PT_softbody_edge", "PHYSICS_PT_softbody_edge_aerodynamics", "PHYSICS_PT_softbody_edge_stiffness", "PHYSICS_PT_softbody_collision", "PHYSICS_PT_softbody_solver", "PHYSICS_PT_softbody_solver_diagnostics", "PHYSICS_PT_softbody_solver_helpers", "PHYSICS_PT_softbody_field_weights", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("COMPAT_OB_TYPES", "{'MESH', 'LATTICE', 'CURVE', 'SURFACE', 'FONT'}"), ("classes", "(PHYSICS_PT_softbody, PHYSICS_PT_softbody_object, PHYSICS_PT_softbody_simulation, PHYSICS_PT_softbody_cache, PHYSICS_PT_softbody_goal, PHYSICS_PT_softbody_goal_settings, PHYSICS_PT_softbody_goal_strengths, PHYSICS_PT_softbody_edge, PHYSICS_PT_softbody_edge_aerodynamics, PHYSICS_PT_softbody_edge_stiffness, PHYSICS_PT_softbody_collision, PHYSICS_PT_softbody_solver, PHYSICS_PT_softbody_solver_diagnostics, PHYSICS_PT_softbody_solver_helpers, PHYSICS_PT_softbody_field_weights)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 16); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PhysicButtonsPanel"); assert!(class_by_name("PhysicButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_softbody.py"); assert_eq!(ORIGINAL_LINES, 471); }
}
