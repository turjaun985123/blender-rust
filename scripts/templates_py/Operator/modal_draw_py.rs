//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/Operator/modal_draw.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/Operator/modal_draw.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "blf", "gpu", "gpu_extras.batch: batch_for_shader"];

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
        name: "ModalDrawOperator", bases: &["bpy.types.Operator"],
        bl_idname: "view3d.modal_draw_operator", bl_label: "Simple Modal View3D Operator",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "view3d.modal_draw_operator"), ("bl_label", "Simple Modal View3D Operator")],
        properties: &[],
        methods: &[
        MethodDef { name: "modal", args: &["self", "context", "event"], decorators: &[],
            calls: &["context.area.tag_redraw", "self.mouse_path.append", "bpy.types.SpaceView3D.draw_handler_remove", "bpy.types.SpaceView3D.draw_handler_remove"],
            layout: &[],
            checks: &[("event.type", "Eq MOUSEMOVE"), ("event.type", "Eq LEFTMOUSE"), ("event.type", "In ESC,RIGHTMOUSE")], assignments: &[],
            returns: &["FINISHED", "CANCELLED", "RUNNING_MODAL"], control_flow: &["if"] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            calls: &["bpy.types.SpaceView3D.draw_handler_add", "context.window_manager.modal_handler_add", "self.report"],
            layout: &[],
            checks: &[("context.area.type", "Eq VIEW_3D")], assignments: &[("args", "(self, context)"), ("self._handle", "bpy.types.SpaceView3D.draw_handler_add()"), ("self.mouse_path", "")],
            returns: &["RUNNING_MODAL", "CANCELLED"], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_callback_px", args: &["self", "context"], decorators: &[],
        calls: &["print", "len", "blf.position", "blf.size", "blf.draw", "str", "len", "gpu.state.blend_set", "gpu.shader.from_builtin", "shader.uniform_float", "shader.uniform_float", "shader.uniform_float", "batch_for_shader", "batch.draw", "gpu.state.blend_set"],
        layout: &[],
        checks: &[], assignments: &[("font_id", "0"), ("shader", "gpu.shader.from_builtin()"), ("batch", "batch_for_shader()")],
        returns: &[], control_flow: &[] },
    MethodDef { name: "menu_func", args: &["self", "context"], decorators: &[],
        calls: &["self.layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "self.layout", target: "", text: "Modal Draw Operator", icon: "" }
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
pub const REGISTERED_CLASSES: &[&str] = &["ModalDrawOperator"];
pub const MENU_HOOKS: &[(&str, &str)] = &[("bpy.types.VIEW3D_MT_view.append", "menu_func"), ("self.mouse_path.append", "Tuple")];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 4); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ModalDrawOperator"); assert!(class_by_name("ModalDrawOperator").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
