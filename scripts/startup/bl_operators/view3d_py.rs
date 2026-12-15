//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/view3d.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/view3d.py";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator, FileHandler", "bpy.props: BoolProperty, EnumProperty", "VIEW3D_OT_edit_mesh_extrude_individual_move.execute: bpy_extras.object_utils: object_report_if_active_shape_key_is_locked", "VIEW3D_OT_edit_mesh_extrude_move.extrude_region: bpy_extras.object_utils: object_report_if_active_shape_key_is_locked", "VIEW3D_OT_edit_mesh_extrude_manifold_normal.execute: bpy_extras.object_utils: object_report_if_active_shape_key_is_locked"];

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
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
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

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "VIEW3D_OT_edit_mesh_extrude_individual_move", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "view3d.edit_mesh_extrude_individual_move", bl_label: "Extrude Individual and Move", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Extrude each individual face separately along local normals"), ("bl_label", "'Extrude Individual and Move'"), ("bl_idname", "'view3d.edit_mesh_extrude_individual_move'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["object_report_if_active_shape_key_is_locked", "bpy.ops.mesh.extrude_region_move", "bpy.ops.mesh.extrude_faces_move", "bpy.ops.mesh.extrude_edges_move", "bpy.ops.mesh.extrude_vertices_move"],
            layout: &[],
            checks: &[("if", "object_report_if_active_shape_key_is_locked(ob, self)"), ("if", "select_mode[2] and totface == 1"), ("totface", "Eq 1"), ("if", "select_mode[2] and totface > 1"), ("totface", "Gt 1"), ("if", "select_mode[1] and totedge >= 1"), ("totedge", "GtE 1")], assignments: &[("ob", "context.object"), ("mesh", "ob.data"), ("select_mode", "context.tool_settings.mesh_select_mode"), ("totface", "mesh.total_face_sel"), ("totedge", "mesh.total_edge_sel")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["self.execute"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["self.execute(context)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_OT_edit_mesh_extrude_move", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "view3d.edit_mesh_extrude_move_normal", bl_label: "Extrude and Move on Normals", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Extrude region together along the average normal"), ("bl_label", "'Extrude and Move on Normals'"), ("bl_idname", "'view3d.edit_mesh_extrude_move_normal'"), ("dissolve_and_intersect", "BoolProperty(name='Dissolve and Intersect', default=False, description='Dissolves adjacent faces and intersects new geometry')")],
        properties: &[PropertyDef { name: "dissolve_and_intersect", kind: "BoolProperty", args: &[("name", "'Dissolve and Intersect'"), ("default", "False"), ("description", "'Dissolves adjacent faces and intersects new geometry'")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "extrude_region", args: &["operator", "context", "use_vert_normals", "dissolve_and_intersect"], decorators: &["staticmethod"],
            calls: &["object_report_if_active_shape_key_is_locked", "bpy.ops.mesh.extrude_region_shrink_fatten", "bpy.ops.mesh.extrude_manifold", "bpy.ops.mesh.extrude_region_move", "bpy.ops.mesh.extrude_region_move", "bpy.ops.mesh.extrude_region_move"],
            layout: &[],
            checks: &[("if", "object_report_if_active_shape_key_is_locked(ob, operator)"), ("totface", "GtE 1"), ("if", "use_vert_normals"), ("if", "dissolve_and_intersect"), ("totedge", "Eq 1")], assignments: &[("ob", "context.object"), ("mesh", "ob.data"), ("totface", "mesh.total_face_sel"), ("totedge", "mesh.total_edge_sel")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["VIEW3D_OT_edit_mesh_extrude_move.extrude_region"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["VIEW3D_OT_edit_mesh_extrude_move.extrude_region(self, context, False, self.dissolve_and_intersect)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["self.execute"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["self.execute(context)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_OT_edit_mesh_extrude_shrink_fatten", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "view3d.edit_mesh_extrude_move_shrink_fatten", bl_label: "Extrude and Move on Individual Normals", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Extrude region together along local normals"), ("bl_label", "'Extrude and Move on Individual Normals'"), ("bl_idname", "'view3d.edit_mesh_extrude_move_shrink_fatten'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["VIEW3D_OT_edit_mesh_extrude_move.extrude_region"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["VIEW3D_OT_edit_mesh_extrude_move.extrude_region(self, context, True, False)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["self.execute"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["self.execute(context)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_OT_edit_mesh_extrude_manifold_normal", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "view3d.edit_mesh_extrude_manifold_normal", bl_label: "Extrude Manifold Along Normals", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Extrude manifold region along normals"), ("bl_label", "'Extrude Manifold Along Normals'"), ("bl_idname", "'view3d.edit_mesh_extrude_manifold_normal'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["object_report_if_active_shape_key_is_locked", "bpy.ops.mesh.extrude_manifold"],
            layout: &[],
            checks: &[("if", "object_report_if_active_shape_key_is_locked(context.object, self)")], assignments: &[],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["self.execute"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["self.execute(context)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_OT_transform_gizmo_set", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "view3d.transform_gizmo_set", bl_label: "Transform Gizmo Set", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Set the current transform gizmo"), ("bl_label", "'Transform Gizmo Set'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("bl_idname", "'view3d.transform_gizmo_set'"), ("extend", "BoolProperty(name='Extend', default=False)"), ("type", "EnumProperty(name='Type', items=(('TRANSLATE', 'Move', ''), ('ROTATE', 'Rotate', ''), ('SCALE', 'Scale', '')), options={'ENUM_FLAG'})")],
        properties: &[PropertyDef { name: "extend", kind: "BoolProperty", args: &[("name", "'Extend'"), ("default", "False")] }, PropertyDef { name: "type", kind: "EnumProperty", args: &[("name", "'Type'"), ("items", "(('TRANSLATE', 'Move', ''), ('ROTATE', 'Rotate', ''), ('SCALE', 'Scale', ''))"), ("options", "{'ENUM_FLAG'}")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("area.type", "Eq 'VIEW_3D'")], assignments: &[("area", "context.area")],
            returns: &["area and area.type == 'VIEW_3D'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["tuple", "('TRANSLATE', 'ROTATE', 'SCALE').index", "setattr", "setattr"],
            layout: &[],
            checks: &[("if", "self.extend"), ("attr", "In attr_active"), ("attr", "In attr_active")], assignments: &[("space_data", "context.space_data"), ("space_data.show_gizmo", "True"), ("attrs", "('show_gizmo_object_translate', 'show_gizmo_object_rotate', 'show_gizmo_object_scale')"), ("attr_active", "tuple((attrs[('TRANSLATE', 'ROTATE', 'SCALE').index(t)] for t in self.type))"), ("for attr", "attrs"), ("for attr", "attrs")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "for", "if", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            calls: &["self.properties.is_property_set", "self.execute"],
            layout: &[],
            checks: &[("if", "not self.properties.is_property_set('extend')")], assignments: &[("self.extend", "event.shift")],
            returns: &["self.execute(context)"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_FH_empty_image", bases: &["FileHandler"], decorators: &[],
        keywords: &[],
        bl_idname: "VIEW3D_FH_empty_image", bl_label: "Add empty image", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'VIEW3D_FH_empty_image'"), ("bl_label", "'Add empty image'"), ("bl_import_operator", "'OBJECT_OT_empty_image_add'"), ("bl_file_extensions", "bl_file_extensions_image_and_movie")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_drop", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("if", "not context.space_data or context.space_data.type != 'VIEW_3D'"), ("context.space_data.type", "NotEq 'VIEW_3D'"), ("rv3d.view_perspective", "Eq 'PERSP'"), ("rv3d.view_perspective", "Eq 'ORTHO'")], assignments: &[("rv3d", "context.space_data.region_3d")],
            returns: &["False", "rv3d.view_perspective == 'PERSP' or rv3d.view_perspective == 'ORTHO'"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_FH_camera_background_image", bases: &["FileHandler"], decorators: &[],
        keywords: &[],
        bl_idname: "VIEW3D_FH_camera_background_image", bl_label: "Add camera background image", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'VIEW3D_FH_camera_background_image'"), ("bl_label", "'Add camera background image'"), ("bl_import_operator", "'VIEW3D_OT_camera_background_image_add'"), ("bl_file_extensions", "bl_file_extensions_image_and_movie")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_drop", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("if", "not context.space_data or context.space_data.type != 'VIEW_3D'"), ("context.space_data.type", "NotEq 'VIEW_3D'"), ("rv3d.view_perspective", "Eq 'CAMERA'")], assignments: &[("rv3d", "context.space_data.region_3d")],
            returns: &["False", "rv3d.view_perspective == 'CAMERA'"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_FH_vdb_volume", bases: &["FileHandler"], decorators: &[],
        keywords: &[],
        bl_idname: "VIEW3D_FH_vdb_volume", bl_label: "OpenVDB volume", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'VIEW3D_FH_vdb_volume'"), ("bl_label", "'OpenVDB volume'"), ("bl_import_operator", "'OBJECT_OT_volume_import'"), ("bl_file_extensions", "'.vdb'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_drop", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.space_data.type", "Eq 'VIEW_3D'")], assignments: &[],
            returns: &["context.space_data and context.space_data.type == 'VIEW_3D'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["VIEW3D_OT_edit_mesh_extrude_individual_move", "VIEW3D_OT_edit_mesh_extrude_move", "VIEW3D_OT_edit_mesh_extrude_shrink_fatten", "VIEW3D_OT_edit_mesh_extrude_manifold_normal", "VIEW3D_OT_transform_gizmo_set", "VIEW3D_FH_camera_background_image", "VIEW3D_FH_empty_image", "VIEW3D_FH_vdb_volume"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("bl_file_extensions_image_and_movie", "';'.join((*bpy.path.extensions_image, *bpy.path.extensions_movie))"), ("classes", "(VIEW3D_OT_edit_mesh_extrude_individual_move, VIEW3D_OT_edit_mesh_extrude_move, VIEW3D_OT_edit_mesh_extrude_shrink_fatten, VIEW3D_OT_edit_mesh_extrude_manifold_normal, VIEW3D_OT_transform_gizmo_set, VIEW3D_FH_camera_background_image, VIEW3D_FH_empty_image, VIEW3D_FH_vdb_volume)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator, FileHandler"), ("import", "from bpy.props import BoolProperty, EnumProperty"), ("assign", "bl_file_extensions_image_and_movie"), ("class", "VIEW3D_OT_edit_mesh_extrude_individual_move"), ("class", "VIEW3D_OT_edit_mesh_extrude_move"), ("class", "VIEW3D_OT_edit_mesh_extrude_shrink_fatten"), ("class", "VIEW3D_OT_edit_mesh_extrude_manifold_normal"), ("class", "VIEW3D_OT_transform_gizmo_set"), ("class", "VIEW3D_FH_empty_image"), ("class", "VIEW3D_FH_camera_background_image"), ("class", "VIEW3D_FH_vdb_volume"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 8); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "VIEW3D_OT_edit_mesh_extrude_individual_move"); assert!(class_by_name("VIEW3D_OT_edit_mesh_extrude_individual_move").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "VIEW3D_FH_vdb_volume"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 3); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 8); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/view3d.py"); assert_eq!(ORIGINAL_LINES, 316); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
