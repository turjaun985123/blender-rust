//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_topbar.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_topbar.py";
pub const ORIGINAL_LINES: u32 = 992;
pub const STATUS: &str = "written-partial: draw bodies captured as layout/call/check data, not executable host behaviour; bpy window/workspace/template lookup not modelled";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression.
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
/// function names and every distinct string literal it mentions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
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
/// `attrs` keeps the class's own assignments verbatim as expressions.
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


pub fn menus() -> Vec<&'static ClassDef> {
    classes_with_base("Menu")
}

pub fn panels() -> Vec<&'static ClassDef> {
    classes_with_base("Panel")
}

pub fn headers() -> Vec<&'static ClassDef> {
    classes_with_base("Header")
}

/// Sub-menus opened from one menu's layout, in draw order.
pub fn sub_menus_of(menu_name: &str) -> Vec<&'static str> {
    let Some(class) = class_by_name(menu_name) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for method in class.methods {
        for node in method.layout {
            if node.kind == "menu" && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

/// Operator idnames drawn by one menu or panel, in draw order.
pub fn operators_of(class_name: &str) -> Vec<&'static str> {
    let Some(class) = class_by_name(class_name) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for method in class.methods {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: pgettext_iface as iface_, contexts as i18n_contexts",
];
pub const MODULE_ATTRS: &[(&str, &str)] = &[];
pub const REGISTERED_CLASSES: &[&str] = &[
    "TOPBAR_HT_upper_bar", "TOPBAR_MT_file_context_menu", "TOPBAR_MT_workspace_menu", "TOPBAR_MT_editor_menus",
    "TOPBAR_MT_blender", "TOPBAR_MT_blender_system", "TOPBAR_MT_file", "TOPBAR_MT_file_new",
    "TOPBAR_MT_file_recover", "TOPBAR_MT_file_defaults", "TOPBAR_MT_file_project", "TOPBAR_MT_templates_more",
    "TOPBAR_MT_file_import", "TOPBAR_MT_file_export", "TOPBAR_MT_file_external_data", "TOPBAR_MT_file_cleanup",
    "TOPBAR_MT_file_previews", "TOPBAR_MT_edit", "TOPBAR_MT_render", "TOPBAR_MT_project", "TOPBAR_MT_window",
    "TOPBAR_MT_help", "TOPBAR_PT_tool_fallback", "TOPBAR_PT_tool_settings_extra", "TOPBAR_PT_gpencil_primitive",
    "TOPBAR_PT_name", "TOPBAR_PT_name_marker", "TOPBAR_PT_grease_pencil_layers",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "TOPBAR_HT_upper_bar", bases: &["Header"],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "TOPBAR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_space_type", "'TOPBAR'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_HT_upper_bar", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["self.draw_right", "self.draw_left"],
                layout: &[],
                checks: &[("region.alignment", "Eq 'RIGHT'")],
                assignments: &[("region", "context.region")],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &["RIGHT"],
            },
            MethodDef {
                owner: "TOPBAR_HT_upper_bar", name: "draw_left",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "TOPBAR_MT_editor_menus.draw_collapsible", "layout.separator", "layout.template_ID_tabs", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "(type='LINE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.back_to_previous", text: "Back to Previous", icon: "SCREEN_BACK", args: "('screen.back_to_previous', icon='SCREEN_BACK', text='Back to Previous')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("window", "context.window"),
                    ("screen", "context.screen"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "LINE", "workspace", "workspace.add", "TOPBAR_MT_workspace_menu", "screen.back_to_previous", "SCREEN_BACK",
                    "Back to Previous",
                ],
            },
            MethodDef {
                owner: "TOPBAR_HT_upper_bar", name: "draw_right",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.template_reports_banner", "layout.template_running_jobs", "layout.template_ID", "layout.row",
                    "row.template_search",
                ],
                layout: &[
                    LayoutNode { kind: "template_reports_banner", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_running_jobs", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(window, 'scene', new='scene.new', unlink='scene.delete')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("window", "context.window"),
                    ("screen", "context.screen"),
                    ("scene", "window.scene"),
                    ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "scene", "scene.new", "scene.delete", "view_layer", "view_layers", "scene.view_layer_add",
                    "scene.view_layer_remove",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_tool_settings_extra", bases: &["Panel"],
        bl_idname: "TOPBAR_PT_tool_settings_extra",
        bl_label: "Extra Options",
        bl_space_type: "TOPBAR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "Extra options",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'TOPBAR_PT_tool_settings_extra'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_space_type", "'TOPBAR'"),
            ("bl_label", "'Extra Options'"),
            ("bl_description", "'Extra options'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_tool_settings_extra", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "ToolSelectPanelHelper._tool_key_from_context", "ToolSelectPanelHelper._tool_class_from_space_type",
                    "cls._tool_get_active", "item.draw_settings",
                ],
                layout: &[],
                checks: &[("item", "Is None")],
                assignments: &[
                    ("layout", "self.layout"),
                    ("(space_type, mode)", "ToolSelectPanelHelper._tool_key_from_context(context)"),
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
                    ("(item, tool, _)", "cls._tool_get_active(context, space_type, mode, with_icon=True)"),
                ],
                returns: &[""],
                control_flow: &["If"],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_tool_fallback", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Layers",
        bl_space_type: "VIEW_3D",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'VIEW_3D'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Layers'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_tool_fallback", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["ToolSelectPanelHelper.draw_fallback_tool_items", "ToolSelectPanelHelper.draw_active_tool_fallback"],
                layout: &[],
                checks: &[("tool_settings.workspace_tool_type", "Eq 'FALLBACK'")],
                assignments: &[
                    ("layout", "self.layout"),
                    ("tool_settings", "context.tool_settings"),
                    ("tool", "context.tool"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &["FALLBACK"],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_editor_menus", bases: &["Menu"],
        bl_idname: "TOPBAR_MT_editor_menus",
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
            ("bl_idname", "'TOPBAR_MT_editor_menus'"),
            ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_editor_menus", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "getattr", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                    "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_blender", text: "", icon: "BLENDER", args: "('TOPBAR_MT_blender', text='', icon='BLENDER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_blender", text: "Blender", icon: "", args: "('TOPBAR_MT_blender', text='Blender')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file", text: "", icon: "", args: "('TOPBAR_MT_file')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_edit", text: "", icon: "", args: "('TOPBAR_MT_edit')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_render", text: "", icon: "", args: "('TOPBAR_MT_render')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_project", text: "", icon: "", args: "('TOPBAR_MT_project')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_window", text: "", icon: "", args: "('TOPBAR_MT_window')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_help", text: "", icon: "", args: "('TOPBAR_MT_help')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "show_menus", "TOPBAR_MT_blender", "", "BLENDER", "Blender", "TOPBAR_MT_file", "TOPBAR_MT_edit",
                    "TOPBAR_MT_render", "TOPBAR_MT_project", "TOPBAR_MT_window", "TOPBAR_MT_help",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_blender", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Blender",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Blender'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_blender", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.splash", text: "", icon: "", args: "('wm.splash')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.splash_about", text: "", icon: "", args: "('wm.splash_about')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "preferences.app_template_install", text: "Install Application Template...", icon: "", args: "('preferences.app_template_install', text='Install Application Template...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_blender_system", text: "", icon: "", args: "('TOPBAR_MT_blender_system')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "wm.splash", "wm.splash_about", "preferences.app_template_install", "Install Application Template...",
                    "TOPBAR_MT_blender_system",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_cleanup", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Clean Up",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Clean Up'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_cleanup", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &["layout.separator", "layout.operator", "layout.operator"],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.orphans_purge", text: "Purge Unused Data...", icon: "", args: "('outliner.orphans_purge', text='Purge Unused Data...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.orphans_manage", text: "Manage Unused Data...", icon: "", args: "('outliner.orphans_manage', text='Manage Unused Data...')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.orphans_purge", "Purge Unused Data...", "outliner.orphans_manage", "Manage Unused Data...",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file", bases: &["Menu"],
        bl_idname: "",
        bl_label: "File",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'File'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.menu", "layout.operator", "layout.menu", "layout.operator", "layout.menu", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.row", "sub.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.menu", "layout.separator", "layout.menu", "layout.separator",
                    "layout.menu", "layout.menu", "layout.separator", "layout.menu", "layout.menu", "layout.separator",
                    "layout.menu", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_new", text: "New", icon: "FILE_NEW", args: "('TOPBAR_MT_file_new', text='New', text_ctxt=i18n_contexts.id_windowmanager, icon='FILE_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.open_mainfile", text: "Open...", icon: "FILE_FOLDER", args: "('wm.open_mainfile', text='Open...', icon='FILE_FOLDER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_open_recent", text: "", icon: "", args: "('TOPBAR_MT_file_open_recent')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.revert_mainfile", text: "", icon: "", args: "('wm.revert_mainfile')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_recover", text: "", icon: "", args: "('TOPBAR_MT_file_recover')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.save_mainfile", text: "Save", icon: "FILE_TICK", args: "('wm.save_mainfile', text='Save', icon='FILE_TICK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.save_as_mainfile", text: "Save As...", icon: "", args: "('wm.save_as_mainfile', text='Save As...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.save_as_mainfile", text: "Save Copy...", icon: "", args: "('wm.save_as_mainfile', text='Save Copy...')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "wm.save_mainfile", text: "Save Incremental", icon: "", args: "('wm.save_mainfile', text='Save Incremental')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.link", text: "Link...", icon: "LINK_BLEND", args: "('wm.link', text='Link...', icon='LINK_BLEND')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.append", text: "Append...", icon: "APPEND_BLEND", args: "('wm.append', text='Append...', icon='APPEND_BLEND')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_previews", text: "", icon: "", args: "('TOPBAR_MT_file_previews')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_project", text: "", icon: "PROJECT", args: "('TOPBAR_MT_file_project', icon='PROJECT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_import", text: "", icon: "IMPORT", args: "('TOPBAR_MT_file_import', icon='IMPORT')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_export", text: "", icon: "EXPORT", args: "('TOPBAR_MT_file_export', icon='EXPORT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_external_data", text: "", icon: "", args: "('TOPBAR_MT_file_external_data')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_cleanup", text: "", icon: "", args: "('TOPBAR_MT_file_cleanup')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_defaults", text: "", icon: "", args: "('TOPBAR_MT_file_defaults')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.quit_blender", text: "Quit", icon: "QUIT", args: "('wm.quit_blender', text='Quit', icon='QUIT')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                    ("layout.operator_context", "'EXEC_AREA' if context.blend_data.is_saved else 'INVOKE_AREA'"),
                    ("layout.operator('wm.save_mainfile', text='Save', icon='FILE_TICK').show_save_modified_images_dialog", "True"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                    ("layout.operator('wm.save_as_mainfile', text='Save As...').show_save_modified_images_dialog", "True"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                    ("save_copy", "layout.operator('wm.save_as_mainfile', text='Save Copy...')"),
                    ("save_copy.copy", "True"),
                    ("save_copy.show_save_modified_images_dialog", "True"),
                    ("sub", "layout.row()"),
                    ("sub.enabled", "context.blend_data.is_saved"),
                    ("sub.operator_context", "'EXEC_AREA'"),
                    ("save_incremental", "sub.operator('wm.save_mainfile', text='Save Incremental')"),
                    ("save_incremental.incremental", "True"),
                    ("save_incremental.show_save_modified_images_dialog", "True"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                ],
                returns: &[],
                control_flow: &["IfExp"],
                nested: &[],
                strings: &[
                    "INVOKE_AREA", "TOPBAR_MT_file_new", "New", "FILE_NEW", "wm.open_mainfile", "Open...", "FILE_FOLDER",
                    "TOPBAR_MT_file_open_recent", "wm.revert_mainfile", "TOPBAR_MT_file_recover", "EXEC_AREA", "wm.save_mainfile",
                    "Save", "FILE_TICK", "wm.save_as_mainfile", "Save As...", "Save Copy...", "Save Incremental", "wm.link",
                    "Link...", "LINK_BLEND", "wm.append", "Append...", "APPEND_BLEND", "TOPBAR_MT_file_previews",
                    "TOPBAR_MT_file_project", "PROJECT", "TOPBAR_MT_file_import", "IMPORT", "TOPBAR_MT_file_export", "EXPORT",
                    "TOPBAR_MT_file_external_data", "TOPBAR_MT_file_cleanup", "TOPBAR_MT_file_defaults", "wm.quit_blender", "Quit",
                    "QUIT",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_new", bases: &["Menu"],
        bl_idname: "",
        bl_label: "New File",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'New File'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_new", name: "app_template_paths",
                args: &[],
                decorators: &["staticmethod"],
                calls: &[
                    "bpy.utils.app_template_paths", "set", "os.listdir", "d.startswith", "os.path.join", "os.path.isdir",
                    "app_templates.add", "sorted",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("template_paths", "bpy.utils.app_template_paths()"),
                    ("app_templates", "set()"),
                    ("template", "os.path.join(path, d)"),
                ],
                returns: &["sorted(app_templates)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &["__", "."],
            },
            MethodDef {
                owner: "TOPBAR_MT_file_new", name: "draw_ex",
                args: &["layout", "_context", "use_splash=False", "use_more=False"],
                decorators: &["staticmethod"],
                calls: &[
                    "TOPBAR_MT_file_new.app_template_paths", "len", "layout.operator", "layout.operator", "bpy.path.display_name",
                    "iface_", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.read_homefile", text: "General", icon: "FILE_NEW", args: "('wm.read_homefile', text='General', icon='FILE_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.read_homefile", text: "bpy.path.display_name(iface_(d))", icon: "icon", args: "('wm.read_homefile', text=bpy.path.display_name(iface_(d)), icon=icon)" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_templates_more", text: "More...", icon: "", args: "('TOPBAR_MT_templates_more', text='More...')" },
                ],
                checks: &[
                    ("len(paths)", "Gt splash_limit - 1"),
                    ("d", "Eq '2D_Animation'"),
                    ("d", "Eq 'Sculpting'"),
                    ("d", "Eq 'Storyboarding'"),
                    ("d", "Eq 'VFX'"),
                    ("d", "Eq 'Video_Editing'"),
                ],
                assignments: &[
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("paths", "TOPBAR_MT_file_new.app_template_paths()"),
                    ("splash_limit", "6"),
                    ("show_more", "len(paths) > splash_limit - 1"),
                    ("paths", "paths[:splash_limit - 2]"),
                    ("paths", "paths[splash_limit - 2:]"),
                    ("show_more", "False"),
                    ("show_more", "False"),
                    ("props", "layout.operator('wm.read_homefile', text='General', icon='FILE_NEW')"),
                    ("props.app_template", "''"),
                    ("icon", "'FILE_NEW'"),
                    ("icon", "'GREASEPENCIL_LAYER_GROUP'"),
                    ("icon", "'SCULPTMODE_HLT'"),
                    ("icon", "'GREASEPENCIL'"),
                    ("icon", "'TRACKER'"),
                    ("icon", "'SEQUENCE'"),
                    ("props", "layout.operator('wm.read_homefile', text=bpy.path.display_name(iface_(d)), icon=icon)"),
                    ("props.app_template", "d"),
                    ("layout.operator_context", "'EXEC_DEFAULT'"),
                ],
                returns: &[],
                control_flow: &["If", "For"],
                nested: &[],
                strings: &[
                    "INVOKE_DEFAULT", "wm.read_homefile", "General", "FILE_NEW", "", "2D_Animation", "GREASEPENCIL_LAYER_GROUP",
                    "Sculpting", "SCULPTMODE_HLT", "Storyboarding", "GREASEPENCIL", "VFX", "TRACKER", "Video_Editing", "SEQUENCE",
                    "EXEC_DEFAULT", "TOPBAR_MT_templates_more", "More...",
                ],
            },
            MethodDef {
                owner: "TOPBAR_MT_file_new", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["TOPBAR_MT_file_new.draw_ex"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_recover", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Recover",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Recover'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_recover", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &["layout.operator", "layout.operator"],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.recover_last_session", text: "Last Session", icon: "RECOVER_LAST", args: "('wm.recover_last_session', text='Last Session', icon='RECOVER_LAST')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.recover_auto_save", text: "Auto Save...", icon: "", args: "('wm.recover_auto_save', text='Auto Save...')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &["wm.recover_last_session", "Last Session", "RECOVER_LAST", "wm.recover_auto_save", "Auto Save..."],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_defaults", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Defaults",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Defaults'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_defaults", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "any", "bpy.utils.app_template_paths", "layout.label", "iface_", "bpy.path.display_name", "layout.operator",
                    "bpy.path.display_name", "iface_", "layout.operator", "layout.operator",
                    "iface_('Load Factory {:s} Settings', i18n_contexts.operator_default).format", "iface_", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "iface_(bpy.path.display_name(app_template, has_ext=False), i18n_contexts.id_workspace)", icon: "", args: "(text=iface_(bpy.path.display_name(app_template, has_ext=False), i18n_contexts.id_workspace), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.save_homefile", text: "", icon: "", args: "('wm.save_homefile')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.read_factory_settings", text: "Load Factory Blender Settings", icon: "", args: "('wm.read_factory_settings', text='Load Factory Blender Settings')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.read_factory_settings", text: "iface_('Load Factory {:s} Settings', i18n_contexts.operator_default).format(display_name)", icon: "", args: "('wm.read_factory_settings', text=iface_('Load Factory {:s} Settings', i18n_contexts.operator_default).format(display_name), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.read_factory_settings", text: "", icon: "", args: "('wm.read_factory_settings')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("prefs", "context.preferences"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                    ("app_template", "prefs.app_template"),
                    ("app_template", "None"),
                    ("display_name", "bpy.path.display_name(iface_(app_template))"),
                    ("props", "layout.operator('wm.read_factory_settings', text='Load Factory Blender Settings')"),
                    ("props.app_template", "app_template"),
                    ("props", "layout.operator('wm.read_factory_settings', text=iface_('Load Factory {:s} Settings', i18n_contexts.operator_default).format(display_name), translate=False)"),
                    ("props.app_template", "app_template"),
                    ("props.use_factory_startup_app_template_only", "True"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "INVOKE_AREA", "wm.save_homefile", "wm.read_factory_settings", "Load Factory Blender Settings",
                    "Load Factory {:s} Settings",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_project", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Project",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.editor_preferences",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Project'"),
            ("bl_translation_context", "i18n_contexts.editor_preferences"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_project", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.template_recent_projects",
                    "layout.separator", "layout.operator", "layout.label",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.new", text: "New...", icon: "ADD", args: "('project.new', text='New...', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.open", text: "Open...", icon: "FILE_FOLDER", args: "('project.open', text='Open...', icon='FILE_FOLDER')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "project.close", text: "Close", icon: "", args: "('project.close', text='Close')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.clear_recent_projects", text: "Clear Recent Projects List...", icon: "TRASH", args: "('wm.clear_recent_projects', text='Clear Recent Projects List...', icon='TRASH')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "No Recent Projects", icon: "", args: "(text='No Recent Projects')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "project.new", "New...", "ADD", "project.open", "Open...", "FILE_FOLDER", "project.close", "Close",
                    "wm.clear_recent_projects", "Clear Recent Projects List...", "TRASH", "No Recent Projects",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_blender_system", bases: &["Menu"],
        bl_idname: "",
        bl_label: "System",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'System'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_blender_system", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "script.reload", text: "", icon: "", args: "('script.reload')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.memory_statistics", text: "", icon: "", args: "('wm.memory_statistics')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.debug_menu", text: "", icon: "", args: "('wm.debug_menu')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "wm.redraw_timer", text: "", icon: "", args: "('wm.redraw_timer', 'type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.spacedata_cleanup", text: "", icon: "", args: "('screen.spacedata_cleanup')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.operator_presets_cleanup", text: "", icon: "", args: "('wm.operator_presets_cleanup')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "script.reload", "wm.memory_statistics", "wm.debug_menu", "wm.redraw_timer", "type",
                    "screen.spacedata_cleanup", "wm.operator_presets_cleanup",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_templates_more", bases: &["Menu"],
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
        attrs: &[("bl_label", "'Templates'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_templates_more", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["bpy.types.TOPBAR_MT_file_new.draw_ex"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_import", bases: &["Menu"],
        bl_idname: "TOPBAR_MT_file_import",
        bl_label: "Import",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'TOPBAR_MT_file_import'"),
            ("bl_label", "'Import'"),
            ("bl_owner_use_filter", "False"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_import", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "self.layout.operator", "FileHandler.label_with_extensions", "self.layout.operator",
                    "FileHandler.label_with_extensions", "self.layout.operator", "FileHandler.label_with_extensions",
                    "self.layout.operator", "FileHandler.label_with_extensions", "self.layout.operator",
                    "FileHandler.label_with_extensions", "self.layout.operator", "FileHandler.label_with_extensions",
                    "self.layout.operator", "FileHandler.label_with_extensions", "self.layout.operator",
                    "FileHandler.label_with_extensions", "self.layout.operator", "FileHandler.label_with_extensions",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.alembic_import", text: "FileHandler.label_with_extensions('IO_FH_alembic')", icon: "", args: "('wm.alembic_import', text=FileHandler.label_with_extensions('IO_FH_alembic'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.usd_import", text: "FileHandler.label_with_extensions('IO_FH_usd')", icon: "", args: "('wm.usd_import', text=FileHandler.label_with_extensions('IO_FH_usd'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.grease_pencil_import_svg", text: "FileHandler.label_with_extensions('IO_FH_grease_pencil_svg')", icon: "", args: "('wm.grease_pencil_import_svg', text=FileHandler.label_with_extensions('IO_FH_grease_pencil_svg'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.obj_import", text: "FileHandler.label_with_extensions('IO_FH_obj')", icon: "", args: "('wm.obj_import', text=FileHandler.label_with_extensions('IO_FH_obj'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.ply_import", text: "FileHandler.label_with_extensions('IO_FH_ply')", icon: "", args: "('wm.ply_import', text=FileHandler.label_with_extensions('IO_FH_ply'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.spz_import", text: "FileHandler.label_with_extensions('IO_FH_spz')", icon: "", args: "('wm.spz_import', text=FileHandler.label_with_extensions('IO_FH_spz'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.stl_import", text: "FileHandler.label_with_extensions('IO_FH_stl')", icon: "", args: "('wm.stl_import', text=FileHandler.label_with_extensions('IO_FH_stl'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.fbx_import", text: "FileHandler.label_with_extensions('IO_FH_fbx')", icon: "", args: "('wm.fbx_import', text=FileHandler.label_with_extensions('IO_FH_fbx'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.otio_import", text: "FileHandler.label_with_extensions('IO_FH_otio')", icon: "", args: "('wm.otio_import', text=FileHandler.label_with_extensions('IO_FH_otio'), translate=False)" },
                ],
                checks: &[],
                assignments: &[("FileHandler", "bpy.types.FileHandler")],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "wm.alembic_import", "IO_FH_alembic", "wm.usd_import", "IO_FH_usd", "wm.grease_pencil_import_svg",
                    "IO_FH_grease_pencil_svg", "wm.obj_import", "IO_FH_obj", "wm.ply_import", "IO_FH_ply", "wm.spz_import",
                    "IO_FH_spz", "wm.stl_import", "IO_FH_stl", "wm.fbx_import", "IO_FH_fbx", "wm.otio_import", "IO_FH_otio",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_export", bases: &["Menu"],
        bl_idname: "TOPBAR_MT_file_export",
        bl_label: "Export",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'TOPBAR_MT_file_export'"),
            ("bl_label", "'Export'"),
            ("bl_owner_use_filter", "False"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_export", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "self.layout.row", "row.operator", "self.layout.separator", "self.layout.operator",
                    "FileHandler.label_with_extensions", "self.layout.operator", "FileHandler.label_with_extensions",
                    "self.layout.operator", "self.layout.operator", "self.layout.operator", "FileHandler.label_with_extensions",
                    "self.layout.operator", "FileHandler.label_with_extensions", "self.layout.operator",
                    "FileHandler.label_with_extensions", "self.layout.operator", "FileHandler.label_with_extensions",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "self.layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "row", target: "wm.collection_export_all", text: "", icon: "", args: "('wm.collection_export_all')" },
                    LayoutNode { kind: "separator", receiver: "self.layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.alembic_export", text: "FileHandler.label_with_extensions('IO_FH_alembic')", icon: "", args: "('wm.alembic_export', text=FileHandler.label_with_extensions('IO_FH_alembic'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.usd_export", text: "FileHandler.label_with_extensions('IO_FH_usd')", icon: "", args: "('wm.usd_export', text=FileHandler.label_with_extensions('IO_FH_usd'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.grease_pencil_export_svg", text: "Grease Pencil as SVG", icon: "", args: "('wm.grease_pencil_export_svg', text='Grease Pencil as SVG')" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.grease_pencil_export_pdf", text: "Grease Pencil as PDF", icon: "", args: "('wm.grease_pencil_export_pdf', text='Grease Pencil as PDF')" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.obj_export", text: "FileHandler.label_with_extensions('IO_FH_obj')", icon: "", args: "('wm.obj_export', text=FileHandler.label_with_extensions('IO_FH_obj'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.ply_export", text: "FileHandler.label_with_extensions('IO_FH_ply')", icon: "", args: "('wm.ply_export', text=FileHandler.label_with_extensions('IO_FH_ply'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.stl_export", text: "FileHandler.label_with_extensions('IO_FH_stl')", icon: "", args: "('wm.stl_export', text=FileHandler.label_with_extensions('IO_FH_stl'), translate=False)" },
                    LayoutNode { kind: "operator", receiver: "self.layout", target: "wm.otio_export", text: "FileHandler.label_with_extensions('IO_FH_otio')", icon: "", args: "('wm.otio_export', text=FileHandler.label_with_extensions('IO_FH_otio'), translate=False)" },
                ],
                checks: &[],
                assignments: &[
                    ("FileHandler", "bpy.types.FileHandler"),
                    ("row", "self.layout.row()"),
                    ("row.enabled", "context.view_layer.has_export_collections"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "wm.collection_export_all", "wm.alembic_export", "IO_FH_alembic", "wm.usd_export", "IO_FH_usd",
                    "wm.grease_pencil_export_svg", "Grease Pencil as SVG", "wm.grease_pencil_export_pdf", "Grease Pencil as PDF",
                    "wm.obj_export", "IO_FH_obj", "wm.ply_export", "IO_FH_ply", "wm.stl_export", "IO_FH_stl", "wm.otio_export",
                    "IO_FH_otio",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_external_data", bases: &["Menu"],
        bl_idname: "",
        bl_label: "External Data",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'External Data'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_external_data", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.row", "pack_all.operator", "layout.row", "unpack_all.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.autopack_toggle", text: "", icon: "icon", args: "('file.autopack_toggle', icon=icon)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pack_all", target: "file.pack_all", text: "", icon: "", args: "('file.pack_all')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "unpack_all", target: "file.unpack_all", text: "", icon: "", args: "('file.unpack_all')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.pack_libraries", text: "", icon: "", args: "('file.pack_libraries')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.unpack_libraries", text: "", icon: "", args: "('file.unpack_libraries')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.make_paths_relative", text: "", icon: "", args: "('file.make_paths_relative')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.make_paths_absolute", text: "", icon: "", args: "('file.make_paths_absolute')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.report_missing_files", text: "", icon: "", args: "('file.report_missing_files')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "file.find_missing_files", text: "Find Missing Files...", icon: "", args: "('file.find_missing_files', text='Find Missing Files...')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("icon", "'CHECKBOX_HLT' if bpy.data.use_autopack else 'CHECKBOX_DEHLT'"),
                    ("pack_all", "layout.row()"),
                    ("pack_all.active", "not bpy.data.use_autopack"),
                    ("unpack_all", "layout.row()"),
                    ("unpack_all.active", "not bpy.data.use_autopack"),
                ],
                returns: &[],
                control_flow: &["IfExp"],
                nested: &[],
                strings: &[
                    "CHECKBOX_HLT", "CHECKBOX_DEHLT", "file.autopack_toggle", "file.pack_all", "file.unpack_all",
                    "file.pack_libraries", "file.unpack_libraries", "file.make_paths_relative", "file.make_paths_absolute",
                    "file.report_missing_files", "file.find_missing_files", "Find Missing Files...",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_previews", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Data Previews",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Data Previews'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_previews", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.previews_ensure", text: "", icon: "FILE_REFRESH", args: "('wm.previews_ensure', icon='FILE_REFRESH')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.previews_batch_generate", text: "Batch-Generate Previews...", icon: "", args: "('wm.previews_batch_generate', text='Batch-Generate Previews...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.previews_clear", text: "Clear Data-Block Previews...", icon: "", args: "('wm.previews_clear', text='Clear Data-Block Previews...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.previews_batch_clear", text: "Batch-Clear Previews...", icon: "", args: "('wm.previews_batch_clear', text='Batch-Clear Previews...')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "wm.previews_ensure", "FILE_REFRESH", "wm.previews_batch_generate", "Batch-Generate Previews...",
                    "wm.previews_clear", "Clear Data-Block Previews...", "wm.previews_batch_clear", "Batch-Clear Previews...",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_render", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Render",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Render'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_render", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "getattr", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.render", text: "Render Image", icon: "RENDER_STILL", args: "('render.render', text='Render Image', icon='RENDER_STILL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.render", text: "Render Animation", icon: "RENDER_ANIMATION", args: "('render.render', text='Render Animation', icon='RENDER_ANIMATION')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.render", text: "Render Sequencer Image", icon: "RENDER_STILL", args: "('render.render', text='Render Sequencer Image', icon='RENDER_STILL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.render", text: "Render Sequencer Animation", icon: "RENDER_ANIMATION", args: "('render.render', text='Render Sequencer Animation', icon='RENDER_ANIMATION')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "sound.mixdown", text: "Render Audio...", icon: "", args: "('sound.mixdown', text='Render Audio...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.view_show", text: "View Render", icon: "", args: "('render.view_show', text='View Render')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "render.play_rendered_anim", text: "View Animation", icon: "", args: "('render.play_rendered_anim', text='View Animation')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- rd", target: "use_lock_interface", text: "Lock Interface", icon: "", args: "(rd, 'use_lock_interface', text='Lock Interface')" },
                ],
                checks: &[("seq_scene", "NotEq scene")],
                assignments: &[
                    ("layout", "self.layout"),
                    ("rd", "context.scene.render"),
                    ("scene", "context.scene"),
                    ("seq_scene", "context.sequencer_scene"),
                    ("strips", "getattr(context, 'strips', ())"),
                    ("can_render_seq", "seq_scene and seq_scene.render.use_sequencer and strips"),
                    ("layout.operator('render.render', text='Render Image', icon='RENDER_STILL').use_viewport", "True"),
                    ("props", "layout.operator('render.render', text='Render Animation', icon='RENDER_ANIMATION')"),
                    ("props.animation", "True"),
                    ("props.use_viewport", "True"),
                    ("props", "layout.operator('render.render', text='Render Sequencer Image', icon='RENDER_STILL')"),
                    ("props.use_viewport", "True"),
                    ("props.use_sequencer_scene", "True"),
                    ("props", "layout.operator('render.render', text='Render Sequencer Animation', icon='RENDER_ANIMATION')"),
                    ("props.animation", "True"),
                    ("props.use_viewport", "True"),
                    ("props.use_sequencer_scene", "True"),
                ],
                returns: &[],
                control_flow: &["BoolOp", "If"],
                nested: &[],
                strings: &[
                    "strips", "render.render", "Render Image", "RENDER_STILL", "Render Animation", "RENDER_ANIMATION",
                    "Render Sequencer Image", "Render Sequencer Animation", "sound.mixdown", "Render Audio...", "render.view_show",
                    "View Render", "render.play_rendered_anim", "View Animation", "use_lock_interface", "Lock Interface",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_edit", bases: &["Menu"],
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
        attrs: &[("bl_label", "'Edit'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_edit", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.menu", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.prop", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.undo", text: "", icon: "LOOP_BACK", args: "('ed.undo', icon='LOOP_BACK')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "ed.redo", text: "", icon: "LOOP_FORWARDS", args: "('ed.redo', icon='LOOP_FORWARDS')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_undo_history", text: "", icon: "", args: "('TOPBAR_MT_undo_history')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.redo_last", text: "Adjust Last Operation...", icon: "", args: "('screen.redo_last', text='Adjust Last Operation...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.repeat_last", text: "", icon: "", args: "('screen.repeat_last')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.repeat_history", text: "Repeat History...", icon: "", args: "('screen.repeat_history', text='Repeat History...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.search_menu", text: "Menu Search...", icon: "VIEWZOOM", args: "('wm.search_menu', text='Menu Search...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.search_operator", text: "Operator Search...", icon: "", args: "('wm.search_operator', text='Operator Search...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename Active Item...", icon: "", args: "('wm.call_panel', text='Rename Active Item...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.batch_rename", text: "Batch Rename...", icon: "", args: "('wm.batch_rename', text='Batch Rename...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "lock_object_mode", text: "", icon: "", args: "(tool_settings, 'lock_object_mode')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.userpref_show", text: "Preferences...", icon: "PREFERENCES", args: "('screen.userpref_show', text='Preferences...', icon='PREFERENCES')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("show_developer", "context.preferences.view.show_developer_ui"),
                    ("props", "layout.operator('wm.call_panel', text='Rename Active Item...')"),
                    ("props.name", "'TOPBAR_PT_name'"),
                    ("props.keep_open", "False"),
                    ("tool_settings", "context.tool_settings"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "ed.undo", "LOOP_BACK", "ed.redo", "LOOP_FORWARDS", "TOPBAR_MT_undo_history", "screen.redo_last",
                    "Adjust Last Operation...", "screen.repeat_last", "screen.repeat_history", "Repeat History...",
                    "wm.search_menu", "Menu Search...", "VIEWZOOM", "wm.search_operator", "Operator Search...", "wm.call_panel",
                    "Rename Active Item...", "TOPBAR_PT_name", "wm.batch_rename", "Batch Rename...", "lock_object_mode",
                    "screen.userpref_show", "Preferences...", "PREFERENCES",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_project", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Project",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.editor_preferences",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Project'"),
            ("bl_translation_context", "i18n_contexts.editor_preferences"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_project", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &["layout.operator"],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.project_settings_show", text: "Settings...", icon: "PREFERENCES", args: "('screen.project_settings_show', text='Settings...', icon='PREFERENCES')" },
                ],
                checks: &[],
                assignments: &[("layout", "self.layout")],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &["screen.project_settings_show", "Settings...", "PREFERENCES"],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_window", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Window",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Window'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_window", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.prop", "layout.separator", "layout.operator",
                    "operator_context", "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.window_new", text: "", icon: "", args: "('wm.window_new')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.window_new_main", text: "", icon: "", args: "('wm.window_new_main')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.window_fullscreen_toggle", text: "", icon: "FULLSCREEN_ENTER", args: "('wm.window_fullscreen_toggle', icon='FULLSCREEN_ENTER')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.workspace_cycle", text: "Next Workspace", icon: "", args: "('screen.workspace_cycle', text='Next Workspace')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.workspace_cycle", text: "Previous Workspace", icon: "", args: "('screen.workspace_cycle', text='Previous Workspace')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- context.screen", target: "show_statusbar", text: "", icon: "", args: "(context.screen, 'show_statusbar')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.screenshot", text: "Save Screenshot...", icon: "", args: "('screen.screenshot', text='Save Screenshot...')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.screenshot_area", text: "Save Screenshot (Editor)...", icon: "", args: "('screen.screenshot_area', text='Save Screenshot (Editor)...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.console_toggle", text: "", icon: "CONSOLE", args: "('wm.console_toggle', icon='CONSOLE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.set_stereo_3d", text: "", icon: "", args: "('wm.set_stereo_3d')" },
                ],
                checks: &[("sys.platform[:3]", "Eq 'win'")],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('screen.workspace_cycle', text='Next Workspace').direction", "'NEXT'"),
                    ("layout.operator('screen.workspace_cycle', text='Previous Workspace').direction", "'PREV'"),
                ],
                returns: &[],
                control_flow: &["With", "If"],
                nested: &[],
                strings: &[
                    "wm.window_new", "wm.window_new_main", "wm.window_fullscreen_toggle", "FULLSCREEN_ENTER",
                    "screen.workspace_cycle", "Next Workspace", "NEXT", "Previous Workspace", "PREV", "show_statusbar",
                    "screen.screenshot", "Save Screenshot...", "INVOKE_SCREEN", "screen.screenshot_area",
                    "Save Screenshot (Editor)...", "win", "wm.console_toggle", "CONSOLE", "wm.set_stereo_3d",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_help", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Help",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Help'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_help", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open_preset", text: "Manual", icon: "URL", args: "('wm.url_open_preset', text='Manual', icon='URL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open", text: "Support", icon: "", args: "('wm.url_open', text='Support')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open", text: "User Communities", icon: "", args: "('wm.url_open', text='User Communities')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open", text: "Get Involved", icon: "", args: "('wm.url_open', text='Get Involved')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open_preset", text: "Release Notes", icon: "", args: "('wm.url_open_preset', text='Release Notes')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open", text: "Developer Documentation", icon: "URL", args: "('wm.url_open', text='Developer Documentation', icon='URL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open", text: "Developer Community", icon: "", args: "('wm.url_open', text='Developer Community')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open_preset", text: "Python API Reference", icon: "", args: "('wm.url_open_preset', text='Python API Reference')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.operator_cheat_sheet", text: "", icon: "TEXT", args: "('wm.operator_cheat_sheet', icon='TEXT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.url_open_preset", text: "Report a Bug", icon: "URL", args: "('wm.url_open_preset', text='Report a Bug', icon='URL')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.sysinfo", text: "", icon: "", args: "('wm.sysinfo')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("show_developer", "context.preferences.view.show_developer_ui"),
                    ("layout.operator('wm.url_open_preset', text='Manual', icon='URL').type", "'MANUAL'"),
                    ("layout.operator('wm.url_open', text='Support').url", "'https://www.blender.org/support'"),
                    ("layout.operator('wm.url_open', text='User Communities').url", "'https://www.blender.org/community/'"),
                    ("layout.operator('wm.url_open', text='Get Involved').url", "'https://www.blender.org/get-involved/'"),
                    ("layout.operator('wm.url_open_preset', text='Release Notes').type", "'RELEASE_NOTES'"),
                    ("layout.operator('wm.url_open', text='Developer Documentation', icon='URL').url", "'https://developer.blender.org/docs/'"),
                    ("layout.operator('wm.url_open', text='Developer Community').url", "'https://devtalk.blender.org'"),
                    ("layout.operator('wm.url_open_preset', text='Python API Reference').type", "'API'"),
                    ("layout.operator('wm.url_open_preset', text='Report a Bug', icon='URL').type", "'BUG'"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "wm.url_open_preset", "Manual", "URL", "MANUAL", "wm.url_open", "Support", "https://www.blender.org/support",
                    "User Communities", "https://www.blender.org/community/", "Get Involved",
                    "https://www.blender.org/get-involved/", "Release Notes", "RELEASE_NOTES", "Developer Documentation",
                    "https://developer.blender.org/docs/", "Developer Community", "https://devtalk.blender.org",
                    "Python API Reference", "API", "wm.operator_cheat_sheet", "TEXT", "Report a Bug", "BUG", "wm.sysinfo",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_file_context_menu", bases: &["Menu"],
        bl_idname: "",
        bl_label: "File",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'File'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_file_context_menu", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.menu", "layout.operator", "layout.menu", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.menu", "layout.menu", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_new", text: "New", icon: "FILE_NEW", args: "('TOPBAR_MT_file_new', text='New', text_ctxt=i18n_contexts.id_windowmanager, icon='FILE_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.open_mainfile", text: "Open...", icon: "FILE_FOLDER", args: "('wm.open_mainfile', text='Open...', icon='FILE_FOLDER')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_open_recent", text: "", icon: "", args: "('TOPBAR_MT_file_open_recent')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.link", text: "Link...", icon: "LINK_BLEND", args: "('wm.link', text='Link...', icon='LINK_BLEND')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.append", text: "Append...", icon: "APPEND_BLEND", args: "('wm.append', text='Append...', icon='APPEND_BLEND')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_import", text: "", icon: "IMPORT", args: "('TOPBAR_MT_file_import', icon='IMPORT')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "TOPBAR_MT_file_export", text: "", icon: "EXPORT", args: "('TOPBAR_MT_file_export', icon='EXPORT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.userpref_show", text: "Preferences...", icon: "PREFERENCES", args: "('screen.userpref_show', text='Preferences...', icon='PREFERENCES')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator_context", "'INVOKE_AREA'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "INVOKE_AREA", "TOPBAR_MT_file_new", "New", "FILE_NEW", "wm.open_mainfile", "Open...", "FILE_FOLDER",
                    "TOPBAR_MT_file_open_recent", "wm.link", "Link...", "LINK_BLEND", "wm.append", "Append...", "APPEND_BLEND",
                    "TOPBAR_MT_file_import", "IMPORT", "TOPBAR_MT_file_export", "EXPORT", "screen.userpref_show", "Preferences...",
                    "PREFERENCES",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_MT_workspace_menu", bases: &["Menu"],
        bl_idname: "",
        bl_label: "Workspace",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Workspace'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_MT_workspace_menu", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[
                    "layout.operator", "len", "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.duplicate", text: "Duplicate", icon: "DUPLICATE", args: "('workspace.duplicate', text='Duplicate', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.reorder_to_front", text: "Reorder to Front", icon: "TRIA_LEFT_BAR", args: "('workspace.reorder_to_front', text='Reorder to Front', icon='TRIA_LEFT_BAR')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.reorder_to_left_right", text: "Reorder to Left", icon: "TRIA_LEFT", args: "('workspace.reorder_to_left_right', text='Reorder to Left', icon='TRIA_LEFT')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.reorder_to_left_right", text: "Reorder to Right", icon: "TRIA_RIGHT", args: "('workspace.reorder_to_left_right', text='Reorder to Right', icon='TRIA_RIGHT')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.reorder_to_back", text: "Reorder to Back", icon: "TRIA_RIGHT_BAR", args: "('workspace.reorder_to_back', text='Reorder to Back', icon='TRIA_RIGHT_BAR')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.workspace_cycle", text: "Previous Workspace", icon: "", args: "('screen.workspace_cycle', text='Previous Workspace')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "screen.workspace_cycle", text: "Next Workspace", icon: "", args: "('screen.workspace_cycle', text='Next Workspace')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.delete_all_others", text: "", icon: "", args: "('workspace.delete_all_others')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "workspace.delete", text: "Delete", icon: "X", args: "('workspace.delete', text='Delete', icon='X')" },
                ],
                checks: &[("len(bpy.data.workspaces)", "LtE 1")],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('workspace.reorder_to_left_right', text='Reorder to Left', icon='TRIA_LEFT').direction", "'LEFT'"),
                    ("layout.operator('workspace.reorder_to_left_right', text='Reorder to Right', icon='TRIA_RIGHT').direction", "'RIGHT'"),
                    ("props", "layout.operator('screen.workspace_cycle', text='Previous Workspace')"),
                    ("props.direction", "'PREV'"),
                    ("props", "layout.operator('screen.workspace_cycle', text='Next Workspace')"),
                    ("props.direction", "'NEXT'"),
                ],
                returns: &[""],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "workspace.duplicate", "Duplicate", "DUPLICATE", "workspace.reorder_to_front", "Reorder to Front",
                    "TRIA_LEFT_BAR", "workspace.reorder_to_left_right", "Reorder to Left", "TRIA_LEFT", "LEFT", "Reorder to Right",
                    "TRIA_RIGHT", "RIGHT", "workspace.reorder_to_back", "Reorder to Back", "TRIA_RIGHT_BAR",
                    "screen.workspace_cycle", "Previous Workspace", "PREV", "Next Workspace", "NEXT",
                    "workspace.delete_all_others", "workspace.delete", "Delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_gpencil_primitive", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Primitives",
        bl_space_type: "VIEW_3D",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'VIEW_3D'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Primitives'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_gpencil_primitive", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["layout.template_curve_mapping"],
                layout: &[
                    LayoutNode { kind: "template_curve_mapping", receiver: "layout", target: "", text: "", icon: "", args: "(settings, 'thickness_primitive_curve', brush=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("settings", "context.tool_settings.gpencil_sculpt"),
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &["thickness_primitive_curve"],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_name", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Rename Active Item",
        bl_space_type: "TOPBAR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TOPBAR'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Rename Active Item'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_name", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.row", "row.label", "layout.label", "row_with_icon", "row.prop", "layout.label", "row_with_icon",
                    "row.prop", "layout.label", "next", "row_with_icon", "row.prop", "layout.label", "row_with_icon", "row.prop",
                    "layout.label", "row_with_icon", "row.prop", "layout.label", "row_with_icon", "row.prop", "row_with_icon",
                    "row.label",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "icon", args: "(icon=icon)" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Sequence Strip Name", icon: "", args: "(text='Sequence Strip Name')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Node Label", icon: "", args: "(text='Node Label')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "label", text: "", icon: "", args: "(item, 'label', text='')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "NLA Strip Name", icon: "", args: "(text='NLA Strip Name')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Bone Name", icon: "", args: "(text='Bone Name')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Bone Name", icon: "", args: "(text='Bone Name')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='')" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Object Name", icon: "", args: "(text='Object Name')" },
                    LayoutNode { kind: "prop", receiver: "row <- item", target: "name", text: "", icon: "", args: "(item, 'name', text='')" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "No active item", icon: "", args: "(text='No active item')" },
                ],
                checks: &[
                    ("space", "Is None"),
                    ("space_type", "Eq 'SEQUENCE_EDITOR'"),
                    ("space_type", "Eq 'NODE_EDITOR'"),
                    ("space_type", "Eq 'NLA_EDITOR'"),
                    ("mode", "Eq 'POSE'"),
                    ("mode", "Eq 'WEIGHT_PAINT'"),
                    ("mode", "Eq 'EDIT_ARMATURE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("row", "layout.row()"),
                    ("row.activate_init", "True"),
                    ("mode", "context.mode"),
                    ("space", "context.space_data"),
                    ("space_type", "None if space is None else space.type"),
                    ("found", "False"),
                    ("item", "context.active_strip"),
                    ("row", "row_with_icon(layout, 'SEQUENCE')"),
                    ("found", "True"),
                    ("item", "context.active_node"),
                    ("row", "row_with_icon(layout, 'NODE')"),
                    ("found", "True"),
                    ("item", "next((strip for strip in context.selected_nla_strips if strip.active), None)"),
                    ("row", "row_with_icon(layout, 'NLA')"),
                    ("found", "True"),
                    ("item", "context.active_pose_bone"),
                    ("row", "row_with_icon(layout, 'BONE_DATA')"),
                    ("found", "True"),
                    ("item", "context.active_bone"),
                    ("row", "row_with_icon(layout, 'BONE_DATA')"),
                    ("found", "True"),
                    ("item", "context.object"),
                    ("row", "row_with_icon(layout, 'OBJECT_DATA')"),
                    ("found", "True"),
                    ("row", "row_with_icon(layout, 'ERROR')"),
                ],
                returns: &["row"],
                control_flow: &["IfExp", "If", "GeneratorExp", "BoolOp"],
                nested: &["row_with_icon"],
                strings: &[
                    "SEQUENCE_EDITOR", "Sequence Strip Name", "SEQUENCE", "name", "", "NODE_EDITOR", "Node Label", "NODE", "label",
                    "NLA_EDITOR", "NLA Strip Name", "NLA", "POSE", "WEIGHT_PAINT", "Bone Name", "BONE_DATA", "EDIT_ARMATURE",
                    "Object Name", "OBJECT_DATA", "ERROR", "No active item",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_name_marker", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Rename Marker",
        bl_space_type: "TOPBAR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'TOPBAR'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Rename Marker'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_name_marker", name: "get_selected_marker",
                args: &["context"],
                decorators: &["staticmethod"],
                calls: &["context.temp_override"],
                layout: &[],
                checks: &[("sd.type", "Eq 'SEQUENCE_EDITOR'")],
                assignments: &[("sd", "context.space_data")],
                returns: &[
                    "context.selected_markers[0] if context.selected_markers else None",
                    "context.selected_markers[0] if context.selected_markers else None",
                ],
                control_flow: &["If", "With", "IfExp"],
                nested: &[],
                strings: &["SEQUENCE_EDITOR"],
            },
            MethodDef {
                owner: "TOPBAR_PT_name_marker", name: "row_with_icon",
                args: &["layout", "icon"],
                decorators: &["staticmethod"],
                calls: &["layout.row", "row.label"],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "icon", args: "(icon=icon)" },
                ],
                checks: &[],
                assignments: &[
                    ("row", "layout.row()"),
                    ("row.activate_init", "True"),
                ],
                returns: &["row"],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "TOPBAR_PT_name_marker", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.label", "self.row_with_icon", "row.label", "self.get_selected_marker", "self.row_with_icon",
                    "row.label", "self.row_with_icon", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Marker Name", icon: "", args: "(text='Marker Name')" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "label", icon: "", args: "(text=label)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "No active marker", icon: "", args: "(text='No active marker')" },
                    LayoutNode { kind: "prop", receiver: "row <- marker", target: "name", text: "", icon: "", args: "(marker, 'name', text='')" },
                ],
                checks: &[
                    ("marker", "Is None"),
                    ("marker.camera", "IsNot None"),
                    ("marker.id_data.id_type", "Eq 'ACTION'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("scene", "context.scene"),
                    ("row", "self.row_with_icon(layout, 'ERROR')"),
                    ("label", "'Markers are locked'"),
                    ("marker", "self.get_selected_marker(context)"),
                    ("row", "self.row_with_icon(layout, 'ERROR')"),
                    ("icon", "'TIME'"),
                    ("icon", "'CAMERA_DATA'"),
                    ("icon", "'ARMATURE_DATA'"),
                    ("row", "self.row_with_icon(layout, icon)"),
                ],
                returns: &["", ""],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "Marker Name", "ERROR", "Markers are locked", "No active marker", "TIME", "CAMERA_DATA", "ACTION",
                    "ARMATURE_DATA", "name", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "TOPBAR_PT_grease_pencil_layers", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Layers",
        bl_space_type: "VIEW_3D",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'VIEW_3D'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Layers'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TOPBAR_PT_grease_pencil_layers", name: "poll",
                args: &["cls", "context"],
                decorators: &["classmethod"],
                calls: &[],
                layout: &[],
                checks: &[
                    ("object", "Is None"),
                    ("object.type", "NotEq 'GREASEPENCIL'"),
                ],
                assignments: &[("object", "context.object")],
                returns: &["False", "False", "True"],
                control_flow: &["If"],
                nested: &[],
                strings: &["GREASEPENCIL"],
            },
            MethodDef {
                owner: "TOPBAR_PT_grease_pencil_layers", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["DATA_PT_grease_pencil_layers.draw_settings"],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("grease_pencil", "context.object.data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 28);
        assert_eq!(REGISTERED_CLASSES.len(), 28);
        assert_eq!(headers().len(), 1);
        assert!(menus().len() > panels().len());
        assert!(is_registered("TOPBAR_HT_upper_bar"));
    }

    #[test]
    fn file_menu_contents() {
        let file = class_by_name("TOPBAR_MT_file").unwrap();
        assert_eq!(file.bl_label, "File");
        let subs = sub_menus_of("TOPBAR_MT_file");
        assert!(subs.contains(&"TOPBAR_MT_file_new"));
        assert!(subs.contains(&"TOPBAR_MT_file_import"));
        assert!(subs.contains(&"TOPBAR_MT_file_export"));
        assert!(operators_of("TOPBAR_MT_file").contains(&"wm.save_mainfile"));
    }

    #[test]
    fn editor_menus_and_help() {
        assert!(sub_menus_of("TOPBAR_MT_editor_menus").contains(&"TOPBAR_MT_file"));
        assert!(operators_of("TOPBAR_MT_help").contains(&"wm.url_open"));
        assert!(layout_node_count() > 150);
        assert_eq!(sub_menus_of("NO_SUCH_MENU"), Vec::<&str>::new());
    }
}
