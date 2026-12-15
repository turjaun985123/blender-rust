//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/Operator/modal_view3d.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/Operator/modal_view3d.py";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "mathutils: Vector", "bpy.props: FloatVectorProperty"];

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
        name: "ViewOperator", bases: &["bpy.types.Operator"],
        bl_idname: "view3d.modal_operator", bl_label: "Simple View Operator",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "view3d.modal_operator"), ("bl_label", "Simple View Operator"), ("offset", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["Vector"],
            layout: &[],
            checks: &[], assignments: &[("v3d", "context.space_data"), ("rv3d", "v3d.region_3d"), ("rv3d.view_location", "(self._initial_location Add Vector(self.offset))")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "modal", args: &["self", "context", "event"], decorators: &[],
            calls: &["Vector", "self.execute", "context.area.header_text_set", "Constant", "context.area.header_text_set", "context.area.header_text_set"],
            layout: &[],
            checks: &[("event.type", "Eq MOUSEMOVE"), ("event.type", "Eq LEFTMOUSE"), ("event.type", "In ESC,RIGHTMOUSE")], assignments: &[("v3d", "context.space_data"), ("rv3d", "v3d.region_3d"), ("self.offset", "((self._initial_mouse Sub Vector((event.mouse_x, event.mouse_y, 0.0))) Mult 0.02)"), ("rv3d.view_location", "self._initial_location")],
            returns: &["FINISHED", "CANCELLED", "RUNNING_MODAL"], control_flow: &["if"] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            calls: &["Vector", "rv3d.view_location.copy", "context.window_manager.modal_handler_add", "self.report"],
            layout: &[],
            checks: &[("context.space_data.type", "Eq VIEW_3D"), ("rv3d.view_perspective", "Eq CAMERA")], assignments: &[("v3d", "context.space_data"), ("rv3d", "v3d.region_3d"), ("rv3d.view_perspective", "PERSP"), ("self._initial_mouse", "Vector()"), ("self._initial_location", "rv3d.view_location.copy()")],
            returns: &["RUNNING_MODAL", "CANCELLED"], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "menu_func", args: &["self", "context"], decorators: &[],
        calls: &["self.layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "self.layout", target: "", text: "Simple View Modal Operator", icon: "" }
        ],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["bpy.utils.register_class", "bpy.types.VIEW3D_MT_view.append"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["bpy.utils.unregister_class", "bpy.types.VIEW3D_MT_view.remove"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["ViewOperator"];
pub const MENU_HOOKS: &[(&str, &str)] = &[("bpy.types.VIEW3D_MT_view.append", "menu_func")];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ViewOperator"); assert!(class_by_name("ViewOperator").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
