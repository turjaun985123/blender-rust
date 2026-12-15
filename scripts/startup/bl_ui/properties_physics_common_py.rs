//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_physics_common.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_physics_common.py";
pub const ORIGINAL_LINES: u32 = 360;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy physics common objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts"];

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
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.object and context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "PHYSICS_PT_add", bases: &["PhysicButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_options", "HIDE_HEADER"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.operator", "col.operator", "physics_add", "row.prop", "physics_add", "physics_add", "flow.column", "physics_add", "physics_add", "physics_add_special", "physics_add_special"],
            layout: &[
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.forcefield_toggle", text: "Force Field", icon: "FORCE_FORCE", args: "('object.forcefield_toggle', text='Force Field', icon='FORCE_FORCE')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.forcefield_toggle", text: "Force Field", icon: "X", args: "('object.forcefield_toggle', text='Force Field', icon='X')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use", text: "", icon: "'HIDE_OFF' if obj.collision.use else 'HIDE_ON'", args: "(obj.collision, 'use', text='', icon='HIDE_OFF' if obj.collision.use else 'HIDE_ON')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("obj.field.type", "Eq 'NONE'"), ("obj.type", "Eq 'MESH'"), ("obj.type", "In {'MESH', 'LATTICE', 'CURVE', 'SURFACE', 'FONT'}"), ("obj.type", "Eq 'MESH'")], assignments: &[("layout", "self.layout"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("obj", "context.object"), ("col", "flow.column()"), ("row", "physics_add(col, context.collision, 'Collision', 'COLLISION', 'MOD_PHYSICS', False)"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if", "ifexp"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "physics_add", args: &["layout", "md", "name", "type", "typeicon", "toggles"], decorators: &[],
        calls: &["layout.row", "row.operator", "row.prop", "row.prop", "row.operator"],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:modifier", receiver: "row.operator('object.modifier_remove', text=name, text_ctxt=i18n_contexts.default, icon='X')", target: "md.name", text: "", icon: "", args: "md.name" },
            LayoutNode { kind: "operator", receiver: "row", target: "object.modifier_remove", text: "name", icon: "X", args: "('object.modifier_remove', text=name, text_ctxt=i18n_contexts.default, icon='X')" },
            LayoutNode { kind: "prop", receiver: "row", target: "show_viewport", text: "", icon: "", args: "(md, 'show_viewport', text='')" },
            LayoutNode { kind: "prop", receiver: "row", target: "show_render", text: "", icon: "", args: "(md, 'show_render', text='')" },
            LayoutNode { kind: "set:type", receiver: "row.operator('object.modifier_add', text=name, text_ctxt=i18n_contexts.default, icon=typeicon)", target: "type", text: "", icon: "", args: "type" },
            LayoutNode { kind: "operator", receiver: "row", target: "object.modifier_add", text: "name", icon: "typeicon", args: "('object.modifier_add', text=name, text_ctxt=i18n_contexts.default, icon=typeicon)" },
        ],
        checks: &[], assignments: &[("row", "layout.row(align=True)"), ("row.operator('object.modifier_remove', text=name, text_ctxt=i18n_contexts.default, icon='X').modifier", "md.name"), ("row.operator('object.modifier_add', text=name, text_ctxt=i18n_contexts.default, icon=typeicon).type", "type")],
        returns: &["row", "None"], control_flow: &["if"] },
    MethodDef { name: "physics_add_special", args: &["layout", "data", "name", "addop", "removeop", "typeicon"], decorators: &[],
        calls: &["layout.row", "row.operator", "row.operator"],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "operator", receiver: "row", target: "removeop", text: "name", icon: "X", args: "(removeop, text=name, text_ctxt=i18n_contexts.default, icon='X')" },
            LayoutNode { kind: "operator", receiver: "row", target: "addop", text: "name", icon: "typeicon", args: "(addop, text=name, text_ctxt=i18n_contexts.default, icon=typeicon)" },
        ],
        checks: &[], assignments: &[("row", "layout.row(align=True)")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "point_cache_ui", args: &["self", "cache", "enabled", "cachetype"], decorators: &[],
        calls: &["layout.context_pointer_set", "layout.row", "row.template_list", "row.column", "col.operator", "col.operator", "layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.label", "layout.column", "col.label", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.label", "layout.column", "col.label", "layout.grid_flow", "flow.column", "col.prop", "col.column", "subcol.prop", "layout.column", "col.separator", "col.label", "layout.separator", "layout.grid_flow", "flow.column", "col.operator", "col.operator", "col.operator", "col.row", "sub.operator", "col.column", "sub.operator", "flow.column", "col.operator", "col.operator", "col.operator"],
        layout: &[
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "context_pointer_set", receiver: "layout", target: "point_cache", text: "", icon: "", args: "('point_cache', cache)" },
            LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "template_list", receiver: "row", target: "'UI_UL_list'", text: "", icon: "", args: "('UI_UL_list', 'point_caches', cache, 'point_caches', cache.point_caches, 'active_index', rows=1)" },
            LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.add", text: "", icon: "ADD", args: "('ptcache.add', icon='ADD', text='')" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.remove", text: "", icon: "REMOVE", args: "('ptcache.remove', icon='REMOVE', text='')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_external", text: "", icon: "", args: "(cache, 'use_external')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "index", text: "Index", icon: "", args: "(cache, 'index', text='Index')" },
            LayoutNode { kind: "prop", receiver: "col", target: "filepath", text: "Path", icon: "", args: "(cache, 'filepath', text='Path')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "label", receiver: "col", target: "", text: "cache_info", icon: "", args: "(text=cache_info)" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "label", receiver: "col", target: "", text: "Cache is disabled until the file is saved", icon: "", args: "(text='Cache is disabled until the file is saved')" },
            LayoutNode { kind: "set:enabled", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:enabled", receiver: "col", target: "enabled", text: "", icon: "", args: "enabled" },
            LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "Simulation Start", icon: "", args: "(cache, 'frame_start', text='Simulation Start')" },
            LayoutNode { kind: "prop", receiver: "col", target: "frame_end", text: "", icon: "", args: "(cache, 'frame_end')" },
            LayoutNode { kind: "prop", receiver: "col", target: "frame_step", text: "", icon: "", args: "(cache, 'frame_step')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "label", receiver: "col", target: "", text: "cache_info", icon: "", args: "(text=cache_info)" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "label", receiver: "col", target: "", text: "Options are disabled until the file is saved", icon: "", args: "(text='Options are disabled until the file is saved')" },
            LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
            LayoutNode { kind: "set:enabled", receiver: "flow", target: "enabled and is_saved", text: "", icon: "", args: "enabled and is_saved" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_disk_cache", text: "", icon: "", args: "(cache, 'use_disk_cache')" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:active", receiver: "subcol", target: "cache.use_disk_cache", text: "", icon: "", args: "cache.use_disk_cache" },
            LayoutNode { kind: "prop", receiver: "subcol", target: "use_library_path", text: "Use Library Path", icon: "", args: "(cache, 'use_library_path', text='Use Library Path')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
            LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "label", receiver: "col", target: "", text: "Linked object baking requires Disk Cache to be enabled", icon: "", args: "(text='Linked object baking requires Disk Cache to be enabled')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:active", receiver: "col", target: "can_bake", text: "", icon: "", args: "can_bake" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.bake", text: "Bake (Disk Cache mandatory)", icon: "STATUS_ERROR", args: "('ptcache.bake', icon='STATUS_ERROR', text='Bake (Disk Cache mandatory)')" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.free_bake", text: "Delete Bake", icon: "", args: "('ptcache.free_bake', text='Delete Bake')" },
            LayoutNode { kind: "set:bake", receiver: "col.operator('ptcache.bake', text='Bake')", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.bake", text: "Bake", icon: "", args: "('ptcache.bake', text='Bake')" },
            LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:enabled", receiver: "sub", target: "enabled", text: "", icon: "", args: "enabled" },
            LayoutNode { kind: "set:bake", receiver: "sub.operator('ptcache.bake', text='Calculate to Frame')", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "operator", receiver: "sub", target: "ptcache.bake", text: "Calculate to Frame", icon: "", args: "('ptcache.bake', text='Calculate to Frame')" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:enabled", receiver: "sub", target: "enabled", text: "", icon: "", args: "enabled" },
            LayoutNode { kind: "operator", receiver: "sub", target: "ptcache.bake_from_cache", text: "Current Cache to Bake", icon: "", args: "('ptcache.bake_from_cache', text='Current Cache to Bake')" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:bake", receiver: "col.operator('ptcache.bake_all', text='Bake All Physics')", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.bake_all", text: "Bake All Physics", icon: "", args: "('ptcache.bake_all', text='Bake All Physics')" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.free_bake_all", text: "Delete All Bakes", icon: "", args: "('ptcache.free_bake_all', text='Delete All Bakes')" },
            LayoutNode { kind: "set:bake", receiver: "col.operator('ptcache.bake_all', text='Update All to Frame')", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "operator", receiver: "col", target: "ptcache.bake_all", text: "Update All to Frame", icon: "", args: "('ptcache.bake_all', text='Update All to Frame')" },
        ],
        checks: &[("cache.id_data.override_library", "IsNot None"), ("cachetype", "Eq 'RIGID_BODY'"), ("cachetype", "In {'PSYS', 'HAIR'}"), ("cachetype", "Eq 'DYNAMIC_PAINT'"), ("cachetype", "NotIn {'PSYS', 'DYNAMIC_PAINT'}"), ("cachetype", "NotIn {'CLOTH', 'DYNAMIC_PAINT', 'RIGID_BODY'}"), ("cachetype", "NotIn {'DYNAMIC_PAINT', 'RIGID_BODY'}"), ("cache.is_baked", "Is True")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("is_saved", "bpy.data.is_saved"), ("is_liboverride", "cache.id_data.override_library is not None"), ("layout.use_property_decorate", "False"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("col", "layout.column()"), ("col", "layout.column()"), ("cache_info", "cache.info"), ("col", "layout.column()"), ("col.alignment", "'RIGHT'"), ("col", "layout.column(align=True)"), ("col.alignment", "'RIGHT'"), ("layout.enabled", "False"), ("col", "layout.column(align=True)"), ("col.enabled", "enabled"), ("cache_info", "cache.info"), ("col", "layout.column(align=True)"), ("col.alignment", "'RIGHT'"), ("can_bake", "True"), ("col", "layout.column(align=True)"), ("col.alignment", "'RIGHT'"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("flow.enabled", "enabled and is_saved"), ("col", "flow.column(align=True)"), ("subcol", "col.column()"), ("subcol.active", "cache.use_disk_cache"), ("can_bake", "False"), ("col", "layout.column(align=True)"), ("col.alignment", "'RIGHT'"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)"), ("col", "flow.column()"), ("col.active", "can_bake"), ("col.operator('ptcache.bake', text='Bake').bake", "True"), ("sub", "col.row()"), ("sub.enabled", "enabled"), ("sub.operator('ptcache.bake', text='Calculate to Frame').bake", "False"), ("sub", "col.column()"), ("sub.enabled", "enabled"), ("col", "flow.column()"), ("col.operator('ptcache.bake_all', text='Bake All Physics').bake", "True"), ("col.operator('ptcache.bake_all', text='Update All to Frame').bake", "False")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "effector_weights_ui", args: &["self", "weights", "weight_type"], decorators: &[],
        calls: &["layout.prop", "layout.grid_flow", "flow.column", "col.prop", "col.prop", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop", "col.prop", "col.prop", "flow.column", "col.prop", "col.prop", "col.prop"],
        layout: &[
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "prop", receiver: "layout", target: "collection", text: "", icon: "", args: "(weights, 'collection')" },
            LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "gravity", text: "", icon: "", args: "(weights, 'gravity', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "all", text: "", icon: "", args: "(weights, 'all', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "force", text: "", icon: "", args: "(weights, 'force', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "vortex", text: "", icon: "", args: "(weights, 'vortex', slider=True)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "magnetic", text: "", icon: "", args: "(weights, 'magnetic', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "harmonic", text: "", icon: "", args: "(weights, 'harmonic', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "charge", text: "", icon: "", args: "(weights, 'charge', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "lennardjones", text: "", icon: "", args: "(weights, 'lennardjones', slider=True)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "wind", text: "", icon: "", args: "(weights, 'wind', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "curve_guide", text: "", icon: "", args: "(weights, 'curve_guide', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "texture", text: "", icon: "", args: "(weights, 'texture', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "smokeflow", text: "", icon: "", args: "(weights, 'smokeflow', slider=True)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "turbulence", text: "", icon: "", args: "(weights, 'turbulence', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "drag", text: "", icon: "", args: "(weights, 'drag', slider=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "boid", text: "", icon: "", args: "(weights, 'boid', slider=True)" },
        ],
        checks: &[("weight_type", "NotEq 'FLUID'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()"), ("col", "flow.column()")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "basic_force_field_settings_ui", args: &["self", "field"], decorators: &[],
        calls: &["layout.grid_flow", "flow.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "flow.column", "col.column", "sub.prop", "sub.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
        layout: &[
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "linear_drag", text: "Linear", icon: "", args: "(field, 'linear_drag', text='Linear')" },
            LayoutNode { kind: "prop", receiver: "col", target: "strength", text: "", icon: "", args: "(field, 'strength')" },
            LayoutNode { kind: "prop", receiver: "col", target: "size", text: "", icon: "", args: "(field, 'size')" },
            LayoutNode { kind: "prop", receiver: "col", target: "flow", text: "", icon: "", args: "(field, 'flow')" },
            LayoutNode { kind: "prop", receiver: "col", target: "harmonic_damping", text: "Damping", icon: "", args: "(field, 'harmonic_damping', text='Damping')" },
            LayoutNode { kind: "prop", receiver: "col", target: "rest_length", text: "", icon: "", args: "(field, 'rest_length')" },
            LayoutNode { kind: "prop", receiver: "col", target: "inflow", text: "", icon: "", args: "(field, 'inflow')" },
            LayoutNode { kind: "prop", receiver: "col", target: "quadratic_drag", text: "Quadratic", icon: "", args: "(field, 'quadratic_drag', text='Quadratic')" },
            LayoutNode { kind: "prop", receiver: "col", target: "flow", text: "", icon: "", args: "(field, 'flow')" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(heading='Affect')" },
            LayoutNode { kind: "prop", receiver: "sub", target: "apply_to_location", text: "Location", icon: "", args: "(field, 'apply_to_location', text='Location')" },
            LayoutNode { kind: "prop", receiver: "sub", target: "apply_to_rotation", text: "Rotation", icon: "", args: "(field, 'apply_to_rotation', text='Rotation')" },
            LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "sub", target: "noise", text: "Noise Amount", icon: "", args: "(field, 'noise', text='Noise Amount')" },
            LayoutNode { kind: "prop", receiver: "sub", target: "seed", text: "Seed", icon: "", args: "(field, 'seed', text='Seed')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_global_coords", text: "Global", icon: "", args: "(field, 'use_global_coords', text='Global')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_multiple_springs", text: "", icon: "", args: "(field, 'use_multiple_springs')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_gravity_falloff", text: "Gravitation", icon: "", args: "(field, 'use_gravity_falloff', text='Gravitation')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_absorption", text: "", icon: "", args: "(field, 'use_absorption')" },
            LayoutNode { kind: "prop", receiver: "col", target: "wind_factor", text: "", icon: "", args: "(field, 'wind_factor')" },
        ],
        checks: &[("field.type", "Eq 'NONE'"), ("field.type", "Eq 'DRAG'"), ("field.type", "Eq 'TURBULENCE'"), ("field.type", "Eq 'HARMONIC'"), ("field.type", "Eq 'VORTEX'"), ("field.shape", "NotEq 'POINT'"), ("field.type", "Eq 'DRAG'"), ("field.type", "Eq 'TURBULENCE'"), ("field.type", "Eq 'HARMONIC'"), ("field.type", "Eq 'FORCE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=True)"), ("col", "flow.column()"), ("sub", "col.column(heading='Affect')"), ("col", "flow.column()"), ("sub", "col.column(align=True)")],
        returns: &[""], control_flow: &["if"] },
    MethodDef { name: "basic_force_field_falloff_ui", args: &["self", "field"], decorators: &[],
        calls: &["layout.column", "col.prop", "col.prop", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator"],
        layout: &[
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "z_direction", text: "", icon: "", args: "(field, 'z_direction')" },
            LayoutNode { kind: "prop", receiver: "col", target: "falloff_power", text: "Power", icon: "", args: "(field, 'falloff_power', text='Power', text_ctxt=i18n_contexts.id_particlesettings)" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Min Distance')" },
            LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "sub", target: "use_min_distance", text: "", icon: "", args: "(field, 'use_min_distance', text='')" },
            LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_min_distance", text: "", icon: "", args: "field.use_min_distance" },
            LayoutNode { kind: "prop", receiver: "sub", target: "distance_min", text: "", icon: "", args: "(field, 'distance_min', text='')" },
            LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(field, 'distance_min')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Max Distance')" },
            LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
            LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "sub", target: "use_max_distance", text: "", icon: "", args: "(field, 'use_max_distance', text='')" },
            LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:active", receiver: "sub", target: "field.use_max_distance", text: "", icon: "", args: "field.use_max_distance" },
            LayoutNode { kind: "prop", receiver: "sub", target: "distance_max", text: "", icon: "", args: "(field, 'distance_max', text='')" },
            LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(field, 'distance_max')" },
        ],
        checks: &[("field.type", "Eq 'NONE'")], assignments: &[("layout", "self.layout"), ("col", "layout.column()"), ("col", "layout.column(align=False, heading='Min Distance')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "field.use_min_distance"), ("col", "layout.column(align=False, heading='Max Distance')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "field.use_max_distance")],
        returns: &[""], control_flow: &["if"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PHYSICS_PT_add", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PHYSICS_PT_add,)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 6); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PhysicButtonsPanel"); assert!(class_by_name("PhysicButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_physics_common.py"); assert_eq!(ORIGINAL_LINES, 360); }
}
