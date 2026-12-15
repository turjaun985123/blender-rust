//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/Gizmo/custom_geometry.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/Gizmo/custom_geometry.py";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: for/if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Gizmo, GizmoGroup"];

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
        name: "MyCustomShapeWidget", bases: &["Gizmo"],
        bl_idname: "VIEW3D_GT_custom_shape_widget", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__slots__", "custom_shape,init_mouse_y,init_value"), ("bl_idname", "VIEW3D_GT_custom_shape_widget"), ("bl_target_properties", "({'id': 'offset', 'type': 'FLOAT', 'array_length': 1},)")],
        properties: &[],
        methods: &[
        MethodDef { name: "_update_offset_matrix", args: &["self"], decorators: &[],
            calls: &["self.target_get_value"],
            layout: &[],
            checks: &[], assignments: &[("self.matrix_offset.col[][]", "(self.target_get_value('offset') Div USub(10.0))")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self._update_offset_matrix", "self.draw_custom_shape"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_select", args: &["self", "context", "select_id"], decorators: &[],
            calls: &["self._update_offset_matrix", "self.draw_custom_shape"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "setup", args: &["self"], decorators: &[],
            calls: &["hasattr", "self.new_custom_shape"],
            layout: &[],
            checks: &[], assignments: &[("self.custom_shape", "self.new_custom_shape()")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            calls: &["self.target_get_value"],
            layout: &[],
            checks: &[], assignments: &[("self.init_mouse_y", "event.mouse_y"), ("self.init_value", "self.target_get_value()")],
            returns: &["RUNNING_MODAL"], control_flow: &[] },
        MethodDef { name: "exit", args: &["self", "context", "cancel"], decorators: &[],
            calls: &["context.area.header_text_set", "self.target_set_value"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "modal", args: &["self", "context", "event", "tweak"], decorators: &[],
            calls: &["round", "self.target_set_value", "context.area.header_text_set", "Constant"],
            layout: &[],
            checks: &[("Constant", "In tweak"), ("Constant", "In tweak")], assignments: &[("delta", "((event.mouse_y Sub self.init_mouse_y) Div 10.0)"), ("delta", "round()"), ("delta", "Div 10.0"), ("value", "(self.init_value Sub delta)")],
            returns: &["RUNNING_MODAL"], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "MyCustomShapeWidgetGroup", bases: &["GizmoGroup"],
        bl_idname: "OBJECT_GGT_light_test", bl_label: "Test Light Widget",
        bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["3D", "PERSISTENT"],
        attrs: &[("bl_idname", "OBJECT_GGT_light_test"), ("bl_label", "Test Light Widget"), ("bl_options", "3D,PERSISTENT"), ("bl_region_type", "WINDOW"), ("bl_space_type", "VIEW_3D")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq LIGHT")], assignments: &[("ob", "context.object")],
            returns: &["(ob And ob.type Eq 'LIGHT')"], control_flow: &[] },
        MethodDef { name: "setup", args: &["self", "context"], decorators: &[],
            calls: &["self.gizmos.new", "gz.target_set_prop"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("gz", "self.gizmos.new()"), ("gz.color", "1.0,0.5,1.0"), ("gz.alpha", "0.5"), ("gz.color_highlight", "1.0,1.0,1.0"), ("gz.alpha_highlight", "0.5"), ("gz.scale_basis", "0.1"), ("gz.use_draw_modal", "True"), ("self.energy_gizmo", "gz")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "refresh", args: &["self", "context"], decorators: &[],
            calls: &["ob.matrix_world.normalized"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("gz", "self.energy_gizmo"), ("gz.matrix_basis", "ob.matrix_world.normalized()")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["MyCustomShapeWidget", "MyCustomShapeWidgetGroup", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("custom_shape_verts", "((3.0, 1.0, -1.0), (2.0, 2.0, -1.0), (3.0, 3.0, -1.0), (1.0, 3.0, 1.0), (3.0, 3.0, -1.0), (1.0, 3.0, -1.0), (3.0, 3.0, 1.0), (3.0, 1.0, -1.0), (3.0, 3.0, -1.0), (2.0, 0.0, 1.0), (3.0, 1.0, -1.0), (3.0, 1.0, 1.0), (2.0, 0.0, -1.0), (2.0, 2.0, 1.0), (2.0, 2.0, -1.0), (2.0, 2.0, -1.0), (0.0, 2.0, 1.0),"), ("classes", "(MyCustomShapeWidget, MyCustomShapeWidgetGroup)")];
pub const SCRIPT_CALLS: &[&str] = &["bpy.utils.register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MyCustomShapeWidget"); assert!(class_by_name("MyCustomShapeWidget").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
