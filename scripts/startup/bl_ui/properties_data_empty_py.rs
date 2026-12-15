//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_empty.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_empty.py";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts"];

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
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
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
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "DataButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq 'EMPTY'")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.type == 'EMPTY'"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_empty", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Empty",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Empty'"), ("bl_translation_context", "i18n_contexts.id_id")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.row", "depth_row.prop", "col.row().prop", "col.row", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "empty_display_type", text: "Display As", icon: "", args: "(ob, 'empty_display_type', text='Display As')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "empty_display_size", text: "Size", icon: "", args: "(ob, 'empty_display_size', text='Size')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "empty_image_offset", text: "Offset X", icon: "", args: "(ob, 'empty_image_offset', text='Offset X', index=0)" },
                LayoutNode { kind: "prop", receiver: "col", target: "empty_image_offset", text: "Y", icon: "", args: "(ob, 'empty_image_offset', text='Y', index=1)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "depth_row", target: "not ob.show_in_front", text: "", icon: "", args: "not ob.show_in_front" },
                LayoutNode { kind: "prop", receiver: "depth_row", target: "empty_image_depth", text: "Depth", icon: "", args: "(ob, 'empty_image_depth', text='Depth', expand=True)" },
                LayoutNode { kind: "prop", receiver: "col.row()", target: "empty_image_side", text: "Side", icon: "", args: "(ob, 'empty_image_side', text='Side', expand=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show In', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_empty_image_orthographic", text: "Orthographic", icon: "", args: "(ob, 'show_empty_image_orthographic', text='Orthographic')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_empty_image_perspective", text: "Perspective", icon: "", args: "(ob, 'show_empty_image_perspective', text='Perspective')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_empty_image_only_axis_aligned", text: "Only Axis Aligned", icon: "", args: "(ob, 'show_empty_image_only_axis_aligned', text='Only Axis Aligned')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Opacity')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_empty_image_alpha", text: "", icon: "", args: "(ob, 'use_empty_image_alpha', text='')" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ob.use_empty_image_alpha", text: "", icon: "", args: "ob.use_empty_image_alpha" },
                LayoutNode { kind: "prop", receiver: "sub", target: "color", text: "", icon: "", args: "(ob, 'color', text='', index=3, slider=True)" },
                LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(ob, 'color', index=3)" },
            ],
            checks: &[("ob.empty_display_type", "Eq 'IMAGE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("col", "layout.column(align=True)"), ("col", "layout.column()"), ("depth_row", "col.row()"), ("depth_row.enabled", "not ob.show_in_front"), ("col", "layout.column(heading='Show In', align=True)"), ("col", "layout.column(align=False, heading='Opacity')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "ob.use_empty_image_alpha")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_empty_image", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Image",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Image'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq 'EMPTY'"), ("ob.empty_display_type", "Eq 'IMAGE'")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.type == 'EMPTY' and (ob.empty_display_type == 'IMAGE')"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.separator", "layout.template_image"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data', open='image.open', unlink='object.unlink_data')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_image", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data', ob.image_user, compact=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_empty", "DATA_PT_empty_image"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_empty, DATA_PT_empty_image)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_empty_image"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 28); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_empty.py"); assert_eq!(ORIGINAL_LINES, 84); }
}
