//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/asset_shelf.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/asset_shelf.py";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bpy.utils: register_class"];

/// One node of a draw/layout tree, in source order. `args` is the full
/// argument list of the layout call, so nothing is truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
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
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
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

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "ASSETSHELF_PT_display", bases: &["Panel"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Display Settings", bl_description: "",
        bl_space_type: "VIEW_3D", bl_region_type: "HEADER",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Display Settings'"), ("bl_space_type", "'VIEW_3D'"), ("bl_region_type", "'HEADER'"), ("bl_ui_units_x", "11")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "use_property_split", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "use_property_decorate", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "Size", icon: "", args: "(shelf, 'preview_size', text='Size')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "Names", icon: "", args: "(shelf, 'show_names', text='Names')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("shelf", "context.asset_shelf")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.asset_shelf", "IsNot None")], assignments: &[],
            returns: &["context.asset_shelf is not None"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ASSETSHELF_PT_filter", bases: &["Panel"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Filter", bl_description: "",
        bl_space_type: "VIEW_3D", bl_region_type: "HEADER",
        bl_context: "", bl_category: "",
        bl_parent_id: "ASSETSHELF_PT_display", bl_options: &[],
        attrs: &[("bl_label", "'Filter'"), ("bl_space_type", "'VIEW_3D'"), ("bl_region_type", "'HEADER'"), ("bl_parent_id", "'ASSETSHELF_PT_display'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "col", target: "use_property_split", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "use_property_decorate", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "col", target: "", text: "Access", icon: "", args: "(prefs.view, 'asset_access', text='Access')" },
            ],
            checks: &[("if", "use_remote_asset_libraries")], assignments: &[("layout", "self.layout"), ("prefs", "context.preferences"), ("use_remote_asset_libraries", "prefs.experimental.use_remote_asset_libraries"), ("col", "layout.column()"), ("col.use_property_split", "True"), ("col.use_property_decorate", "False")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["ASSETSHELF_PT_display", "ASSETSHELF_PT_filter"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(ASSETSHELF_PT_display, ASSETSHELF_PT_filter)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from bpy.types import Panel"), ("class", "ASSETSHELF_PT_display"), ("class", "ASSETSHELF_PT_filter"), ("assign", "classes"), ("if", "__name__ == '__main__'"), ("if:import", "from bpy.utils import register_class"), ("if:for", "cls in classes"), ("if:for:expr", "register_class(cls)")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ASSETSHELF_PT_display"); assert!(class_by_name("ASSETSHELF_PT_display").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ASSETSHELF_PT_filter"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 8); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 2); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/asset_shelf.py"); assert_eq!(ORIGINAL_LINES, 63); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
