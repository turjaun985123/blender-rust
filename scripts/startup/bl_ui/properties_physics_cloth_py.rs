//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_cloth.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_cloth.py";
pub const ORIGINAL_LINES: u32 = 524;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy cloth objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bl_ui.utils: PresetPanel", "bl_ui.properties_physics_common: point_cache_ui, effector_weights_ui"];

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
        name: "CLOTH_PT_presets", bases: &["PresetPanel", "Panel"],
        bl_idname: "", bl_label: "Cloth Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Cloth Presets"), ("preset_subdir", "cloth"), ("preset_operator", "script.execute_preset"), ("preset_add_operator", "cloth.preset_add")],
        properties: &[],
        methods: &[],
    },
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
            checks: &[("ob.type", "Eq 'MESH'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object")],
            returns: &["(ob and ob.type == 'MESH') and context.engine in cls.COMPAT_ENGINES and context.cloth"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Cloth",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Cloth"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["CLOTH_PT_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "quality", text: "Quality Steps", icon: "", args: "(cloth, 'quality', text='Quality Steps')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "time_scale", text: "Speed Multiplier", icon: "", args: "(cloth, 'time_scale', text='Speed Multiplier')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("cloth", "md.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_physical_properties", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Physical Properties",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &[],
        attrs: &[("bl_label", "Physical Properties"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "mass", text: "Vertex Mass", icon: "", args: "(cloth, 'mass', text='Vertex Mass')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "air_damping", text: "Air Viscosity", icon: "", args: "(cloth, 'air_damping', text='Air Viscosity')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "bending_model", text: "", icon: "", args: "(cloth, 'bending_model')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("cloth", "md.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_stiffness", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Stiffness",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_physical_properties", bl_options: &[],
        attrs: &[("bl_label", "Stiffness"), ("bl_parent_id", "PHYSICS_PT_cloth_physical_properties"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "tension_stiffness", text: "Tension", icon: "", args: "(cloth, 'tension_stiffness', text='Tension')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "compression_stiffness", text: "Compression", icon: "", args: "(cloth, 'compression_stiffness', text='Compression')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tension_stiffness", text: "Structural", icon: "", args: "(cloth, 'tension_stiffness', text='Structural')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "shear_stiffness", text: "Shear", icon: "", args: "(cloth, 'shear_stiffness', text='Shear')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "bending_stiffness", text: "Bending", icon: "", args: "(cloth, 'bending_stiffness', text='Bending')" },
            ],
            checks: &[("cloth.bending_model", "Eq 'ANGULAR'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("cloth", "md.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_damping", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Damping",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_physical_properties", bl_options: &[],
        attrs: &[("bl_label", "Damping"), ("bl_parent_id", "PHYSICS_PT_cloth_physical_properties"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "tension_damping", text: "Tension", icon: "", args: "(cloth, 'tension_damping', text='Tension')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "compression_damping", text: "Compression", icon: "", args: "(cloth, 'compression_damping', text='Compression')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tension_damping", text: "Structural", icon: "", args: "(cloth, 'tension_damping', text='Structural')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "shear_damping", text: "Shear", icon: "", args: "(cloth, 'shear_damping', text='Shear')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "bending_damping", text: "Bending", icon: "", args: "(cloth, 'bending_damping', text='Bending')" },
            ],
            checks: &[("cloth.bending_model", "Eq 'ANGULAR'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("cloth", "md.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_internal_springs", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Internal Springs",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_physical_properties", bl_options: &[],
        attrs: &[("bl_label", "Internal Springs"), ("bl_parent_id", "PHYSICS_PT_cloth_physical_properties"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "cloth_panel_enabled(context.cloth)", text: "", icon: "", args: "cloth_panel_enabled(context.cloth)" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_internal_springs", text: "", icon: "", args: "(cloth, 'use_internal_springs', text='')" },
            ],
            checks: &[], assignments: &[("cloth", "context.cloth.settings"), ("self.layout.active", "cloth_panel_enabled(context.cloth)")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop_search", "flow.column", "col.prop", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth.use_internal_springs and cloth_panel_enabled(md)", text: "", icon: "", args: "cloth.use_internal_springs and cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_spring_max_length", text: "Max Spring Creation Length", icon: "", args: "(cloth, 'internal_spring_max_length', text='Max Spring Creation Length')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_spring_max_diversion", text: "Max Creation Diversion", icon: "", args: "(cloth, 'internal_spring_max_diversion', text='Max Creation Diversion')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_spring_normal_check", text: "Check Surface Normals", icon: "", args: "(cloth, 'internal_spring_normal_check', text='Check Surface Normals')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_tension_stiffness", text: "Tension", icon: "", args: "(cloth, 'internal_tension_stiffness', text='Tension')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_compression_stiffness", text: "Compression", icon: "", args: "(cloth, 'internal_compression_stiffness', text='Compression')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_intern", text: "Vertex Group", icon: "", args: "(cloth, 'vertex_group_intern', ob, 'vertex_groups', text='Vertex Group')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_tension_stiffness_max", text: "Max Tension", icon: "", args: "(cloth, 'internal_tension_stiffness_max', text='Max Tension')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "internal_compression_stiffness_max", text: "Max Compression", icon: "", args: "(cloth, 'internal_compression_stiffness_max', text='Max Compression')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cloth", "context.cloth.settings"), ("md", "context.cloth"), ("ob", "context.object"), ("layout.active", "cloth.use_internal_springs and cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_pressure", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Pressure",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_physical_properties", bl_options: &[],
        attrs: &[("bl_label", "Pressure"), ("bl_parent_id", "PHYSICS_PT_cloth_physical_properties"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "cloth_panel_enabled(context.cloth)", text: "", icon: "", args: "cloth_panel_enabled(context.cloth)" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_pressure", text: "", icon: "", args: "(cloth, 'use_pressure', text='')" },
            ],
            checks: &[], assignments: &[("cloth", "context.cloth.settings"), ("self.layout.active", "cloth_panel_enabled(context.cloth)")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth.use_pressure and cloth_panel_enabled(md)", text: "", icon: "", args: "cloth.use_pressure and cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "uniform_pressure_force", text: "", icon: "", args: "(cloth, 'uniform_pressure_force')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pressure_volume", text: "Custom Volume", icon: "", args: "(cloth, 'use_pressure_volume', text='Custom Volume')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "cloth.use_pressure_volume", text: "", icon: "", args: "cloth.use_pressure_volume" },
                LayoutNode { kind: "prop", receiver: "col", target: "target_volume", text: "", icon: "", args: "(cloth, 'target_volume')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "pressure_factor", text: "", icon: "", args: "(cloth, 'pressure_factor')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "fluid_density", text: "", icon: "", args: "(cloth, 'fluid_density')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_pressure", text: "Vertex Group", icon: "", args: "(cloth, 'vertex_group_pressure', ob, 'vertex_groups', text='Vertex Group')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cloth", "context.cloth.settings"), ("md", "context.cloth"), ("ob", "context.object"), ("layout.active", "cloth.use_pressure and cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col.active", "cloth.use_pressure_volume"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_cache", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Cache",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Cache"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["point_cache_ui", "cloth_panel_enabled"],
            layout: &[],
            checks: &[], assignments: &[("md", "context.cloth")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_shape", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Shape",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Shape"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop_search", "col.column", "sub.prop", "col.separator", "flow.column", "col.prop", "col.column", "sub.prop", "col.separator", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_mass", text: "Pin Group", icon: "", args: "(cloth, 'vertex_group_mass', ob, 'vertex_groups', text='Pin Group')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "cloth.vertex_group_mass != ''", text: "", icon: "", args: "cloth.vertex_group_mass != ''" },
                LayoutNode { kind: "prop", receiver: "sub", target: "pin_stiffness", text: "Stiffness", icon: "", args: "(cloth, 'pin_stiffness', text='Stiffness')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_sewing_springs", text: "Sewing", icon: "", args: "(cloth, 'use_sewing_springs', text='Sewing')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "cloth.use_sewing_springs", text: "", icon: "", args: "cloth.use_sewing_springs" },
                LayoutNode { kind: "prop", receiver: "sub", target: "sewing_force_max", text: "Max Sewing Force", icon: "", args: "(cloth, 'sewing_force_max', text='Max Sewing Force')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "shrink_min", text: "Shrinking Factor", icon: "", args: "(cloth, 'shrink_min', text='Shrinking Factor')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_dynamic_mesh", text: "Dynamic Mesh", icon: "", args: "(cloth, 'use_dynamic_mesh', text='Dynamic Mesh')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "not cloth.use_dynamic_mesh", text: "", icon: "", args: "not cloth.use_dynamic_mesh" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "rest_shape_key", text: "Rest Shape Key", icon: "", args: "(cloth, 'rest_shape_key', key, 'key_blocks', text='Rest Shape Key')" },
            ],
            checks: &[("cloth.vertex_group_mass", "NotEq ''")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("ob", "context.object"), ("cloth", "md.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.active", "cloth.vertex_group_mass != ''"), ("col", "flow.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.active", "cloth.use_sewing_springs"), ("col", "flow.column()"), ("col", "flow.column()"), ("key", "ob.data.shape_keys"), ("col", "flow.column()"), ("col.active", "not cloth.use_dynamic_mesh")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_collision", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Collisions",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Collisions"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "(cloth.use_collision or cloth.use_self_collision) and cloth_panel_enabled(md)", text: "", icon: "", args: "(cloth.use_collision or cloth.use_self_collision) and cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "collision_quality", text: "Quality", icon: "", args: "(cloth, 'collision_quality', text='Quality')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cloth", "context.cloth.collision_settings"), ("md", "context.cloth"), ("layout.active", "(cloth.use_collision or cloth.use_self_collision) and cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_object_collision", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Object Collisions",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_collision", bl_options: &[],
        attrs: &[("bl_label", "Object Collisions"), ("bl_parent_id", "PHYSICS_PT_cloth_collision"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "cloth_panel_enabled(context.cloth)", text: "", icon: "", args: "cloth_panel_enabled(context.cloth)" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_collision", text: "", icon: "", args: "(cloth, 'use_collision', text='')" },
            ],
            checks: &[], assignments: &[("cloth", "context.cloth.collision_settings"), ("self.layout.active", "cloth_panel_enabled(context.cloth)")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop_search", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth.use_collision and cloth_panel_enabled(md)", text: "", icon: "", args: "cloth.use_collision and cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "distance_min", text: "Distance", icon: "", args: "(cloth, 'distance_min', slider=True, text='Distance')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "impulse_clamp", text: "", icon: "", args: "(cloth, 'impulse_clamp')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_object_collisions", text: "Vertex Group", icon: "", args: "(cloth, 'vertex_group_object_collisions', ob, 'vertex_groups', text='Vertex Group')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "collection", text: "", icon: "", args: "(cloth, 'collection')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cloth", "context.cloth.collision_settings"), ("md", "context.cloth"), ("ob", "context.object"), ("layout.active", "cloth.use_collision and cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_self_collision", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Self Collisions",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth_collision", bl_options: &[],
        attrs: &[("bl_label", "Self Collisions"), ("bl_parent_id", "PHYSICS_PT_cloth_collision"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "self.layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "self.layout", target: "cloth_panel_enabled(context.cloth)", text: "", icon: "", args: "cloth_panel_enabled(context.cloth)" },
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_self_collision", text: "", icon: "", args: "(cloth, 'use_self_collision', text='')" },
            ],
            checks: &[], assignments: &[("cloth", "context.cloth.collision_settings"), ("self.layout.active", "cloth_panel_enabled(context.cloth)")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop", "flow.column", "col.prop_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth.use_self_collision and cloth_panel_enabled(md)", text: "", icon: "", args: "cloth.use_self_collision and cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "self_friction", text: "Friction", icon: "", args: "(cloth, 'self_friction', text='Friction')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "self_distance_min", text: "Distance", icon: "", args: "(cloth, 'self_distance_min', slider=True, text='Distance')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "self_impulse_clamp", text: "", icon: "", args: "(cloth, 'self_impulse_clamp')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_self_collisions", text: "Vertex Group", icon: "", args: "(cloth, 'vertex_group_self_collisions', ob, 'vertex_groups', text='Vertex Group')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cloth", "context.cloth.collision_settings"), ("md", "context.cloth"), ("ob", "context.object"), ("layout.active", "cloth.use_self_collision and cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_property_weights", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Property Weights",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Property Weights"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["cloth_panel_enabled", "layout.grid_flow", "flow.column", "col.prop_search", "col.prop", "col.prop", "col.separator", "flow.column", "col.prop_search", "col.prop", "col.separator", "flow.column", "col.prop_search", "col.prop", "col.separator", "flow.column", "col.prop_search", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cloth_panel_enabled(md)", text: "", icon: "", args: "cloth_panel_enabled(md)" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_structural_stiffness", text: "Structural Group", icon: "", args: "(cloth, 'vertex_group_structural_stiffness', ob, 'vertex_groups', text='Structural Group')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tension_stiffness_max", text: "Max Tension", icon: "", args: "(cloth, 'tension_stiffness_max', text='Max Tension')" },
                LayoutNode { kind: "prop", receiver: "col", target: "compression_stiffness_max", text: "Max Compression", icon: "", args: "(cloth, 'compression_stiffness_max', text='Max Compression')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_shear_stiffness", text: "Shear Group", icon: "", args: "(cloth, 'vertex_group_shear_stiffness', ob, 'vertex_groups', text='Shear Group')" },
                LayoutNode { kind: "prop", receiver: "col", target: "shear_stiffness_max", text: "Max Shearing", icon: "", args: "(cloth, 'shear_stiffness_max', text='Max Shearing')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_bending", text: "Bending Group", icon: "", args: "(cloth, 'vertex_group_bending', ob, 'vertex_groups', text='Bending Group')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bending_stiffness_max", text: "Max Bending", icon: "", args: "(cloth, 'bending_stiffness_max', text='Max Bending')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "vertex_group_shrink", text: "Shrinking Group", icon: "", args: "(cloth, 'vertex_group_shrink', ob, 'vertex_groups', text='Shrinking Group')" },
                LayoutNode { kind: "prop", receiver: "col", target: "shrink_max", text: "Max Shrinking", icon: "", args: "(cloth, 'shrink_max', text='Max Shrinking')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("md", "context.cloth"), ("ob", "context.object"), ("cloth", "context.cloth.settings"), ("layout.active", "cloth_panel_enabled(md)"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_cloth_field_weights", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Field Weights",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "PHYSICS_PT_cloth", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Field Weights"), ("bl_parent_id", "PHYSICS_PT_cloth"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["effector_weights_ui"],
            layout: &[],
            checks: &[], assignments: &[("cloth", "context.cloth.settings")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "cloth_panel_enabled", args: &["md"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("md.point_cache.is_baked", "Is False")], assignments: &[],
        returns: &["md.point_cache.is_baked is False"], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["CLOTH_PT_presets", "PHYSICS_PT_cloth", "PHYSICS_PT_cloth_physical_properties", "PHYSICS_PT_cloth_stiffness", "PHYSICS_PT_cloth_damping", "PHYSICS_PT_cloth_internal_springs", "PHYSICS_PT_cloth_pressure", "PHYSICS_PT_cloth_cache", "PHYSICS_PT_cloth_shape", "PHYSICS_PT_cloth_collision", "PHYSICS_PT_cloth_object_collision", "PHYSICS_PT_cloth_self_collision", "PHYSICS_PT_cloth_property_weights", "PHYSICS_PT_cloth_field_weights", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(CLOTH_PT_presets, PHYSICS_PT_cloth, PHYSICS_PT_cloth_physical_properties, PHYSICS_PT_cloth_stiffness, PHYSICS_PT_cloth_damping, PHYSICS_PT_cloth_internal_springs, PHYSICS_PT_cloth_pressure, PHYSICS_PT_cloth_cache, PHYSICS_PT_cloth_shape, PHYSICS_PT_cloth_collision, PHYSICS_PT_cloth_object_collision, PHYSICS_PT_cloth_self_collision, PHYSICS_PT_cloth_property_weights, PHYSICS_PT_cloth_field_weights)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 15); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CLOTH_PT_presets"); assert!(class_by_name("CLOTH_PT_presets").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_cloth.py"); assert_eq!(ORIGINAL_LINES, 524); }
}
