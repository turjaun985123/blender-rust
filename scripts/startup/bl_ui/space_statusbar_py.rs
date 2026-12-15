//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_statusbar.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_statusbar.py";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy status-bar template contents not modelled";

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


/// Header template sections in draw order: input status, report banner,
/// running jobs, then the right-aligned status info.
pub const HEADER_SECTIONS: &[&str] = &[
    "template_input_status",
    "template_reports_banner",
    "template_running_jobs",
    "template_status_info",
];

/// Alignment applied to the row preceding the status info.
pub const STATUS_INFO_ROW_ALIGNMENT: &str = "RIGHT";

pub const IMPORTS: &[&str] = &[
    "bpy.types: Header",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "STATUSBAR_HT_header",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "STATUSBAR_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "STATUSBAR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'STATUSBAR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "STATUSBAR_HT_header", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_input_status", "layout.separator_spacer",
                    "layout.template_reports_banner", "layout.template_running_jobs",
                    "layout.separator_spacer", "layout.row", "layout.template_status_info",
                ],
                layout: &[
                    LayoutNode { kind: "template_input_status", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_reports_banner", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_running_jobs", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "template_status_info", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("row", "layout.row()"), ("row.alignment", "'RIGHT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "RIGHT",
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
        assert_eq!(CLASSES.len(), 1);
        assert_eq!(REGISTERED_CLASSES.len(), 1);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "STATUSBAR_HT_header");
        assert!(is_registered("STATUSBAR_HT_header"));
        assert_eq!(layout_node_count(), 8);
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("STATUSBAR_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "STATUSBAR");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("STATUSBAR_HT_header").is_some());
        assert!(!classes_in_space("STATUSBAR").is_empty());
    }

    #[test]
    fn header_section_order() {
        assert_eq!(HEADER_SECTIONS.len(), 4);
        assert_eq!(HEADER_SECTIONS[0], "template_input_status");
        assert_eq!(HEADER_SECTIONS[3], "template_status_info");
        assert_eq!(STATUS_INFO_ROW_ALIGNMENT, "RIGHT");
        let header = class_by_name("STATUSBAR_HT_header").unwrap();
        let draw = method_of(header, "draw").unwrap();
        let kinds: Vec<&str> = draw.layout.iter().map(|n| n.kind).collect();
        assert_eq!(kinds, vec![
            "template_input_status", "separator_spacer",
            "template_reports_banner", "template_running_jobs",
            "separator_spacer", "row", "set:alignment", "template_status_info",
        ]);
    }
}
