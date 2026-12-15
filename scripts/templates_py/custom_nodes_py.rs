//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/custom_nodes.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/custom_nodes.py";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: for/if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: NodeTree, Node, NodeSocket, NodeTreeInterfaceSocket", "bl_ui: node_add_menu"];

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
        name: "MyCustomTree", bases: &["NodeTree"],
        bl_idname: "CustomTreeType", bl_label: "Custom Node Tree",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_icon", "NODETREE"), ("bl_idname", "CustomTreeType"), ("bl_label", "Custom Node Tree")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "MyCustomSocket", bases: &["NodeSocket"],
        bl_idname: "CustomSocketType", bl_label: "Custom Node Socket",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "CustomSocketType"), ("bl_label", "Custom Node Socket"), ("input_value", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context", "layout", "node", "text"], decorators: &[],
            calls: &["layout.label", "layout.prop"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "text", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "input_value", text: "text", icon: "" }
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw_color_simple", args: &["cls"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["1.0,0.4,0.216,0.5"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MyCustomInterfaceSocket", bases: &["NodeTreeInterfaceSocket"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_socket_idname", "CustomSocketType"), ("default_value", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context", "layout"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "default_value", text: "", icon: "" }
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "init_socket", args: &["self", "node", "socket", "data_path"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("socket.input_value", "self.default_value")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "from_socket", args: &["self", "node", "socket"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("self.default_value", "socket.input_value")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MyCustomTreeNode", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "ntree"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ntree.bl_idname", "Eq CustomTreeType")], assignments: &[],
            returns: &["ntree.bl_idname Eq 'CustomTreeType'"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MyCustomNode", bases: &["MyCustomTreeNode", "Node"],
        bl_idname: "CustomNodeType", bl_label: "Custom Node",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_icon", "SOUND"), ("bl_idname", "CustomNodeType"), ("bl_label", "Custom Node"), ("my_float_prop", ""), ("my_string_prop", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "init", args: &["self", "context"], decorators: &[],
            calls: &["self.inputs.new", "self.inputs.new", "self.inputs.new", "self.outputs.new", "self.outputs.new", "self.outputs.new"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "copy", args: &["self", "node"], decorators: &[],
            calls: &["print"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "free", args: &["self"], decorators: &[],
            calls: &["print"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_buttons", args: &["self", "context", "layout"], decorators: &[],
            calls: &["layout.label", "layout.prop"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Node settings", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "my_float_prop", text: "", icon: "" }
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_buttons_ext", args: &["self", "context", "layout"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "my_float_prop", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "my_string_prop", text: "", icon: "" }
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_label", args: &["self"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["I am a custom node"], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_add_menu", args: &["self", "context"], decorators: &[],
        calls: &["self.node_operator"],
        layout: &[],
        checks: &[("context.space_data.tree_type", "NotEq MyCustomTree.bl_idname")], assignments: &[("layout", "self.layout")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["register_class", "bpy.types.NODE_MT_add.append", "bpy.types.NODE_MT_swap.append"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["bpy.types.NODE_MT_add.remove", "bpy.types.NODE_MT_swap.remove", "reversed", "unregister_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["MyCustomTree", "MyCustomSocket", "MyCustomInterfaceSocket", "MyCustomNode", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[("bpy.types.NODE_MT_add.append", "draw_add_menu"), ("bpy.types.NODE_MT_swap.append", "draw_add_menu")];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(MyCustomTree, MyCustomSocket, MyCustomInterfaceSocket, MyCustomNode)")];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MyCustomTree"); assert!(class_by_name("MyCustomTree").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
