//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_project.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_project.py";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy project/colorspace objects not modelled";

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


/// Name of the main project section, also the forced active section when
/// no project exists.
pub const MAIN_SECTION_NAME: &str = "General";

/// Main-area panels poll only while a project exists; the unset panel is
/// the exact complement.
pub fn main_panel_poll(has_project: bool) -> bool {
    has_project
}

pub fn main_unset_panel_poll(has_project: bool) -> bool {
    !main_panel_poll(has_project)
}

/// Whether the OCIO config source overrides the project setting through an
/// environment variable.
pub fn ocio_config_overridden(config_source: &str) -> bool {
    matches!(config_source, "BLENDER_OCIO" | "OCIO")
}

/// Whether the color-management panel offers "Reload to Apply Changes".
pub fn ocio_needs_reload(
    config_source: &str,
    project_config_path: &str,
    active_config_path: &str,
    is_failed_config: bool,
) -> bool {
    if config_source == "PROJECT" {
        active_config_path != project_config_path
    } else {
        !ocio_config_overridden(config_source)
            && (!project_config_path.is_empty() || is_failed_config)
    }
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: pgettext_iface as iface_, pgettext_rpt as rpt_, contexts as i18n_contexts",
    ".space_userpref: CenterAlignMixIn",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("MAIN_SECTION_NAME", "'General'"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "PROJECT_HT_header", "PROJECT_MT_editor_menus", "PROJECT_MT_view", "PROJECT_MT_save_load",
    "PROJECT_MT_variable_add", "PROJECT_PT_navigation_bar", "PROJECT_PT_save_project", "PROJECT_PT_main_unset",
    "PROJECT_PT_main", "PROJECT_PT_splash_screen", "PROJECT_PT_color_management", "PROJECT_PT_variables",
    "PROJECT_UL_variables", "PROJECT_PT_asset_libraries",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "PROJECT_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "PROJECT",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'PROJECT'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "PROJECT_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "layout.row", "row.label",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "project.name", icon: "", args: "(text=project.name, translate=False)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("project", "bpy.data.project"), ("row", "layout.row()"),
                    ("row.active", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "PROJECT_MT_editor_menus",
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
            ("bl_idname", "'PROJECT_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_MT_editor_menus", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "PROJECT_MT_view", text: "", icon: "", args: "('PROJECT_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "PROJECT_MT_save_load", text: "Project", icon: "", args: "('PROJECT_MT_save_load', text='Project', text_ctxt=i18n_contexts.editor_preferences)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "PROJECT_MT_view", "PROJECT_MT_save_load", "Project",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_MT_view", bases: &[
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
                owner: "PROJECT_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- project_space", target: "show_region_ui", text: "", icon: "", args: "(project_space, 'show_region_ui')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("project_space", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_region_ui", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_MT_save_load", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Save & Load",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Save & Load'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_MT_save_load", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- prefs", target: "use_project_auto_save", text: "Auto-Save Project", icon: "", args: "(prefs, 'use_project_auto_save', text='Auto-Save Project')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.config_save", text: "Save Project", icon: "", args: "('project.config_save', text='Save Project')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("prefs", "context.preferences"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_project_auto_save", "Auto-Save Project", "project.config_save", "Save Project",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_MT_variable_add", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Add Variable",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Add Variable'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_MT_variable_add", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.variable_add", text: "String", icon: "NONE", args: "('project.variable_add', text='String', icon='NONE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.variable_add", text: "Filepath", icon: "NONE", args: "('project.variable_add', text='Filepath', icon='NONE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.variable_add", text: "Integer", icon: "NONE", args: "('project.variable_add', text='Integer', icon='NONE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.variable_add", text: "Float", icon: "NONE", args: "('project.variable_add', text='Float', icon='NONE')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('project.variable_add', text='String', icon='NONE').variable_type", "'STRING'"),
                    ("layout.operator('project.variable_add', text='Filepath', icon='NONE').variable_type", "'FILEPATH'"),
                    ("layout.operator('project.variable_add', text='Integer', icon='NONE').variable_type", "'INTEGER'"),
                    ("layout.operator('project.variable_add', text='Float', icon='NONE').variable_type", "'FLOAT'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "project.variable_add", "String", "NONE", "STRING", "Filepath", "FILEPATH", "Integer",
                    "INTEGER", "Float", "FLOAT",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_save_project", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Save Project",
        bl_space_type: "PROJECT",
        bl_region_type: "EXECUTE",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_label", "'Save Project'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'EXECUTE'"),
            ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_save_project", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.row", "layout.menu", "layout.operator", "iface_",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_AREA'", text: "", icon: "", args: "'EXEC_AREA'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "PROJECT_MT_save_load", text: "", icon: "COLLAPSEMENU", args: "('PROJECT_MT_save_load', text='', icon='COLLAPSEMENU')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.config_save", text: "('* ' if bpy.data.project.is_dirty else '') + iface_('Save Project')", icon: "FILE_TICK", args: "('project.config_save', text=('* ' if bpy.data.project.is_dirty else '') + iface_('Save Project'), icon='FILE_TICK', translate=False)" },
                ],
                checks: &[
                    ("bpy.data.project", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout.row()"), ("layout.operator_context", "'EXEC_AREA'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "EXEC_AREA", "PROJECT_MT_save_load", "", "COLLAPSEMENU", "project.config_save", "* ",
                    "Save Project", "FILE_TICK",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_navigation_bar", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Project Navigation",
        bl_space_type: "PROJECT",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Navigation",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_label", "'Project Navigation'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'UI'"),
            ("bl_category", "'Navigation'"), ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_navigation_bar", name: "poll",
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
                checks: &[],
                assignments: &[],
                returns: &[
                    "True",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PROJECT_PT_navigation_bar", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:scale_x", receiver: "col", target: "1.3", text: "", icon: "", args: "1.3" },
                    LayoutNode { kind: "set:scale_y", receiver: "col", target: "1.3", text: "", icon: "", args: "1.3" },
                    LayoutNode { kind: "prop", receiver: "col <- space_data", target: "active_section", text: "", icon: "", args: "(space_data, 'active_section', expand=True)" },
                ],
                checks: &[
                    ("bpy.data.project", "Is None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space_data", "context.space_data"),
                    ("col", "layout.column()"), ("space_data.active_section", "MAIN_SECTION_NAME"),
                    ("col.enabled", "False"), ("col.scale_x", "1.3"), ("col.scale_y", "1.3"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "active_section",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_main", bases: &[
            "Panel", "CenterAlignMixIn",
        ],
        bl_idname: "",
        bl_label: "Project",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "",
        bl_category: "General",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.editor_preferences",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Project'"), ("bl_translation_context", "i18n_contexts.editor_preferences"),
            ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_category", "MAIN_SECTION_NAME"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_main", name: "poll",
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
                    ("bpy.data.project", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "bpy.data.project is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PROJECT_PT_main", name: "draw_centered",
                args: &[
                    "self", "context", "layout",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- project", target: "name", text: "", icon: "", args: "(project, 'name')" },
                    LayoutNode { kind: "prop", receiver: "col <- project", target: "root_path", text: "", icon: "", args: "(project, 'root_path')" },
                ],
                checks: &[],
                assignments: &[
                    ("project", "bpy.data.project"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "name", "root_path",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_splash_screen", bases: &[
            "Panel", "CenterAlignMixIn",
        ],
        bl_idname: "",
        bl_label: "Splash Screen",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "",
        bl_category: "General",
        bl_parent_id: "PROJECT_PT_main",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_label", "'Splash Screen'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_category", "MAIN_SECTION_NAME"), ("bl_parent_id", "'PROJECT_PT_main'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_splash_screen", name: "draw_centered",
                args: &[
                    "self", "context", "layout",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.split", "split.row", "row.label", "split.column", "col.template_project_splash",
                ],
                layout: &[
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                    LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "Artwork", icon: "", args: "(text='Artwork')" },
                    LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_project_splash", receiver: "col", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("split", "layout.split(factor=layout.property_split_factor)"), ("row", "split.row()"),
                    ("row.alignment", "'RIGHT'"), ("col", "split.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "RIGHT", "Artwork",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_color_management", bases: &[
            "Panel", "CenterAlignMixIn",
        ],
        bl_idname: "",
        bl_label: "Color Management",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "",
        bl_category: "General",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Color Management'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_category", "MAIN_SECTION_NAME"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_color_management", name: "poll",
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
                    ("bpy.data.project", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "bpy.data.project is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PROJECT_PT_color_management", name: "draw_centered",
                args: &[
                    "self", "context", "layout",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.row", "row.prop", "layout.split", "row.label",
                    "row.label", "rpt_().format", "rpt_", "layout.split", "split.label", "split.split",
                    "row.label", "row.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "not overridden", text: "", icon: "", args: "not overridden" },
                    LayoutNode { kind: "prop", receiver: "col <- project", target: "ocio_config", text: "", icon: "", args: "(project, 'ocio_config')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alert", receiver: "row", target: "colorspace.is_failed_opencolorio_config", text: "", icon: "", args: "colorspace.is_failed_opencolorio_config" },
                    LayoutNode { kind: "prop", receiver: "row <- project", target: "ocio_config_path", text: "Path", icon: "", args: "(project, 'ocio_config_path', text='Path')" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "rpt_('Overridden by the {} environment variable').format(config_source)", icon: "STATUS_INFO", args: "(text=rpt_('Overridden by the {} environment variable').format(config_source), icon='STATUS_INFO', translate=False)" },
                    LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                    LayoutNode { kind: "label", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "split", receiver: "split", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "row", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "row", target: "wm.revert_mainfile", text: "Reload to Apply Changes", icon: "FILE_REFRESH", args: "('wm.revert_mainfile', text='Reload to Apply Changes', icon='FILE_REFRESH')" },
                ],
                checks: &[
                    ("config_source", "In {'BLENDER_OCIO', 'OCIO'}"),
                    ("colorspace.ocio_config_source", "Eq 'PROJECT'"),
                    ("colorspace.ocio_config_path", "NotEq project.ocio_config_path"),
                    ("project.ocio_config", "Eq 'PATH'"),
                ],
                assignments: &[
                    ("project", "bpy.data.project"), ("colorspace", "bpy.data.colorspace"),
                    ("config_source", "colorspace.ocio_config_source"),
                    ("overridden", "config_source in {'BLENDER_OCIO', 'OCIO'}"),
                    ("needs_reload", "colorspace.ocio_config_path != project.ocio_config_path"),
                    ("needs_reload", "not overridden and (project.ocio_config_path or colorspace.is_failed_opencolorio_config)"),
                    ("col", "layout.column()"), ("col.active", "not overridden"), ("row", "col.row()"),
                    ("row.alert", "colorspace.is_failed_opencolorio_config"),
                    ("row", "layout.split(factor=layout.property_split_factor)"),
                    ("split", "layout.split(factor=layout.property_split_factor)"), ("row", "split.split()"),
                    ("row.operator_context", "'EXEC_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "BLENDER_OCIO", "OCIO", "PROJECT", "ocio_config", "PATH", "ocio_config_path", "Path",
                    "Overridden by the {} environment variable", "STATUS_INFO", "EXEC_DEFAULT",
                    "wm.revert_mainfile", "Reload to Apply Changes", "FILE_REFRESH",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_main_unset", bases: &[
            "Panel", "CenterAlignMixIn",
        ],
        bl_idname: "",
        bl_label: "No Project",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "",
        bl_category: "General",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_label", "'No Project'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_options", "{'HIDE_HEADER'}"), ("bl_category", "MAIN_SECTION_NAME"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_main_unset", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "PROJECT_PT_main.poll",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "not PROJECT_PT_main.poll(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PROJECT_PT_main_unset", name: "draw_centered",
                args: &[
                    "self", "context", "layout",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.separator", "col.row", "row.label", "col.separator", "col.row",
                    "row.label_multiline", "col.separator", "col.row", "row.operator", "row.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "(factor=2.0)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "row", target: "'CENTER'", text: "", icon: "", args: "'CENTER'" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "No active project.", icon: "STATUS_INFO", args: "(text='No active project.', icon='STATUS_INFO')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label_multiline", receiver: "row", target: "", text: "Create a new project, or open an existing project or a file inside of one.", icon: "", args: "(text='Create a new project, or open an existing project or a file inside of one.', alignment='CENTER')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "row", target: "'CENTER'", text: "", icon: "", args: "'CENTER'" },
                    LayoutNode { kind: "operator", receiver: "row", target: "project.new", text: "New Project...", icon: "ADD", args: "('project.new', text='New Project...', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "project.open", text: "", icon: "FILE_FOLDER", args: "('project.open', icon='FILE_FOLDER')" },
                ],
                checks: &[],
                assignments: &[
                    ("col", "layout.column()"), ("row", "col.row()"), ("row.alignment", "'CENTER'"),
                    ("row", "col.row()"), ("row", "col.row()"), ("row.alignment", "'CENTER'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "CENTER", "No active project.", "STATUS_INFO",
                    "Create a new project, or open an existing project or a file inside of one.",
                    "project.new", "New Project...", "ADD", "project.open", "FILE_FOLDER",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_UL_variables", bases: &[
            "bpy.types.UIList",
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
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_UL_variables", name: "draw_item",
                args: &[
                    "self", "context", "layout", "data", "item", "icon", "active_data", "active_propname",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "layout.column", "col.label", "str", "col.label",
                    "'{:.3f}'.format", "col.label", "item.value.encode().decode", "item.value.encode",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='', expand=False, emboss=False)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "str(item.value)", icon: "", args: "(text=str(item.value))" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "'{:.3f}'.format(item.value)", icon: "", args: "(text='{:.3f}'.format(item.value))" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "item.value.encode('utf-8', 'replace').decode('utf-8')", icon: "", args: "(text=item.value.encode('utf-8', 'replace').decode('utf-8'))" },
                ],
                checks: &[],
                assignments: &[
                    ("col", "layout.column()"), ("col", "layout.column()"), ("col.alignment", "'RIGHT'"),
                    ("col.active", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "Match",
                ],
                nested: &[],
                strings: &[
                    "name", "", "RIGHT", "INTEGER", "FLOAT", "{:.3f}", "STRING", "utf-8", "replace",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_variables", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Variables",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "",
        bl_category: "Variables",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Variables'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_category", "'Variables'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_variables", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.template_list", "row.column", "col.menu", "col.operator",
                    "col.separator", "col.operator", "col.operator", "len", "layout.column", "col.separator",
                    "col.prop", "col.prop", "col.prop", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "row", target: "", text: "", icon: "", args: "(listtype_name='PROJECT_UL_variables', list_id='Variables', dataptr=project, propname='variables', item_dyntip_propname='description', active_dataptr=project, active_propname='active_variable_index')" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "menu", receiver: "col", target: "PROJECT_MT_variable_add", text: "", icon: "ADD", args: "('PROJECT_MT_variable_add', text='', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "project.variable_remove", text: "", icon: "REMOVE", args: "('project.variable_remove', text='', icon='REMOVE')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "project.variable_move", text: "", icon: "TRIA_UP", args: "('project.variable_move', text='', icon='TRIA_UP')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "project.variable_move", text: "", icon: "TRIA_DOWN", args: "('project.variable_move', text='', icon='TRIA_DOWN')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:alignment", receiver: "col", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- var", target: "type", text: "", icon: "", args: "(var, 'type')" },
                    LayoutNode { kind: "prop", receiver: "col <- var", target: "subtype", text: "", icon: "", args: "(var, 'subtype')" },
                    LayoutNode { kind: "prop", receiver: "col <- var", target: "name", text: "", icon: "", args: "(var, 'name')" },
                    LayoutNode { kind: "prop", receiver: "col <- var", target: "value", text: "", icon: "", args: "(var, 'value')" },
                    LayoutNode { kind: "prop", receiver: "col <- var", target: "description", text: "", icon: "", args: "(var, 'description')" },
                ],
                checks: &[
                    ("project.active_variable_index", "GtE 0"),
                    ("project.active_variable_index", "Lt len(project.variables)"),
                    ("var.type", "Eq 'STRING'"),
                ],
                assignments: &[
                    ("project", "bpy.data.project"), ("layout", "self.layout"), ("row", "layout.row()"),
                    ("col", "row.column(align=True)"),
                    ("col.operator('project.variable_move', text='', icon='TRIA_UP').direction", "'UP'"),
                    ("col.operator('project.variable_move', text='', icon='TRIA_DOWN').direction", "'DOWN'"),
                    ("var", "project.variables[project.active_variable_index]"), ("col", "layout.column()"),
                    ("col.use_property_split", "True"), ("col.alignment", "'LEFT'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "PROJECT_UL_variables", "Variables", "variables", "description", "active_variable_index",
                    "PROJECT_MT_variable_add", "", "ADD", "project.variable_remove", "REMOVE",
                    "project.variable_move", "TRIA_UP", "UP", "TRIA_DOWN", "DOWN", "LEFT", "type", "STRING",
                    "subtype", "name", "value",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROJECT_PT_asset_libraries", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Asset Libraries",
        bl_space_type: "PROJECT",
        bl_region_type: "WINDOW",
        bl_context: "assets",
        bl_category: "Asset Libraries",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.default",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Asset Libraries'"), ("bl_space_type", "'PROJECT'"), ("bl_region_type", "'WINDOW'"),
            ("bl_category", "'Asset Libraries'"), ("bl_translation_context", "i18n_contexts.default"),
            ("bl_context", "'assets'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROJECT_PT_asset_libraries", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.template_project_asset_libraries_tree",
                ],
                layout: &[
                    LayoutNode { kind: "template_project_asset_libraries_tree", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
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
        assert_eq!(CLASSES.len(), 14);
        assert_eq!(REGISTERED_CLASSES.len(), 14);
        assert_eq!(FUNCTIONS.len(), 0);
        assert_eq!(CLASSES[0].name, "PROJECT_HT_header");
        assert!(is_registered("PROJECT_HT_header"));
        assert_eq!(layout_node_count(), 89);
        assert!(layout_operator_targets().contains(&"project.config_save"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("PROJECT_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "PROJECT");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("PROJECT_HT_header").is_some());
        assert!(!classes_in_space("PROJECT").is_empty());
    }

    #[test]
    fn project_poll_and_ocio_logic() {
        assert_eq!(MAIN_SECTION_NAME, "General");
        assert!(main_panel_poll(true));
        assert!(main_unset_panel_poll(false));
        assert!(!main_unset_panel_poll(true));
        assert!(ocio_config_overridden("OCIO"));
        assert!(!ocio_config_overridden("PROJECT"));
        assert!(ocio_needs_reload("PROJECT", "/p/ocio", "/other", false));
        assert!(!ocio_needs_reload("PROJECT", "/p/ocio", "/p/ocio", false));
        assert!(!ocio_needs_reload("OCIO", "/p/ocio", "", true));
        assert!(ocio_needs_reload("BLENDER", "", "", true));
        assert!(!ocio_needs_reload("BLENDER", "", "", false));
    }
}
