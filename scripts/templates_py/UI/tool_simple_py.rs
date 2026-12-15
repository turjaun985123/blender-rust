//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/UI/tool_simple.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/UI/tool_simple.py";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: WorkSpaceTool"];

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
        name: "MyTool", bases: &["WorkSpaceTool"],
        bl_idname: "my_template.my_circle_select", bl_label: "My Circle Select",
        bl_space_type: "VIEW_3D", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_context_mode", "OBJECT"), ("bl_description", "This is a tooltip\nwith multiple lines"), ("bl_icon", "ops.generic.select_circle"), ("bl_idname", "my_template.my_circle_select"), ("bl_keymap", "(('view3d.select_circle', {'type': 'LEFTMOUSE', 'value': 'PRESS'}, {'properties': [('wait_for_input', False)]}), ('view3d.select_circle', {'type': 'LEFTMOUSE', 'value': 'PRESS', 'ctrl': True}, {'properties': [('mode', 'SUB'), ('wait_for_input', False)]}))"), ("bl_label", "My Circle Select"), ("bl_space_type", "VIEW_3D"), ("bl_widget", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["context", "layout", "tool"], decorators: &[],
            calls: &["tool.operator_properties", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "mode", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "radius", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("props", "tool.operator_properties()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MyOtherTool", bases: &["WorkSpaceTool"],
        bl_idname: "my_template.my_other_select", bl_label: "My Lasso Tool Select",
        bl_space_type: "VIEW_3D", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_context_mode", "OBJECT"), ("bl_description", "This is a tooltip\nwith multiple lines"), ("bl_icon", "ops.generic.select_lasso"), ("bl_idname", "my_template.my_other_select"), ("bl_keymap", "(('view3d.select_lasso', {'type': 'LEFTMOUSE', 'value': 'PRESS'}, None), ('view3d.select_lasso', {'type': 'LEFTMOUSE', 'value': 'PRESS', 'ctrl': True}, {'properties': [('mode', 'SUB')]}))"), ("bl_label", "My Lasso Tool Select"), ("bl_space_type", "VIEW_3D"), ("bl_widget", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["context", "layout", "tool"], decorators: &[],
            calls: &["tool.operator_properties", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "mode", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("props", "tool.operator_properties()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MyWidgetTool", bases: &["WorkSpaceTool"],
        bl_idname: "my_template.my_gizmo_translate", bl_label: "My Gizmo Tool",
        bl_space_type: "VIEW_3D", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_context_mode", "OBJECT"), ("bl_description", "Short description"), ("bl_icon", "ops.transform.transform"), ("bl_idname", "my_template.my_gizmo_translate"), ("bl_keymap", "(('transform.transform', {'type': 'LEFTMOUSE', 'value': 'PRESS'}, None),)"), ("bl_label", "My Gizmo Tool"), ("bl_space_type", "VIEW_3D"), ("bl_widget", "VIEW3D_GGT_tool_generic_handle_free"), ("bl_widget_properties", "[('radius', 75.0), ('backdrop_fill_alpha', 0.0)]")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["context", "layout", "tool"], decorators: &[],
            calls: &["tool.operator_properties", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "mode", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("props", "tool.operator_properties()")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["bpy.utils.register_tool", "bpy.utils.register_tool", "bpy.utils.register_tool"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["bpy.utils.unregister_tool", "bpy.utils.unregister_tool", "bpy.utils.unregister_tool"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MyTool"); assert!(class_by_name("MyTool").is_some()); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
