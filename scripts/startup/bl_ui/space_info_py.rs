//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_info.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_info.py";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy info/report/screen objects not modelled";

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


/// Select-all actions offered by the Info menu, in draw order.
pub const SELECT_ALL_ACTIONS: &[&str] = &["SELECT", "DESELECT", "INVERT", "TOGGLE"];

/// The quad-view operator only appears in the area menu of a 3D viewport.
pub fn area_menu_shows_quadview(space_type: &str) -> bool {
    space_type == "VIEW_3D"
}

/// Label of the full-area toggle for the current fullscreen state.
pub fn full_area_operator_text(show_fullscreen: bool) -> &'static str {
    if show_fullscreen {
        "Restore Areas"
    } else {
        "Maximize Area"
    }
}

pub const IMPORTS: &[&str] = &[
    "bpy.types: Header, Menu", "bpy.app.translations: contexts as i18n_contexts",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "INFO_HT_header", "INFO_MT_editor_menus", "INFO_MT_area", "INFO_MT_view", "INFO_MT_info",
    "INFO_MT_context_menu",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "INFO_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "INFO",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'INFO'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "INFO_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "INFO_MT_editor_menus.draw_collapsible",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "INFO_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "INFO_MT_editor_menus",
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
            ("bl_idname", "'INFO_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "INFO_MT_editor_menus", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_view", text: "", icon: "", args: "('INFO_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_info", text: "", icon: "", args: "('INFO_MT_info')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INFO_MT_view", "INFO_MT_info",
                ],
            },
        ],
    },
    ClassDef {
        name: "INFO_MT_view", bases: &[
            "Menu",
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
                owner: "INFO_MT_view", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "INFO_MT_info", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Info",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Info'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "INFO_MT_info", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.select_all", text: "Select All", icon: "", args: "('info.select_all', text='Select All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.select_all", text: "Deselect All", icon: "", args: "('info.select_all', text='Deselect All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.select_all", text: "Invert Selection", icon: "", args: "('info.select_all', text='Invert Selection')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.select_all", text: "Toggle Selection", icon: "", args: "('info.select_all', text='Toggle Selection')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.select_box", text: "", icon: "", args: "('info.select_box')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.report_copy", text: "Copy", icon: "COPYDOWN", args: "('info.report_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.report_delete", text: "Delete", icon: "X", args: "('info.report_delete', text='Delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('info.select_all', text='Select All').action", "'SELECT'"),
                    ("layout.operator('info.select_all', text='Deselect All').action", "'DESELECT'"),
                    ("layout.operator('info.select_all', text='Invert Selection').action", "'INVERT'"),
                    ("layout.operator('info.select_all', text='Toggle Selection').action", "'TOGGLE'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "info.select_all", "Select All", "SELECT", "Deselect All", "DESELECT", "Invert Selection",
                    "INVERT", "Toggle Selection", "TOGGLE", "info.select_box", "info.report_copy", "Copy",
                    "COPYDOWN", "info.report_delete", "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "INFO_MT_area", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Area",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.id_windowmanager",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Area'"), ("bl_translation_context", "i18n_contexts.id_windowmanager"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "INFO_MT_area", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.region_quadview", text: "", icon: "", args: "('screen.region_quadview')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.area_split", text: "Horizontal Split", icon: "SPLIT_HORIZONTAL", args: "('screen.area_split', icon='SPLIT_HORIZONTAL', text='Horizontal Split')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.area_split", text: "Vertical Split", icon: "SPLIT_VERTICAL", args: "('screen.area_split', icon='SPLIT_VERTICAL', text='Vertical Split')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.screen_full_area", text: "Restore Areas", icon: "", args: "('screen.screen_full_area', text='Restore Areas')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.screen_full_area", text: "Maximize Area", icon: "", args: "('screen.screen_full_area', text='Maximize Area')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.screen_full_area", text: "Focus Mode", icon: "", args: "('screen.screen_full_area', text='Focus Mode')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.area_dupli", text: "", icon: "", args: "('screen.area_dupli')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.area_close", text: "", icon: "", args: "('screen.area_close')" },
                ],
                checks: &[
                    ("context.space_data.type", "Eq 'VIEW_3D'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('screen.area_split', icon='SPLIT_HORIZONTAL', text='Horizontal Split').direction", "'HORIZONTAL'"),
                    ("layout.operator('screen.area_split', icon='SPLIT_VERTICAL', text='Vertical Split').direction", "'VERTICAL'"),
                    ("layout.operator('screen.screen_full_area', text='Focus Mode').use_hide_panels", "True"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "VIEW_3D", "screen.region_quadview", "screen.area_split", "SPLIT_HORIZONTAL",
                    "Horizontal Split", "HORIZONTAL", "SPLIT_VERTICAL", "Vertical Split", "VERTICAL",
                    "screen.screen_full_area", "Restore Areas", "Maximize Area", "Focus Mode",
                    "screen.area_dupli", "screen.area_close",
                ],
            },
        ],
    },
    ClassDef {
        name: "INFO_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Info",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Info'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "INFO_MT_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.report_copy", text: "Copy", icon: "COPYDOWN", args: "('info.report_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "info.report_delete", text: "Delete", icon: "X", args: "('info.report_delete', text='Delete', icon='X')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "info.report_copy", "Copy", "COPYDOWN", "info.report_delete", "Delete", "X",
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
        assert_eq!(CLASSES.len(), 6);
        assert_eq!(REGISTERED_CLASSES.len(), 6);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "INFO_HT_header");
        assert!(is_registered("INFO_HT_header"));
        assert_eq!(layout_node_count(), 28);
        assert!(layout_operator_targets().contains(&"info.select_all"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("INFO_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "INFO");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("INFO_HT_header").is_some());
        assert!(!classes_in_space("INFO").is_empty());
    }

    #[test]
    fn info_menu_logic() {
        assert_eq!(SELECT_ALL_ACTIONS.len(), 4);
        assert!(area_menu_shows_quadview("VIEW_3D"));
        assert!(!area_menu_shows_quadview("INFO"));
        assert_eq!(full_area_operator_text(true), "Restore Areas");
        assert_eq!(full_area_operator_text(false), "Maximize Area");
    }
}
