//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_field.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_field.py";
pub const ORIGINAL_LINES: u32 = 487;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy force-field objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts", "bl_ui.properties_physics_common: basic_force_field_settings_ui, basic_force_field_falloff_ui"];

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
        name: "PhysicButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "physics", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "physics")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_force_field", args: &["context"], decorators: &["staticmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.field.type", "NotEq 'NONE'")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.field and (ob.field.type != 'NONE')"], control_flow: &[] },
        MethodDef { name: "poll_collision", args: &["context"], decorators: &["staticmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq 'MESH'")], assignments: &[("ob", "context.object")],
            returns: &["(ob and ob.type == 'MESH') and context.collision"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Force Fields",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Force Fields"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "type", text: "", icon: "", args: "(field, 'type')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("field", "ob.field")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_settings", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field", bl_options: &[],
        attrs: &[("bl_label", "Settings"), ("bl_parent_id", "PHYSICS_PT_field"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.grid_flow", "flow.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.separator", "flow.column", "col.prop", "col.prop", "col.separator", "col.prop", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator", "flow.column", "col.prop", "col.separator", "col.prop", "col.column", "sub.prop", "flow.column", "col.prop", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.prop", "col.prop", "basic_force_field_settings_ui"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "shape", text: "Shape", icon: "", args: "(field, 'shape', text='Shape')" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_free", text: "", icon: "", args: "(field, 'guide_free')" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff_power", text: "", icon: "", args: "(field, 'falloff_power')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_guide_path_add", text: "", icon: "", args: "(field, 'use_guide_path_add')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_guide_path_weight", text: "", icon: "", args: "(field, 'use_guide_path_weight')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_clump_amount", text: "Clumping Amount", icon: "", args: "(field, 'guide_clump_amount', text='Clumping Amount')" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_clump_shape", text: "", icon: "", args: "(field, 'guide_clump_shape')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_minimum", text: "Min Distance", icon: "", args: "(field, 'guide_minimum', text='Min Distance')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Max Distance')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_max_distance", text: "", icon: "", args: "(field, 'use_max_distance', text='')" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_max_distance", text: "", icon: "", args: "field.use_max_distance" },
                LayoutNode { kind: "prop", receiver: "sub", target: "distance_max", text: "", icon: "", args: "(field, 'distance_max', text='')" },
                LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(field, 'distance_max')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_mode", text: "", icon: "", args: "(field, 'texture_mode')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "strength", text: "", icon: "", args: "(field, 'strength')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(heading='Affect')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "apply_to_location", text: "Location", icon: "", args: "(field, 'apply_to_location', text='Location')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_nabla", text: "", icon: "", args: "(field, 'texture_nabla')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_object_coords", text: "", icon: "", args: "(field, 'use_object_coords')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_2d_force", text: "", icon: "", args: "(field, 'use_2d_force')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "strength", text: "", icon: "", args: "(field, 'strength')" },
                LayoutNode { kind: "prop", receiver: "col", target: "flow", text: "", icon: "", args: "(field, 'flow')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(heading='Affect')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "apply_to_location", text: "Location", icon: "", args: "(field, 'apply_to_location', text='Location')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "apply_to_rotation", text: "Rotation", icon: "", args: "(field, 'apply_to_rotation', text='Rotation')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "source_object", text: "", icon: "", args: "(field, 'source_object')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_smoke_density", text: "", icon: "", args: "(field, 'use_smoke_density')" },
            ],
            checks: &[("field.type", "NotIn {'NONE', 'GUIDE', 'TEXTURE'}"), ("field.type", "Eq 'NONE'"), ("field.type", "Eq 'GUIDE'"), ("field.type", "Eq 'TEXTURE'"), ("field.type", "Eq 'FLUID_FLOW'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("field", "ob.field"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "layout.column(align=False, heading='Max Distance')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "field.use_max_distance"), ("col", "flow.column()"), ("sub", "col.column(heading='Affect')"), ("col", "flow.column()"), ("col", "flow.column()"), ("sub", "col.column(heading='Affect')"), ("col", "flow.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_settings_kink", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Kink",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field_settings", bl_options: &[],
        attrs: &[("bl_label", "Kink"), ("bl_parent_id", "PHYSICS_PT_field_settings"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("ob.field.type", "Eq 'GUIDE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["False", "ob.field.type == 'GUIDE' and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.grid_flow", "flow.column", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "guide_kink_type", text: "Type", icon: "", args: "(field, 'guide_kink_type', text='Type')" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_kink_axis", text: "", icon: "", args: "(field, 'guide_kink_axis')" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_kink_frequency", text: "", icon: "", args: "(field, 'guide_kink_frequency')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_kink_shape", text: "", icon: "", args: "(field, 'guide_kink_shape')" },
                LayoutNode { kind: "prop", receiver: "col", target: "guide_kink_amplitude", text: "", icon: "", args: "(field, 'guide_kink_amplitude')" },
            ],
            checks: &[("field.guide_kink_type", "NotEq 'NONE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("field", "ob.field"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_settings_texture_select", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Texture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field_settings", bl_options: &[],
        attrs: &[("bl_label", "Texture"), ("bl_parent_id", "PHYSICS_PT_field_settings"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("ob.field.type", "Eq 'TEXTURE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["False", "ob.field.type == 'TEXTURE' and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row()().template_ID", "layout.row"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout.row()", target: "field", text: "", icon: "", args: "(field, 'texture', new='texture.new')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("field", "ob.field")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_falloff", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Falloff",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field", bl_options: &[],
        attrs: &[("bl_label", "Falloff"), ("bl_parent_id", "PHYSICS_PT_field"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("ob.field.type", "NotIn {'NONE', 'GUIDE'}"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["False", "ob.field.type not in {'NONE', 'GUIDE'} and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "basic_force_field_falloff_ui"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "falloff_type", text: "Shape", icon: "", args: "(field, 'falloff_type', text='Shape')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("field", "ob.field")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_falloff_angular", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Angular",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field_falloff", bl_options: &[],
        attrs: &[("bl_label", "Angular"), ("bl_parent_id", "PHYSICS_PT_field_falloff"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("ob.field.falloff_type", "Eq 'CONE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["False", "ob.field.falloff_type == 'CONE' and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.column", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "radial_falloff", text: "Power", icon: "", args: "(field, 'radial_falloff', text='Power', text_ctxt=i18n_contexts.id_particlesettings)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_radial_min", text: "Use Min Angle", icon: "", args: "(field, 'use_radial_min', text='Use Min Angle')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_radial_min", text: "", icon: "", args: "field.use_radial_min" },
                LayoutNode { kind: "prop", receiver: "sub", target: "radial_min", text: "Min Angle", icon: "", args: "(field, 'radial_min', text='Min Angle')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_radial_max", text: "Use Max Angle", icon: "", args: "(field, 'use_radial_max', text='Use Max Angle')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_radial_max", text: "", icon: "", args: "field.use_radial_max" },
                LayoutNode { kind: "prop", receiver: "sub", target: "radial_max", text: "Max Angle", icon: "", args: "(field, 'radial_max', text='Max Angle')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("ob", "context.object"), ("field", "ob.field"), ("col", "flow.column()"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "field.use_radial_min"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "field.use_radial_max")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_field_falloff_radial", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Radial",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_field_falloff", bl_options: &[],
        attrs: &[("bl_label", "Radial"), ("bl_parent_id", "PHYSICS_PT_field_falloff"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_force_field"],
            layout: &[],
            checks: &[("ob.field.falloff_type", "Eq 'TUBE'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["False", "ob.field.falloff_type == 'TUBE' and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.column", "sub.prop", "flow.column", "col.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "radial_falloff", text: "Power", icon: "", args: "(field, 'radial_falloff', text='Power', text_ctxt=i18n_contexts.id_particlesettings)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_radial_min", text: "Use Minimum", icon: "", args: "(field, 'use_radial_min', text='Use Minimum')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_radial_min", text: "", icon: "", args: "field.use_radial_min" },
                LayoutNode { kind: "prop", receiver: "sub", target: "radial_min", text: "Min Distance", icon: "", args: "(field, 'radial_min', text='Min Distance')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_radial_max", text: "Use Maximum", icon: "", args: "(field, 'use_radial_max', text='Use Maximum')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_radial_max", text: "", icon: "", args: "field.use_radial_max" },
                LayoutNode { kind: "prop", receiver: "sub", target: "radial_max", text: "Max Distance", icon: "", args: "(field, 'radial_max', text='Max Distance')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("ob", "context.object"), ("field", "ob.field"), ("col", "flow.column()"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "field.use_radial_min"), ("col", "flow.column()"), ("sub", "col.column()"), ("sub.active", "field.use_radial_max")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_collision", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Collision",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Collision"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_collision"],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["collision_warning", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "settings.use", text: "", icon: "", args: "settings.use" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "absorption", text: "Field Absorption", icon: "", args: "(settings, 'absorption', text='Field Absorption')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.collision"), ("coll", "md.settings"), ("settings", "context.object.collision"), ("layout.active", "settings.use"), ("col", "layout.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_collision_particle", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Particle",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_collision", bl_options: &[],
        attrs: &[("bl_label", "Particle"), ("bl_parent_id", "PHYSICS_PT_collision"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_collision"],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "collision_warning", "flow.column", "col.prop", "col.prop", "col.prop", "flow.column", "col.column", "sub.prop", "sub.prop", "flow.column", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "settings.use", text: "", icon: "", args: "settings.use" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "permeability", text: "", icon: "", args: "(settings, 'permeability', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "stickiness", text: "", icon: "", args: "(settings, 'stickiness')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_particle_kill", text: "", icon: "", args: "(settings, 'use_particle_kill')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "damping_factor", text: "Damping", icon: "", args: "(settings, 'damping_factor', text='Damping', slider=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "damping_random", text: "Randomize", icon: "", args: "(settings, 'damping_random', text='Randomize', slider=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "friction_factor", text: "Friction", icon: "", args: "(settings, 'friction_factor', text='Friction', slider=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "friction_random", text: "Randomize", icon: "", args: "(settings, 'friction_random', text='Randomize', slider=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("md", "context.collision"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)"), ("coll", "md.settings"), ("settings", "context.object.collision"), ("layout.active", "settings.use"), ("col", "flow.column()"), ("col", "flow.column()"), ("sub", "col.column(align=True)"), ("col", "flow.column()"), ("sub", "col.column(align=True)")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_collision_softbody", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Softbody & Cloth",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_collision", bl_options: &[],
        attrs: &[("bl_label", "Softbody & Cloth"), ("bl_parent_id", "PHYSICS_PT_collision"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["PhysicButtonsPanel.poll_collision"],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "collision_warning", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "settings.use", text: "", icon: "", args: "settings.use" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "damping", text: "Damping", icon: "", args: "(settings, 'damping', text='Damping', slider=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "thickness_outer", text: "Thickness Outer", icon: "", args: "(settings, 'thickness_outer', text='Thickness Outer', slider=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "thickness_inner", text: "Inner", icon: "", args: "(settings, 'thickness_inner', text='Inner', slider=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "cloth_friction", text: "", icon: "", args: "(settings, 'cloth_friction')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_culling", text: "", icon: "", args: "(settings, 'use_culling')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_normal", text: "", icon: "", args: "(settings, 'use_normal')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)"), ("md", "context.collision"), ("coll", "md.settings"), ("settings", "context.object.collision"), ("layout.active", "settings.use"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "collision_warning", args: &["layout"], decorators: &[],
        calls: &["layout.row", "row.label"],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "label", receiver: "row", target: "", text: "No collision settings available", icon: "", args: "(text='No collision settings available')" },
        ],
        checks: &[], assignments: &[("row", "layout.row(align=True)"), ("row.alignment", "'RIGHT'")],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_field", "PHYSICS_PT_field_settings", "PHYSICS_PT_field_settings_kink", "PHYSICS_PT_field_settings_texture_select", "PHYSICS_PT_field_falloff", "PHYSICS_PT_field_falloff_angular", "PHYSICS_PT_field_falloff_radial", "PHYSICS_PT_collision", "PHYSICS_PT_collision_particle", "PHYSICS_PT_collision_softbody", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PHYSICS_PT_field, PHYSICS_PT_field_settings, PHYSICS_PT_field_settings_kink, PHYSICS_PT_field_settings_texture_select, PHYSICS_PT_field_falloff, PHYSICS_PT_field_falloff_angular, PHYSICS_PT_field_falloff_radial, PHYSICS_PT_collision, PHYSICS_PT_collision_particle, PHYSICS_PT_collision_softbody)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 11); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PhysicButtonsPanel"); assert!(class_by_name("PhysicButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_field.py"); assert_eq!(ORIGINAL_LINES, 487); }
}
