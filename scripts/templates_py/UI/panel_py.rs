//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/UI/panel.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/UI/panel.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy"];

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
        name: "LayoutDemoPanel", bases: &["bpy.types.Panel"],
        bl_idname: "SCENE_PT_layout", bl_label: "Layout Demo",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "scene", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_context", "scene"), ("bl_idname", "SCENE_PT_layout"), ("bl_label", "Layout Demo"), ("bl_region_type", "WINDOW"), ("bl_space_type", "PROPERTIES")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.label", "layout.row", "row.prop", "row.prop", "layout.label", "layout.row", "row.prop", "row.prop", "layout.split", "split.column", "col.label", "col.prop", "col.prop", "split.column", "col.label", "col.prop", "col.prop", "layout.label", "layout.row", "row.operator", "layout.label", "layout.row", "row.operator", "row.row", "sub.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: " Simple Row:", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_start", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_end", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: " Aligned Row:", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_start", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_end", text: "", icon: "" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Column One:", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_end", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Column Two:", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_end", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Big Button:", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:scale_y", receiver: "row", target: "3.0", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "render.render", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Different button sizes:", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "render.render", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:scale_x", receiver: "sub", target: "2.0", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "sub", target: "render.render", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "render.render", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("row", "layout.row()"), ("row", "layout.row()"), ("split", "layout.split()"), ("col", "split.column()"), ("col", "split.column()"), ("row", "layout.row()"), ("row.scale_y", "3.0"), ("row", "layout.row()"), ("sub", "row.row()"), ("sub.scale_x", "2.0")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["bpy.utils.register_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["bpy.utils.unregister_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["LayoutDemoPanel"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "LayoutDemoPanel"); assert!(class_by_name("LayoutDemoPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
