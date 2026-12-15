//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_spreadsheet.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_spreadsheet.py";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy spreadsheet viewer-path/object objects not modelled";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression;
/// `set:<attr>` nodes record assignments to layout state (active, enabled,
/// operator_context, scale, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its declaration expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static str,
}

/// A function or method: signature, ordered call sequence, layout tree,
/// comparisons, assignments, returns, control-flow constructs, nested
/// function names, local imports and every distinct string literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub doc: &'static str,
    pub imports: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested: &'static [&'static str],
    pub strings: &'static [&'static str],
}

/// Registration record for one declared class. The `bl_*` fields are the
/// effective values after in-file base classes are taken into account;
/// `attrs` keeps the class's own assignments as expressions.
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
    pub bl_description: &'static str,
    pub bl_translation_context: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub nested_classes: &'static [&'static str],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Panels and menus are usually addressed by class name, which doubles as
/// the idname when no explicit `bl_idname` is declared.
pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| {
        c.name == idname || (!c.bl_idname.is_empty() && c.bl_idname == idname)
    })
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_base(base: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bases.contains(&base)).collect()
}

pub fn child_panels(parent_id: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent_id).collect()
}

pub fn method_of<'a>(class: &'a ClassDef, name: &str) -> Option<&'a MethodDef> {
    class.methods.iter().find(|m| m.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|m| m.name == name)
}

/// Every operator idname referenced from any layout tree, in source order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for method in CLASSES.iter().flat_map(|c| c.methods.iter()).chain(FUNCTIONS.iter()) {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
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

pub fn is_registered(name: &str) -> bool {
    REGISTERED_CLASSES.contains(&name)
}


/// Whether the "show only selected" filter can apply: the viewer path must
/// root at an object ID whose type/mode supports selection filtering.
pub fn selection_filter_available(
    has_path: bool,
    root_context_type: &str,
    root_is_object: bool,
    object_type: &str,
    object_mode: &str,
) -> bool {
    if !has_path || root_context_type != "ID" || !root_is_object {
        return false;
    }
    match object_type {
        "MESH" | "POINTCLOUD" => object_mode == "EDIT",
        "CURVES" => matches!(object_mode, "SCULPT_CURVES" | "EDIT"),
        _ => false,
    }
}

/// Icon of the filter toggle for its current state.
pub fn filter_icon(use_filter: bool) -> &'static str {
    if use_filter {
        "FILTER_FILLED"
    } else {
        "FILTER"
    }
}

pub const IMPORTS: &[&str] = &[
    "bpy",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "SPREADSHEET_HT_header", "SPREADSHEET_MT_editor_menus", "SPREADSHEET_MT_view",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "SPREADSHEET_HT_header", bases: &[
            "bpy.types.Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "SPREADSHEET",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'SPREADSHEET'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SPREADSHEET_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "SPREADSHEET_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "layout.row", "row.row", "self._selection_filter_available",
                    "sub.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "self._selection_filter_available(space)", text: "", icon: "", args: "self._selection_filter_available(space)" },
                    LayoutNode { kind: "prop", receiver: "sub <- space", target: "show_only_selected", text: "", icon: "", args: "(space, 'show_only_selected', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter", text: "", icon: "'FILTER_FILLED' if space.use_filter else 'FILTER'", args: "(space, 'use_filter', toggle=True, icon='FILTER_FILLED' if space.use_filter else 'FILTER', icon_only=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("row", "layout.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.active", "self._selection_filter_available(space)"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp",
                ],
                nested: &[],
                strings: &[
                    "show_only_selected", "", "use_filter", "FILTER_FILLED", "FILTER",
                ],
            },
            MethodDef {
                owner: "SPREADSHEET_HT_header", name: "_selection_filter_available",
                args: &[
                    "space",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "isinstance",
                ],
                layout: &[],
                checks: &[
                    ("root_context.type", "NotEq 'ID'"), ("obj.mode", "Eq 'EDIT'"),
                    ("obj.mode", "In {'SCULPT_CURVES', 'EDIT'}"),
                ],
                assignments: &[
                    ("path", "space.viewer_path.path"), ("root_context", "path[0]"),
                    ("data_block", "root_context.id"), ("obj", "data_block"),
                ],
                returns: &[
                    "False", "False", "obj.mode == 'EDIT'", "obj.mode in {'SCULPT_CURVES', 'EDIT'}", "False",
                ],
                control_flow: &[
                    "If", "Match",
                ],
                nested: &[],
                strings: &[
                    "ID", "MESH", "POINTCLOUD", "EDIT", "CURVES", "SCULPT_CURVES",
                ],
            },
        ],
    },
    ClassDef {
        name: "SPREADSHEET_MT_editor_menus", bases: &[
            "bpy.types.Menu",
        ],
        bl_idname: "SPREADSHEET_MT_editor_menus",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'SPREADSHEET_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SPREADSHEET_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "SPREADSHEET_MT_view", text: "", icon: "", args: "('SPREADSHEET_MT_view')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "Delete",
                ],
                nested: &[],
                strings: &[
                    "SPREADSHEET_MT_view",
                ],
            },
        ],
    },
    ClassDef {
        name: "SPREADSHEET_MT_view", bases: &[
            "bpy.types.Menu",
        ],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "SPREADSHEET_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.separator", "layout.prop", "layout.separator",
                    "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- sspreadsheet", target: "show_region_toolbar", text: "", icon: "", args: "(sspreadsheet, 'show_region_toolbar')" },
                    LayoutNode { kind: "prop", receiver: "layout <- sspreadsheet", target: "show_region_ui", text: "", icon: "", args: "(sspreadsheet, 'show_region_ui')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- sspreadsheet", target: "show_internal_attributes", text: "Internal Attributes", icon: "", args: "(sspreadsheet, 'show_internal_attributes', text='Internal Attributes')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("sspreadsheet", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_region_toolbar", "show_region_ui", "show_internal_attributes", "Internal Attributes",
                    "INFO_MT_area",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 3);
        assert_eq!(REGISTERED_CLASSES.len(), 3);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "SPREADSHEET_HT_header");
        assert!(is_registered("SPREADSHEET_HT_header"));
        assert_eq!(layout_node_count(), 14);
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("SPREADSHEET_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "SPREADSHEET");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("SPREADSHEET_HT_header").is_some());
        assert!(!classes_in_space("SPREADSHEET").is_empty());
    }

    #[test]
    fn selection_filter_logic() {
        assert!(selection_filter_available(true, "ID", true, "MESH", "EDIT"));
        assert!(!selection_filter_available(true, "ID", true, "MESH", "OBJECT"));
        assert!(selection_filter_available(
            true, "ID", true, "CURVES", "SCULPT_CURVES"));
        assert!(!selection_filter_available(true, "ID", true, "CURVES", "OBJECT"));
        assert!(!selection_filter_available(false, "ID", true, "MESH", "EDIT"));
        assert!(!selection_filter_available(true, "ID", false, "MESH", "EDIT"));
        assert_eq!(filter_icon(true), "FILTER_FILLED");
        assert_eq!(filter_icon(false), "FILTER");
    }
}
