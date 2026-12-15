//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_text.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_text.py";
pub const ORIGINAL_LINES: u32 = 480;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy text-block objects not modelled";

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


/// Syntax-highlight controls are active only when the text block supports
/// highlighting.
pub fn syntax_controls_active(is_syntax_highlight_supported: bool) -> bool {
    is_syntax_highlight_supported
}

/// Margin controls are active only while the margin is shown.
pub fn margin_controls_active(show_margin: bool) -> bool {
    show_margin
}

/// The edit menu polls only with a text block in the space.
pub fn edit_menu_poll(has_text: bool) -> bool {
    has_text
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: contexts as i18n_contexts, pgettext_iface as iface_",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "TEXT_HT_header", "TEXT_HT_footer", "TEXT_MT_edit", "TEXT_MT_editor_menus", "TEXT_PT_find",
    "TEXT_PT_properties", "TEXT_MT_view", "TEXT_MT_view_navigation", "TEXT_MT_text", "TEXT_MT_templates",
    "TEXT_MT_templates_py", "TEXT_MT_templates_osl", "TEXT_MT_select", "TEXT_MT_format", "TEXT_MT_edit_to3d",
    "TEXT_MT_context_menu",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "TEXT_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "TEXT_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TEXT_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "st.is_syntax_highlight_supported", "layout.template_header",
                    "TEXT_MT_editor_menus.draw_collapsible", "layout.separator_spacer", "layout.row",
                    "row.operator", "layout.row", "row.template_ID", "text.name.endswith", "row.operator",
                    "layout.row", "row.operator", "layout.separator_spacer", "layout.row", "row.prop",
                    "row.prop", "row.row", "syntax.prop",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:alert", receiver: "row", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.resolve_conflict", text: "", icon: "QUESTION", args: "('text.resolve_conflict', text='', icon='QUESTION')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "st", text: "", icon: "", args: "(st, 'text', new='text.new', unlink='text.unlink', open='text.open')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.update_shader", text: "", icon: "FILE_REFRESH", args: "('text.update_shader', text='', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "is_syntax_highlight_supported", text: "", icon: "", args: "is_syntax_highlight_supported" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.run_script", text: "", icon: "PLAY", args: "('text.run_script', text='', icon='PLAY')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "show_line_numbers", text: "", icon: "", args: "(st, 'show_line_numbers', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "show_word_wrap", text: "", icon: "", args: "(st, 'show_word_wrap', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "syntax", target: "is_syntax_highlight_supported", text: "", icon: "", args: "is_syntax_highlight_supported" },
                    LayoutNode { kind: "prop", receiver: "syntax <- st", target: "show_syntax_highlight", text: "", icon: "", args: "(st, 'show_syntax_highlight', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("text", "st.text"),
                    ("is_syntax_highlight_supported", "st.is_syntax_highlight_supported()"),
                    ("row", "layout.row(align=True)"), ("row.alert", "True"),
                    ("row", "layout.row(align=True)"), ("is_osl", "text.name.endswith(('.osl', '.oso'))"),
                    ("row", "layout.row()"), ("row.active", "is_syntax_highlight_supported"),
                    ("row", "layout.row(align=True)"), ("syntax", "row.row(align=True)"),
                    ("syntax.active", "is_syntax_highlight_supported"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "text.resolve_conflict", "", "QUESTION", "text", "text.new", "text.unlink", "text.open",
                    ".osl", ".oso", "text.update_shader", "FILE_REFRESH", "text.run_script", "PLAY",
                    "show_line_numbers", "show_word_wrap", "show_syntax_highlight",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_HT_footer", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "TEXT_EDITOR",
        bl_region_type: "FOOTER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TEXT_EDITOR'"), ("bl_region_type", "'FOOTER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_HT_footer", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.label", "iface_().format", "iface_", "row.label", "iface_().format",
                    "iface_", "row.label", "iface_", "iface_",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "iface_('File: *{:s} (unsaved)').format(text.filepath)", icon: "", args: "(text=iface_('File: *{:s} (unsaved)').format(text.filepath), translate=False)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "iface_('File: {:s}').format(text.filepath)", icon: "", args: "(text=iface_('File: {:s}').format(text.filepath), translate=False)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "iface_('Text: External') if text.library else iface_('Text: Internal')", icon: "", args: "(text=iface_('Text: External') if text.library else iface_('Text: Internal'), translate=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("text", "st.text"),
                    ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "File: *{:s} (unsaved)", "File: {:s}", "Text: External", "Text: Internal",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "TEXT_MT_editor_menus",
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
            ("bl_idname", "'TEXT_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_view", text: "", icon: "", args: "('TEXT_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_text", text: "", icon: "", args: "('TEXT_MT_text')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_select", text: "", icon: "", args: "('TEXT_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_edit", text: "", icon: "", args: "('TEXT_MT_edit')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_format", text: "", icon: "", args: "('TEXT_MT_format')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_templates", text: "", icon: "", args: "('TEXT_MT_templates')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("text", "st.text"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "TEXT_MT_view", "TEXT_MT_text", "TEXT_MT_select", "TEXT_MT_edit", "TEXT_MT_format",
                    "TEXT_MT_templates",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_PT_properties", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Properties",
        bl_space_type: "TEXT_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Text",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TEXT_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Text'"),
            ("bl_label", "'Properties'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_PT_properties", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "layout.prop",
                    "layout.prop", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Margin')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "sub <- st", target: "show_margin", text: "", icon: "", args: "(st, 'show_margin', text='')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "st.show_margin", text: "", icon: "", args: "st.show_margin" },
                    LayoutNode { kind: "prop", receiver: "sub <- st", target: "margin_column", text: "", icon: "", args: "(st, 'margin_column', text='')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "font_size", text: "", icon: "", args: "(st, 'font_size')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "tab_width", text: "", icon: "", args: "(st, 'tab_width')" },
                    LayoutNode { kind: "prop", receiver: "layout <- text", target: "indentation", text: "", icon: "", args: "(text, 'indentation')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("st", "context.space_data"),
                    ("layout.active", "False"), ("st", "context.space_data"),
                    ("col", "layout.column(align=False, heading='Margin')"), ("row", "col.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"),
                    ("sub.active", "st.show_margin"), ("text", "st.text"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "Margin", "show_margin", "", "margin_column", "font_size", "tab_width", "indentation",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_PT_find", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Find & Replace",
        bl_space_type: "TEXT_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Text",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TEXT_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Text'"),
            ("bl_label", "'Find & Replace'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_PT_find", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.prop", "row.operator", "col.operator", "layout.separator",
                    "layout.column", "col.row", "row.prop", "row.operator", "col.row", "row.operator",
                    "row.operator", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "find_text", text: "", icon: "VIEWZOOM", args: "(st, 'find_text', icon='VIEWZOOM', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.find_set_selected", text: "", icon: "EYEDROPPER", args: "('text.find_set_selected', text='', icon='EYEDROPPER')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "text.find", text: "", icon: "", args: "('text.find')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- st", target: "replace_text", text: "", icon: "DECORATE_OVERRIDE", args: "(st, 'replace_text', icon='DECORATE_OVERRIDE', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.replace_set_selected", text: "", icon: "EYEDROPPER", args: "('text.replace_set_selected', text='', icon='EYEDROPPER')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.replace", text: "", icon: "", args: "('text.replace')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.replace", text: "Replace All", icon: "", args: "('text.replace', text='Replace All')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Search')" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "use_match_case", text: "Match Case", icon: "", args: "(st, 'use_match_case', text='Match Case')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "use_find_wrap", text: "Wrap Around", icon: "", args: "(st, 'use_find_wrap', text='Wrap Around')" },
                    LayoutNode { kind: "prop", receiver: "col <- st", target: "use_find_all", text: "All Data-Blocks", icon: "", args: "(st, 'use_find_all', text='All Data-Blocks')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("col", "layout.column()"),
                    ("row", "col.row(align=True)"), ("col", "layout.column()"), ("row", "col.row(align=True)"),
                    ("row", "col.row(align=True)"),
                    ("row.operator('text.replace', text='Replace All').all", "True"),
                    ("layout.use_property_split", "True"), ("col", "layout.column(heading='Search')"),
                    ("col.active", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "find_text", "VIEWZOOM", "", "text.find_set_selected", "EYEDROPPER", "text.find",
                    "replace_text", "DECORATE_OVERRIDE", "text.replace_set_selected", "text.replace",
                    "Replace All", "Search", "use_match_case", "Match Case", "use_find_wrap", "Wrap Around",
                    "use_find_all", "All Data-Blocks",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_view_navigation", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Navigation",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Navigation'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_view_navigation", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Top", icon: "", args: "('text.move', text='Top')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Bottom", icon: "", args: "('text.move', text='Bottom')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Line Begin", icon: "", args: "('text.move', text='Line Begin')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Line End", icon: "", args: "('text.move', text='Line End')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Previous Line", icon: "", args: "('text.move', text='Previous Line')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Next Line", icon: "", args: "('text.move', text='Next Line')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Previous Word", icon: "", args: "('text.move', text='Previous Word')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move", text: "Next Word", icon: "", args: "('text.move', text='Next Word')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator('text.move', text='Top').type", "'FILE_TOP'"),
                    ("layout.operator('text.move', text='Bottom').type", "'FILE_BOTTOM'"),
                    ("layout.operator('text.move', text='Line Begin').type", "'LINE_BEGIN'"),
                    ("layout.operator('text.move', text='Line End').type", "'LINE_END'"),
                    ("layout.operator('text.move', text='Previous Line').type", "'PREVIOUS_LINE'"),
                    ("layout.operator('text.move', text='Next Line').type", "'NEXT_LINE'"),
                    ("layout.operator('text.move', text='Previous Word').type", "'PREVIOUS_WORD'"),
                    ("layout.operator('text.move', text='Next Word').type", "'NEXT_WORD'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "text.move", "Top", "FILE_TOP", "Bottom", "FILE_BOTTOM", "Line Begin", "LINE_BEGIN",
                    "Line End", "LINE_END", "Previous Line", "PREVIOUS_LINE", "Next Line", "NEXT_LINE",
                    "Previous Word", "PREVIOUS_WORD", "Next Word", "NEXT_WORD",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_view", bases: &[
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
                owner: "TEXT_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.separator", "layout.prop", "layout.prop", "layout.column",
                    "st.is_syntax_highlight_supported", "syntax.prop", "layout.prop", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.menu",
                    "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_ui", text: "", icon: "", args: "(st, 'show_region_ui')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_line_numbers", text: "", icon: "", args: "(st, 'show_line_numbers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_word_wrap", text: "", icon: "", args: "(st, 'show_word_wrap')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "syntax", target: "st.is_syntax_highlight_supported()", text: "", icon: "", args: "st.is_syntax_highlight_supported()" },
                    LayoutNode { kind: "prop", receiver: "syntax <- st", target: "show_syntax_highlight", text: "", icon: "", args: "(st, 'show_syntax_highlight')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_line_highlight", text: "", icon: "", args: "(st, 'show_line_highlight')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_cycle_int", text: "Zoom In", icon: "", args: "('wm.context_cycle_int', text='Zoom In')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.context_cycle_int", text: "Zoom Out", icon: "", args: "('wm.context_cycle_int', text='Zoom Out')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_view_navigation", text: "", icon: "", args: "('TEXT_MT_view_navigation')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("syntax", "layout.column()"),
                    ("syntax.active", "st.is_syntax_highlight_supported()"),
                    ("props", "layout.operator('wm.context_cycle_int', text='Zoom In')"),
                    ("props.data_path", "'space_data.font_size'"), ("props.reverse", "False"),
                    ("props", "layout.operator('wm.context_cycle_int', text='Zoom Out')"),
                    ("props.data_path", "'space_data.font_size'"), ("props.reverse", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_region_ui", "show_line_numbers", "show_word_wrap", "show_syntax_highlight",
                    "show_line_highlight", "wm.context_cycle_int", "Zoom In", "space_data.font_size",
                    "Zoom Out", "TEXT_MT_view_navigation", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_text", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Text",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Text'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_text", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.row", "row.operator",
                    "layout.row", "row.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.prop", "layout.prop",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.new", text: "New", icon: "FILE_NEW", args: "('text.new', text='New', text_ctxt=i18n_contexts.id_text, icon='FILE_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.open", text: "Open...", icon: "FILE_FOLDER", args: "('text.open', text='Open...', icon='FILE_FOLDER')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.reload", text: "", icon: "FILE_REFRESH", args: "('text.reload', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "not text.is_in_memory", text: "", icon: "", args: "not text.is_in_memory" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "row", target: "text.jump_to_file_at_point", text: "Edit Externally", icon: "", args: "('text.jump_to_file_at_point', text='Edit Externally')" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "not text.is_in_memory and context.preferences.filepaths.text_editor != ''", text: "", icon: "", args: "not text.is_in_memory and context.preferences.filepaths.text_editor != ''" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.save", text: "", icon: "FILE_TICK", args: "('text.save', icon='FILE_TICK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.save_as", text: "Save As...", icon: "", args: "('text.save_as', text='Save As...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.make_internal", text: "", icon: "", args: "('text.make_internal')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- text", target: "use_module", text: "", icon: "", args: "(text, 'use_module')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "use_live_edit", text: "", icon: "", args: "(st, 'use_live_edit')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.run_script", text: "", icon: "", args: "('text.run_script')" },
                ],
                checks: &[
                    ("context.preferences.filepaths.text_editor", "NotEq ''"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("st", "context.space_data"), ("text", "st.text"),
                    ("row", "layout.row()"), ("row.enabled", "not text.is_in_memory"), ("row", "layout.row()"),
                    ("row.enabled", "not text.is_in_memory and context.preferences.filepaths.text_editor != ''"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "text.new", "New", "FILE_NEW", "text.open", "Open...", "FILE_FOLDER", "text.reload",
                    "FILE_REFRESH", "text.jump_to_file_at_point", "Edit Externally", "", "text.save",
                    "FILE_TICK", "text.save_as", "Save As...", "text.make_internal", "use_module",
                    "use_live_edit", "text.run_script",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_templates_py", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Python",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Python'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_templates_py", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.path_menu", "bpy.utils.script_paths", "ext.lower",
                ],
                layout: &[],
                checks: &[
                    ("ext.lower()", "Eq '.py'"),
                ],
                assignments: &[],
                returns: &[],
                control_flow: &[
                    "Lambda",
                ],
                nested: &[],
                strings: &[
                    "templates_py", "text.open", "internal", ".py",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_templates_osl", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Open Shading Language",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Open Shading Language'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_templates_osl", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.path_menu", "bpy.utils.script_paths", "ext.lower",
                ],
                layout: &[],
                checks: &[
                    ("ext.lower()", "Eq '.osl'"),
                ],
                assignments: &[],
                returns: &[],
                control_flow: &[
                    "Lambda",
                ],
                nested: &[],
                strings: &[
                    "templates_osl", "text.open", "internal", ".osl",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_templates", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Templates",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Templates'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_templates", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.separator", "self.path_menu",
                    "bpy.utils.script_paths", "ext.lower",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_templates_py", text: "", icon: "", args: "('TEXT_MT_templates_py')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_templates_osl", text: "", icon: "", args: "('TEXT_MT_templates_osl')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("ext.lower()", "Eq '.toml'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "Lambda",
                ],
                nested: &[],
                strings: &[
                    "TEXT_MT_templates_py", "TEXT_MT_templates_osl", "templates_toml", "text.open", "internal",
                    ".toml",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_select", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.select_all", text: "All", icon: "", args: "('text.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.select_line", text: "Line", icon: "", args: "('text.select_line', text='Line', text_ctxt=i18n_contexts.id_text)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.select_word", text: "Word", icon: "", args: "('text.select_word', text='Word')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Top", icon: "", args: "('text.move_select', text='Top')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Bottom", icon: "", args: "('text.move_select', text='Bottom')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Line Begin", icon: "", args: "('text.move_select', text='Line Begin')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Line End", icon: "", args: "('text.move_select', text='Line End')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Previous Line", icon: "", args: "('text.move_select', text='Previous Line')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Next Line", icon: "", args: "('text.move_select', text='Next Line')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Previous Word", icon: "", args: "('text.move_select', text='Previous Word')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_select", text: "Next Word", icon: "", args: "('text.move_select', text='Next Word')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('text.move_select', text='Top').type", "'FILE_TOP'"),
                    ("layout.operator('text.move_select', text='Bottom').type", "'FILE_BOTTOM'"),
                    ("layout.operator('text.move_select', text='Line Begin').type", "'LINE_BEGIN'"),
                    ("layout.operator('text.move_select', text='Line End').type", "'LINE_END'"),
                    ("layout.operator('text.move_select', text='Previous Line').type", "'PREVIOUS_LINE'"),
                    ("layout.operator('text.move_select', text='Next Line').type", "'NEXT_LINE'"),
                    ("layout.operator('text.move_select', text='Previous Word').type", "'PREVIOUS_WORD'"),
                    ("layout.operator('text.move_select', text='Next Word').type", "'NEXT_WORD'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "text.select_all", "All", "text.select_line", "Line", "text.select_word", "Word",
                    "text.move_select", "Top", "FILE_TOP", "Bottom", "FILE_BOTTOM", "Line Begin", "LINE_BEGIN",
                    "Line End", "LINE_END", "Previous Line", "PREVIOUS_LINE", "Next Line", "NEXT_LINE",
                    "Previous Word", "PREVIOUS_WORD", "Next Word", "NEXT_WORD",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_format", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Format",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Format'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_format", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator_menu_enum",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.indent", text: "", icon: "", args: "('text.indent')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.unindent", text: "", icon: "", args: "('text.unindent')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.comment_toggle", text: "", icon: "", args: "('text.comment_toggle')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "text.convert_whitespace", text: "", icon: "", args: "('text.convert_whitespace', 'type')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "text.indent", "text.unindent", "text.comment_toggle", "text.convert_whitespace", "type",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_edit_to3d", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Text to 3D Object",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Text to 3D Object'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_edit_to3d", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.to_3d_object", text: "One Object", icon: "", args: "('text.to_3d_object', text='One Object')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.to_3d_object", text: "One Object Per Line", icon: "", args: "('text.to_3d_object', text='One Object Per Line')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('text.to_3d_object', text='One Object').split_lines", "False"),
                    ("layout.operator('text.to_3d_object', text='One Object Per Line').split_lines", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "text.to_3d_object", "One Object", "One Object Per Line",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_edit", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Edit",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Edit'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_edit", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.space_data.text", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "context.space_data.text is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "TEXT_MT_edit", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.undo", text: "", icon: "LOOP_BACK", args: "('ed.undo', icon='LOOP_BACK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.redo", text: "", icon: "LOOP_FORWARDS", args: "('ed.redo', icon='LOOP_FORWARDS')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.cut", text: "", icon: "", args: "('text.cut')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.copy", text: "", icon: "COPYDOWN", args: "('text.copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.paste", text: "", icon: "PASTEDOWN", args: "('text.paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.duplicate_line", text: "", icon: "", args: "('text.duplicate_line')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_lines", text: "Move Line(s) Up", icon: "", args: "('text.move_lines', text='Move Line(s) Up')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_lines", text: "Move Line(s) Down", icon: "", args: "('text.move_lines', text='Move Line(s) Down')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.start_find", text: "Find & Replace...", icon: "", args: "('text.start_find', text='Find & Replace...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.find_set_selected", text: "", icon: "", args: "('text.find_set_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.jump", text: "Jump To...", icon: "", args: "('text.jump', text='Jump To...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.autocomplete", text: "", icon: "", args: "('text.autocomplete')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TEXT_MT_edit_to3d", text: "", icon: "", args: "('TEXT_MT_edit_to3d')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('text.move_lines', text='Move Line(s) Up').direction", "'UP'"),
                    ("layout.operator('text.move_lines', text='Move Line(s) Down').direction", "'DOWN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "ed.undo", "LOOP_BACK", "ed.redo", "LOOP_FORWARDS", "text.cut", "text.copy", "COPYDOWN",
                    "text.paste", "PASTEDOWN", "text.duplicate_line", "text.move_lines", "Move Line(s) Up",
                    "UP", "Move Line(s) Down", "DOWN", "text.start_find", "Find & Replace...",
                    "text.find_set_selected", "text.jump", "Jump To...", "text.autocomplete",
                    "TEXT_MT_edit_to3d",
                ],
            },
        ],
    },
    ClassDef {
        name: "TEXT_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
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
            ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TEXT_MT_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.cut", text: "", icon: "", args: "('text.cut')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.copy", text: "", icon: "COPYDOWN", args: "('text.copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.paste", text: "", icon: "PASTEDOWN", args: "('text.paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.duplicate_line", text: "", icon: "DUPLICATE", args: "('text.duplicate_line', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_lines", text: "Move Line(s) Up", icon: "", args: "('text.move_lines', text='Move Line(s) Up')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.move_lines", text: "Move Line(s) Down", icon: "", args: "('text.move_lines', text='Move Line(s) Down')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.indent", text: "", icon: "", args: "('text.indent')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.unindent", text: "", icon: "", args: "('text.unindent')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.comment_toggle", text: "", icon: "", args: "('text.comment_toggle')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "text.autocomplete", text: "", icon: "", args: "('text.autocomplete')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator('text.move_lines', text='Move Line(s) Up').direction", "'UP'"),
                    ("layout.operator('text.move_lines', text='Move Line(s) Down').direction", "'DOWN'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "text.cut", "text.copy", "COPYDOWN", "text.paste", "PASTEDOWN",
                    "text.duplicate_line", "DUPLICATE", "text.move_lines", "Move Line(s) Up", "UP",
                    "Move Line(s) Down", "DOWN", "text.indent", "text.unindent", "text.comment_toggle",
                    "text.autocomplete",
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
        assert_eq!(CLASSES.len(), 16);
        assert_eq!(REGISTERED_CLASSES.len(), 16);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "TEXT_HT_header");
        assert!(is_registered("TEXT_HT_header"));
        assert_eq!(layout_node_count(), 165);
        assert!(layout_operator_targets().contains(&"text.resolve_conflict"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("TEXT_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "TEXT_EDITOR");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("TEXT_HT_header").is_some());
        assert!(!classes_in_space("TEXT_EDITOR").is_empty());
    }

    #[test]
    fn text_editor_logic() {
        assert!(syntax_controls_active(true));
        assert!(!syntax_controls_active(false));
        assert!(margin_controls_active(true));
        assert!(!margin_controls_active(false));
        assert!(edit_menu_poll(true));
        assert!(!edit_menu_poll(false));
    }
}
