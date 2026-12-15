//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_console.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_console.py";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy console objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Header, Menu"];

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
        name: "CONSOLE_HT_header", bases: &["Header"],
        bl_idname: "", bl_label: "",
        bl_space_type: "CONSOLE", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "CONSOLE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_header", "CONSOLE_MT_editor_menus.draw_collapsible"],
            layout: &[
                LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "CONSOLE_MT_editor_menus", bases: &["Menu"],
        bl_idname: "CONSOLE_MT_editor_menus", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "CONSOLE_MT_editor_menus"), ("bl_label", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.menu", "layout.menu"],
            layout: &[
                LayoutNode { kind: "menu", receiver: "layout", target: "CONSOLE_MT_view", text: "", icon: "" },
                LayoutNode { kind: "menu", receiver: "layout", target: "CONSOLE_MT_console", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "CONSOLE_MT_view", bases: &["Menu"],
        bl_idname: "", bl_label: "View",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "View")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.menu", "layout.separator", "layout.menu"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_cycle_int", text: "Zoom In", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_cycle_int", text: "Zoom Out", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.move", text: "Move to Previous Word", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.move", text: "Move to Next Word", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.move", text: "Move to Line Begin", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.move", text: "Move to Line End", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "menu", receiver: "layout", target: "CONSOLE_MT_language", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("props", "layout.operator()"), ("props.data_path", "space_data.font_size"), ("props.reverse", "False"), ("props", "layout.operator()"), ("props.data_path", "space_data.font_size"), ("props.reverse", "True"), ("layout.operator('console.move', text='Move to Previous Word').type", "PREVIOUS_WORD"), ("layout.operator('console.move', text='Move to Next Word').type", "NEXT_WORD"), ("layout.operator('console.move', text='Move to Line Begin').type", "LINE_BEGIN"), ("layout.operator('console.move', text='Move to Line End').type", "LINE_END")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "CONSOLE_MT_language", bases: &["Menu"],
        bl_idname: "", bl_label: "Languages",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Languages")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.column", "sys.modules.items", "modname.startswith", "hasattr", "languages.append", "modname.split", "languages.sort", "layout.operator", "language.title"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "split", receiver: "modname", target: "_", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.language", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("languages", "[]"), ("layout.operator('console.language', text=language.title(), translate=False).language", "language")],
            returns: &[], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "CONSOLE_MT_console", bases: &["Menu"],
        bl_idname: "", bl_label: "Console",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Console")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "console.clear", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.clear_line", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.delete", text: "Delete Previous Word", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.delete", text: "Delete Next Word", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy_as_script", text: "Copy as Script", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy", text: "Cut", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy", text: "Copy", icon: "COPYDOWN" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.paste", text: "Paste", icon: "PASTEDOWN" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.indent", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.unindent", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.history_cycle", text: "Backward in History", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.history_cycle", text: "Forward in History", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.autocomplete", text: "Autocomplete", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('console.delete', text='Delete Previous Word').type", "PREVIOUS_WORD"), ("layout.operator('console.delete', text='Delete Next Word').type", "NEXT_WORD"), ("layout.operator('console.copy', text='Cut').delete", "True"), ("layout.operator('console.history_cycle', text='Backward in History').reverse", "True"), ("layout.operator('console.history_cycle', text='Forward in History').reverse", "False")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "CONSOLE_MT_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Console",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Console")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "console.clear", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.clear_line", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.delete", text: "Delete Previous Word", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.delete", text: "Delete Next Word", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy_as_script", text: "Copy as Script", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy", text: "Cut", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.copy", text: "Copy", icon: "COPYDOWN" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.paste", text: "Paste", icon: "PASTEDOWN" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.indent", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.unindent", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.history_cycle", text: "Backward in History", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.history_cycle", text: "Forward in History", icon: "" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "console.autocomplete", text: "Autocomplete", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('console.delete', text='Delete Previous Word').type", "PREVIOUS_WORD"), ("layout.operator('console.delete', text='Delete Next Word').type", "NEXT_WORD"), ("layout.operator('console.copy', text='Cut').delete", "True"), ("layout.operator('console.history_cycle', text='Backward in History').reverse", "True"), ("layout.operator('console.history_cycle', text='Forward in History').reverse", "False")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["CONSOLE_HT_header", "CONSOLE_MT_editor_menus", "CONSOLE_MT_view", "CONSOLE_MT_language", "CONSOLE_MT_console", "CONSOLE_MT_context_menu", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(CONSOLE_HT_header, CONSOLE_MT_editor_menus, CONSOLE_MT_view, CONSOLE_MT_language, CONSOLE_MT_console, CONSOLE_MT_context_menu)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 6); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CONSOLE_HT_header"); assert!(class_by_name("CONSOLE_HT_header").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/space_console.py"); assert_eq!(ORIGINAL_LINES, 157); }
}
