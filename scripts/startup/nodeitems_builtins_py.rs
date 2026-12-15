//! Rust data-model equivalent of upstream Blender script `scripts/startup/nodeitems_builtins.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/nodeitems_builtins.py";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "nodeitems_utils: NodeCategory"];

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
        name: "SortedNodeCategory", bases: &["NodeCategory"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "__init__", args: &["self", "identifier", "name", "description", "items"], decorators: &[],
            calls: &["isinstance", "sorted", "item.label.lower", "super()", "super"],
            layout: &[],
            checks: &[], assignments: &[("items", "sorted()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "CompositorNodeCategory", bases: &["SortedNodeCategory"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.space_data.type", "Eq NODE_EDITOR"), ("context.space_data.tree_type", "Eq CompositorNodeTree")], assignments: &[],
            returns: &["(context.space_data.type Eq 'NODE_EDITOR' And context.space_data.tree_type Eq 'CompositorNodeTree')"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "ShaderNodeCategory", bases: &["SortedNodeCategory"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.space_data.type", "Eq NODE_EDITOR"), ("context.space_data.tree_type", "Eq ShaderNodeTree")], assignments: &[],
            returns: &["(context.space_data.type Eq 'NODE_EDITOR' And context.space_data.tree_type Eq 'ShaderNodeTree')"], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("node_tree_group_type", "{'CompositorNodeTree': 'CompositorNodeGroup', 'ShaderNodeTree': 'ShaderNodeGroup', 'TextureNodeTree': 'TextureNodeGroup', 'GeometryNodeTree': 'GeometryNodeGroup'}")];
pub const SCRIPT_CALLS: &[&str] = &[];

/// A node category whose items are kept sorted by label, case-insensitively.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortedNodeCategory {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub item_labels: Vec<String>,
}

impl SortedNodeCategory {
    pub fn new(identifier: &str, name: &str, description: &str, mut item_labels: Vec<String>) -> Self {
        item_labels.sort_by_key(|label| label.to_lowercase());
        Self {
            identifier: identifier.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            item_labels,
        }
    }
}

/// Poll shared by the compositor/shader categories: node editor showing
/// the category's tree type.
pub fn category_poll(space_type: &str, tree_type: &str, wanted_tree_type: &str) -> bool {
    space_type == "NODE_EDITOR" && tree_type == wanted_tree_type
}

/// Group node type for a node tree type, if any.
pub fn group_type_for_tree(tree_type: &str) -> Option<&'static str> {
    CONSTANTS.iter().find(|(k, _)| k.strip_prefix("node_tree_group_type.").is_some_and(|t| t == tree_type)).map(|(_, v)| *v)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SortedNodeCategory"); assert!(class_by_name("SortedNodeCategory").is_some()); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
