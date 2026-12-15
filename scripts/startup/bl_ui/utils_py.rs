//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/utils.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/utils.py";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Menu"];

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
        name: "PresetPanel", bases: &[],
        bl_idname: "", bl_label: "Presets",
        bl_space_type: "PROPERTIES", bl_region_type: "HEADER",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Presets"), ("bl_region_type", "HEADER"), ("bl_space_type", "PROPERTIES"), ("path_menu", "Menu.path_menu")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_panel_header", args: &["cls", "layout"], decorators: &["classmethod"],
            calls: &["layout.popover"],
            layout: &[
                LayoutNode { kind: "set:emboss", receiver: "layout", target: "NONE", text: "", icon: "" },
                LayoutNode { kind: "popover", receiver: "layout", target: "cls.__name__", text: "", icon: "PRESET" }
            ],
            checks: &[], assignments: &[("layout.emboss", "NONE")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_menu", args: &["cls", "layout", "text"], decorators: &["classmethod"],
            calls: &["layout.popover"],
            layout: &[
                LayoutNode { kind: "popover", receiver: "layout", target: "cls.__name__", text: "text", icon: "PRESET" }
            ],
            checks: &[("text", "Is ")], assignments: &[("text", "cls.bl_label")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["Menu.draw_preset"],
            layout: &[
                LayoutNode { kind: "set:emboss", receiver: "layout", target: "PULLDOWN_MENU", text: "", icon: "" },
                LayoutNode { kind: "set:operator_context", receiver: "layout", target: "EXEC_DEFAULT", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.emboss", "PULLDOWN_MENU"), ("layout.operator_context", "EXEC_DEFAULT")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &[];

/// Layout tree for a preset panel header: emboss off, preset popover.
pub fn preset_panel_header(panel_name: &'static str) -> [LayoutNode; 2] {
    [
        LayoutNode { kind: "set:emboss", receiver: "layout", target: "NONE", text: "", icon: "" },
        LayoutNode { kind: "popover", receiver: "layout", target: panel_name, text: "", icon: "PRESET" },
    ]
}

/// Layout tree for a preset menu entry; `text` defaults to the label.
pub fn preset_menu(panel_name: &'static str, label: &'static str, text: Option<&'static str>) -> [LayoutNode; 1] {
    [LayoutNode { kind: "popover", receiver: "layout", target: panel_name, text: text.unwrap_or(label), icon: "PRESET" }]
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PresetPanel"); assert!(class_by_name("PresetPanel").is_some()); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
