//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/__init__.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/__init__.py";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["importlib: reload", "bpy", "translation_update: .properties_output: RENDER_PT_format", "register: bpy.utils: register_class", "register: bpy.props: EnumProperty, StringProperty", "register: bpy.types: WindowManager", "register.addon_filter_items: addon_utils", "unregister: bpy.utils: unregister_class", "UI_UL_list.filter_items_by_name: fnmatch", "UI_UL_list.filter_items_by_name: re"];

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
        name: "UI_UL_list", bases: &["bpy.types.UIList"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "filter_items_by_name", args: &["pattern", "bitflag", "items", "propname='name'", "flags=None", "reverse=False"], decorators: &["staticmethod"],
            calls: &["len", "re.compile", "fnmatch.translate", "enumerate", "getattr", "bool", "pattern_regex.match"],
            layout: &[],
            checks: &[("if", "not pattern or not items"), ("flags", "Is None"), ("bool(name and pattern_regex.match(name))", "IsNot reverse")], assignments: &[("flags", "[0] * len(items)"), ("pattern_regex", "re.compile(fnmatch.translate('*' + pattern + '*'), re.IGNORECASE)"), ("for (i, item)", "enumerate(items)"), ("name", "getattr(item, propname, None)"), ("flags[i] BitOr", "bitflag")],
            returns: &["flags or []", "flags"], raises: &[], control_flow: &["if", "if", "for", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "sort_items_helper", args: &["sort_data", "key", "reverse=False"], decorators: &["staticmethod"],
            calls: &["sort_data.sort", "len", "enumerate"],
            layout: &[],
            checks: &[], assignments: &[("neworder", "[None] * len(sort_data)"), ("for (newidx, (orgidx, *_))", "enumerate(sort_data)"), ("neworder[orgidx]", "newidx")],
            returns: &["neworder"], raises: &[], control_flow: &["for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "sort_items_by_name", args: &["cls", "items", "propname='name'"], decorators: &["classmethod"],
            calls: &["getattr", "enumerate", "cls.sort_items_helper", "e[1].lower"],
            layout: &[],
            checks: &[], assignments: &[("_sort", "[(idx, getattr(it, propname, '')) for idx, it in enumerate(items)]")],
            returns: &["cls.sort_items_helper(_sort, lambda e: e[1].lower())"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "UI_MT_list_item_context_menu", bases: &["bpy.types.Menu"], decorators: &[],
        keywords: &[],
        bl_idname: "UI_MT_list_item_context_menu", bl_label: "List Item", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "UI List item context menu definition. Scripts can append/prepend this to\nadd own operators to the context menu. They must check context though, so\ntheir items only draw in a valid context and for the correct UI list."), ("bl_label", "'List Item'"), ("bl_idname", "'UI_MT_list_item_context_menu'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "UI_MT_button_context_menu", bases: &["bpy.types.Menu"], decorators: &[],
        keywords: &[],
        bl_idname: "UI_MT_button_context_menu", bl_label: "List Item", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "UI button context menu definition. Scripts can append/prepend this to\nadd own operators to the context menu. They must check context though, so\ntheir items only draw in a valid context and for the correct buttons."), ("bl_label", "'List Item'"), ("bl_idname", "'UI_MT_button_context_menu'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["hasattr", "self.layout.menu_contents"],
            layout: &[
                LayoutNode { kind: "menu_contents", receiver: "self.layout", target: "WM_MT_button_context", text: "", icon: "", args: "('WM_MT_button_context')" },
            ],
            checks: &[("if", "hasattr(bpy.types, 'WM_MT_button_context')")], assignments: &[],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "translation_update", args: &["_"], decorators: &["bpy.app.handlers.persistent"],
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[("RENDER_PT_format._frame_rate_args_prev", "None")],
        returns: &[], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["register_class", "register_class", "space_filebrowser.register_props", "properties_paint_common.register", "StringProperty", "EnumProperty", "EnumProperty", "bpy.app.handlers.translation_update_post.append"],
        layout: &[],
        checks: &[], assignments: &[("for cls", "classes"), ("for mod", "_modules_loaded"), ("for cls", "mod.classes"), ("WindowManager.addon_search", "StringProperty(name='Filter', description='Filter by add-on name, author & category', options={'TEXTEDIT_UPDATE'})"), ("WindowManager.addon_filter", "EnumProperty(items=addon_filter_items, name='Category', description='Filter add-ons by category')"), ("WindowManager.addon_support", "EnumProperty(items=(('OFFICIAL', 'Official', 'Officially supported'), ('COMMUNITY', 'Community', 'Maintained by community developers')), name='Support', description='Display support level', default={'OFFICIAL', 'COMMUNITY'}, options={'ENUM_FLAG'})")],
        returns: &[], raises: &[], control_flow: &["for", "for", "for"],
        nested_functions: &["addon_filter_items"],
        nested_methods: &[
            MethodDef { name: "addon_filter_items", args: &["_self", "_context"], decorators: &[],
                calls: &["set", "addon_utils.modules", "addon_utils.module_bl_info", "items_unique.add", "items.extend", "sorted"],
                layout: &[],
                checks: &[], assignments: &[("items", "[('All', 'All', 'All Add-ons'), ('User', 'User', 'All Add-ons Installed by User')]"), ("items_unique", "set()"), ("for mod", "addon_utils.modules(refresh=False)"), ("bl_info", "addon_utils.module_bl_info(mod)")],
                returns: &["items"], raises: &[], control_flow: &["for"],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["properties_paint_common.unregister", "reversed", "reversed", "unregister_class", "reversed", "unregister_class", "bpy.app.handlers.translation_update_post.remove"],
        layout: &[],
        checks: &[("if", "cls.is_registered"), ("if", "cls.is_registered")], assignments: &[("for mod", "reversed(_modules_loaded)"), ("for cls", "reversed(mod.classes)"), ("for cls", "reversed(classes)")],
        returns: &[], raises: &[], control_flow: &["for", "for", "if", "for", "if", "try"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["UI_UL_list", "UI_MT_list_item_context_menu", "UI_MT_button_context_menu"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("_modules_loaded[:]", "[reload(val) for val in _modules_loaded]"), ("_modules", "['anim', 'asset_shelf', 'node_add_menu', 'node_add_menu_compositor', 'node_add_menu_geometry', 'node_add_menu_shader', 'node_add_menu_texture', 'properties_animviz', 'properties_constraint', 'properties_data_armature', 'properties_data_bone', 'properties_data_camera', 'properties_data_curve', 'properties_data_curves', 'properties_data_empty', 'properties_data_grease_pencil', 'properties_data_light', 'properties_data_lattice', 'properties_data_mesh', 'properties_data_metaball', 'properties_data_modifier', 'properties_data_pointcloud', 'properties_data_shaderfx', 'properties_data_lightprobe', 'properties_data_speaker', 'properties_data_volume', 'properties_mask_common', 'properties_material', 'properties_material_gpencil', 'properties_object', 'properties_paint_common', 'properties_grease_pencil_common', 'properties_particle', 'properties_physics_cloth', 'properties_physics_common', 'properties_physics_dynamicpaint', 'properties_physics_field', 'properties_physics_geometry_nodes', 'properties_physics_rigidbody', 'properties_physics_rigidbody_constraint', 'properties_physics_fluid', 'properties_physics_softbody', 'properties_render', 'properties_output', 'properties_view_layer', 'properties_scene', 'properties_compositor', 'properties_texture', 'properties_world', 'properties_collection', 'properties_strip', 'properties_strip_modifier', 'generic_ui_list', 'space_toolsystem_common', 'space_toolsystem_toolbar', 'space_clip', 'space_console', 'space_dopesheet', 'space_filebrowser', 'space_graph', 'space_image', 'space_info', 'space_nla', 'space_node', 'space_outliner', 'space_project', 'space_properties', 'space_sequencer', 'space_spreadsheet', 'space_statusbar', 'space_text', 'space_time', 'space_topbar', 'space_userpref', 'space_view3d', 'space_view3d_sidebar', 'space_view3d_toolbar', 'properties_workspace']"), ("_namespace", "globals()"), ("_modules_loaded", "[_namespace[name] for name in _modules]"), ("classes", "(UI_UL_list, UI_MT_list_item_context_menu, UI_MT_button_context_menu)")];
pub const SCRIPT_CALLS: &[&str] = &["_modules.append('properties_freestyle')", "__import__(name=__name__, fromlist=_modules)"];
pub const TOP_LEVEL: &[(&str, &str)] = &[("if", "'bpy' in locals()"), ("if:import", "from importlib import reload"), ("if:assign", "_modules_loaded[:]"), ("if:delete", "reload"), ("assign", "_modules"), ("import", "import bpy"), ("if", "bpy.app.build_options.freestyle"), ("if:expr", "_modules.append('properties_freestyle')"), ("expr", "__import__(name=__name__, fromlist=_modules)"), ("assign", "_namespace"), ("assign", "_modules_loaded"), ("delete", "_namespace"), ("function", "translation_update"), ("function", "register"), ("function", "unregister"), ("class", "UI_UL_list"), ("class", "UI_MT_list_item_context_menu"), ("class", "UI_MT_button_context_menu"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "UI_UL_list"); assert!(class_by_name("UI_UL_list").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "UI_MT_button_context_menu"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 1); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 3); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 5); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/__init__.py"); assert_eq!(ORIGINAL_LINES, 319); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
