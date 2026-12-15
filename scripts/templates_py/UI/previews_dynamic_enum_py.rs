//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/UI/previews_dynamic_enum.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/UI/previews_dynamic_enum.py";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: for/if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["os", "bpy"];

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
        name: "PreviewsExamplePanel", bases: &["bpy.types.Panel"],
        bl_idname: "OBJECT_PT_previews", bl_label: "Previews Example Panel",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "object", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_context", "object"), ("bl_idname", "OBJECT_PT_previews"), ("bl_label", "Previews Example Panel"), ("bl_region_type", "WINDOW"), ("bl_space_type", "PROPERTIES")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.row", "row.template_icon_view", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "my_previews_dir", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "template_icon_view", receiver: "row", target: "my_previews", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "my_previews", text: "", icon: "" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("wm", "context.window_manager"), ("row", "layout.row()"), ("row", "layout.row()"), ("row", "layout.row()")],
            returns: &[], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "enum_previews_from_directory_items", args: &["self", "context"], decorators: &[],
        calls: &["print", "os.path.exists", "os.listdir", "fn.lower()", "fn.lower", "image_paths.append", "enumerate", "os.path.join", "pcoll.get", "pcoll.load", "enum_items.append"],
        layout: &[],
        checks: &[("context", "Is "), ("directory", "Eq pcoll.my_previews_dir")], assignments: &[("enum_items", ""), ("wm", "context.window_manager"), ("directory", "wm.my_previews_dir"), ("pcoll", "preview_collections['main']"), ("image_paths", ""), ("filepath", "os.path.join()"), ("icon", "pcoll.get()"), ("thumb", "pcoll.load()"), ("thumb", "pcoll[name]"), ("pcoll.my_previews", "enum_items"), ("pcoll.my_previews_dir", "directory")],
        returns: &["enum_items", "pcoll.my_previews", "pcoll.my_previews"], control_flow: &["if", "for"] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["StringProperty", "EnumProperty", "bpy.utils.previews.new", "bpy.utils.register_class"],
        layout: &[],
        checks: &[], assignments: &[("WindowManager.my_previews_dir", "StringProperty()"), ("WindowManager.my_previews", "EnumProperty()"), ("pcoll", "bpy.utils.previews.new()"), ("pcoll.my_previews_dir", ""), ("pcoll.my_previews", ""), ("preview_collections[]", "pcoll")],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["preview_collections.values", "bpy.utils.previews.remove", "preview_collections.clear", "bpy.utils.unregister_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PreviewsExamplePanel"];
pub const MENU_HOOKS: &[(&str, &str)] = &[("enum_items.append", "Tuple"), ("image_paths.append", "fn")];
pub const CONSTANTS: &[(&str, &str)] = &[("preview_collections", "{}")];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PreviewsExamplePanel"); assert!(class_by_name("PreviewsExamplePanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
