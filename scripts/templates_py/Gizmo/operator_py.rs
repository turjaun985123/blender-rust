//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/Gizmo/operator.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/Gizmo/operator.py";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: for/if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bmesh", "bpy.types: Operator, GizmoGroup", "bpy.props: FloatVectorProperty"];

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
        name: "SelectSideOfPlane", bases: &["Operator"],
        bl_idname: "mesh.select_side_of_plane", bl_label: "Select Side of Plane",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("bl_idname", "mesh.select_side_of_plane"), ("bl_label", "Select Side of Plane"), ("bl_options", "REGISTER,UNDO"), ("plane_co", ""), ("plane_no", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq EDIT_MESH")], assignments: &[],
            returns: &["context.mode Eq 'EDIT_MESH'"], control_flow: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            calls: &["self.properties.is_property_set", "self.properties.is_property_set", "rv3d.view_matrix.to_3x3", "view_inv[]", "self.execute", "wm.gizmo_group_type_ensure"],
            layout: &[],
            checks: &[("context.space_data.type", "Eq VIEW_3D"), ("context.space_data.type", "Eq VIEW_3D")], assignments: &[("self.plane_co", "context.scene.cursor.location"), ("rv3d", "context.space_data.region_3d"), ("view_inv", "rv3d.view_matrix.to_3x3()"), ("self.plane_no", "view_inv[]()"), ("wm", "context.window_manager")],
            returns: &["FINISHED"], control_flow: &["if"] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["main", "Vector", "Vector"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["FINISHED"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SelectSideOfPlaneGizmoGroup", bases: &["GizmoGroup"],
        bl_idname: "MESH_GGT_select_side_of_plane", bl_label: "Side of Plane Gizmo",
        bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["3D", "EXCLUDE_MODAL"],
        attrs: &[("bl_idname", "MESH_GGT_select_side_of_plane"), ("bl_label", "Side of Plane Gizmo"), ("bl_options", "3D,EXCLUDE_MODAL"), ("bl_region_type", "WINDOW"), ("bl_space_type", "VIEW_3D")],
        properties: &[],
        methods: &[
        MethodDef { name: "my_target_operator", args: &["context"], decorators: &["staticmethod"],
            calls: &["isinstance"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager"), ("op", "(wm.operators[USub(1)] if wm.operators else None)")],
            returns: &["op", ""], control_flow: &["if"] },
        MethodDef { name: "my_view_orientation", args: &["context"], decorators: &["staticmethod"],
            calls: &["rv3d.view_matrix.to_3x3", "view_inv.normalized"],
            layout: &[],
            checks: &[], assignments: &[("rv3d", "context.space_data.region_3d"), ("view_inv", "rv3d.view_matrix.to_3x3()")],
            returns: &["view_inv.normalized()"], control_flow: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["cls.my_target_operator", "wm.gizmo_group_type_unlink_delayed"],
            layout: &[],
            checks: &[("op", "Is ")], assignments: &[("op", "cls.my_target_operator()"), ("wm", "context.window_manager")],
            returns: &["False", "True"], control_flow: &["if"] },
        MethodDef { name: "setup", args: &["self", "context"], decorators: &[],
            calls: &["SelectSideOfPlaneGizmoGroup.my_target_operator", "SelectSideOfPlaneGizmoGroup.my_target_operator", "op.execute", "self.gizmos.new", "gz.target_set_handler", "SelectSideOfPlaneGizmoGroup.my_target_operator", "Vector", "BinOp", "BinOp", "no_a.angle_signed", "SelectSideOfPlaneGizmoGroup.my_target_operator", "Matrix.Rotation", "op.execute", "self.gizmos.new", "gz.target_set_handler"],
            layout: &[],
            checks: &[], assignments: &[("op", "SelectSideOfPlaneGizmoGroup.my_target_operator()"), ("op", "SelectSideOfPlaneGizmoGroup.my_target_operator()"), ("op.plane_co", "value"), ("gz", "self.gizmos.new()"), ("gz.use_draw_value", "True"), ("gz.color", "0.8,0.8,0.8"), ("gz.alpha", "0.5"), ("gz.color_highlight", "1.0,1.0,1.0"), ("gz.alpha_highlight", "1.0"), ("gz.scale_basis", "0.2"), ("self.gizmo_move", "gz"), ("op", "SelectSideOfPlaneGizmoGroup.my_target_operator()"), ("no_a", "self.gizmo_dial.matrix_basis.col[]"), ("no_b", "Vector()"), ("no_a", "BinOp()"), ("no_b", "BinOp()"), ("op", "SelectSideOfPlaneGizmoGroup.my_target_operator()"), ("matrix_rotate", "Matrix.Rotation()"), ("no", "(matrix_rotate MatMult self.gizmo_dial.matrix_basis.col[])"), ("op.plane_no", "no"), ("gz", "self.gizmos.new()"), ("gz.draw_options", "ANGLE_START_Y"), ("gz.use_draw_value", "True"), ("gz.color", "0.8,0.8,0.8"), ("gz.alpha", "0.5"), ("gz.color_highlight", "1.0,1.0,1.0"), ("gz.alpha_highlight", "1.0"), ("self.gizmo_dial", "gz")],
            returns: &["op.plane_co", "no_a.angle_signed(no_b)"], control_flow: &[] },
        MethodDef { name: "draw_prepare", args: &["self", "context"], decorators: &[],
            calls: &["self.my_view_orientation", "self.my_target_operator", "Vector", "Vector()", "Vector", "no_z.orthogonal", "no_z.cross", "matrix.identity", "BinOp", "no.project", "self.rotate_axis.cross", "matrix.identity"],
            layout: &[],
            checks: &[], assignments: &[("view_inv", "self.my_view_orientation()"), ("self.view_inv", "view_inv"), ("self.rotate_axis", "view_inv[]"), ("self.rotate_up", "view_inv[]"), ("op", "self.my_target_operator()"), ("co", "Vector()"), ("no", "Vector()()"), ("no_z", "no"), ("no_y", "no_z.orthogonal()"), ("no_x", "no_z.cross()"), ("matrix", "self.gizmo_move.matrix_basis"), ("matrix.col[]", "no_x"), ("matrix.col[]", "no_y"), ("matrix.col[]", "no_z"), ("no_z", "self.rotate_axis"), ("no_y", "BinOp()"), ("no_x", "self.rotate_axis.cross()"), ("matrix", "self.gizmo_dial.matrix_basis"), ("matrix.col[]", "no_x"), ("matrix.col[]", "no_y"), ("matrix.col[]", "no_z"), ("matrix.col[]", "co")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "main", args: &["context", "plane_co", "plane_no"], decorators: &[],
        calls: &["obj.matrix_world.copy", "bmesh.from_edit_mesh", "plane_no.dot", "plane_no.dot", "bm.select_flush_mode", "bmesh.update_edit_mesh"],
        layout: &[],
        checks: &[("Call", "Gt plane_dot")], assignments: &[("obj", "context.active_object"), ("matrix", "obj.matrix_world.copy()"), ("me", "obj.data"), ("bm", "bmesh.from_edit_mesh()"), ("plane_dot", "plane_no.dot()"), ("co", "(matrix MatMult v.co)"), ("v.select", "plane_no.dot(co) Gt plane_dot")],
        returns: &[], control_flow: &["for"] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["bpy.utils.register_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["reversed", "bpy.utils.unregister_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["SelectSideOfPlane", "SelectSideOfPlaneGizmoGroup", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(SelectSideOfPlane, SelectSideOfPlaneGizmoGroup)")];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SelectSideOfPlane"); assert!(class_by_name("SelectSideOfPlane").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
