//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_workspace.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_workspace.py";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy workspace objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, UIList", "bpy.app.translations: pgettext_iface as iface_", "rna_prop_ui: PropertyPanel"];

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
        name: "WorkSpaceButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "VIEW_3D", bl_region_type: "UI",
        bl_context: "", bl_category: "Tool",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "VIEW_3D"), ("bl_region_type", "UI"), ("bl_category", "Tool")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "WORKSPACE_PT_main", bases: &["WorkSpaceButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Workspace",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Workspace"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_pin_scene", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "object_mode", text: "Mode", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "sequencer_scene", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_scene_time_sync", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("workspace", "context.workspace"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WORKSPACE_PT_addons", bases: &["WorkSpaceButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Filter Add-ons",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "WORKSPACE_PT_main", bl_options: &[],
        attrs: &[("bl_label", "Filter Add-ons"), ("bl_parent_id", "WORKSPACE_PT_main"), ("addon_map", "{}"), ("owner_ids", "set()")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_filter_by_owner", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("workspace", "context.workspace")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["addon_utils.modules", "set", "known_addons.add", "WORKSPACE_PT_addons.owner_ids.difference", "layout.template_list", "layout.label", "layout.box()", "layout.box", "sorted", "col.row", "row.operator"],
            layout: &[
                LayoutNode { kind: "template_list", receiver: "layout", target: "WORKSPACE_UL_addons_items", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Unknown add-ons", icon: "STATUS_WARNING" },
                LayoutNode { kind: "column", receiver: "layout.box()", target: "", text: "", icon: "" },
                LayoutNode { kind: "box", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "LEFT", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "wm.owner_disable", text: "", icon: "CHECKBOX_HLT" },
            ],
            checks: &[("(module_name := mod.__name__)", "NotIn addon_utils._addons_hidden_core"), ("addon.module", "In WORKSPACE_PT_addons.owner_ids")], assignments: &[("layout", "self.layout"), ("workspace", "context.workspace"), ("prefs", "context.preferences"), ("WORKSPACE_PT_addons.addon_map", "{module_name: mod for mod in addon_utils.modules() if (module_name := mod.__name__) not in addon_utils._addons_hidden_core}"), ("WORKSPACE_PT_addons.owner_ids", "{owner_id.name for owner_id in workspace.owner_ids}"), ("known_addons", "set()"), ("unknown_addons", "WORKSPACE_PT_addons.owner_ids.difference()"), ("col", "layout.box()()"), ("row", "col.row()"), ("row.alignment", "LEFT"), ("row.operator('wm.owner_disable', icon='CHECKBOX_HLT', text=addon_module_name, emboss=False).owner_id", "addon_module_name")],
            returns: &[], control_flow: &["dictcomp", "for", "if", "setcomp"] },
        ],
    },
    ClassDef {
        name: "WORKSPACE_UL_addons_items", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "_ui_label_from_addon", args: &["addon"], decorators: &["staticmethod"],
            calls: &["WORKSPACE_PT_addons.addon_map.get", "addon_utils.module_bl_info", "'{:s}: {:s}'", "iface_", "iface_"],
            layout: &[],
            checks: &[], assignments: &[("module", "WORKSPACE_PT_addons.addon_map.get()"), ("bl_info", "addon_utils.module_bl_info()")],
            returns: &["addon.module", "'{:s}: {:s}'.format(iface_(bl_info['category']), iface_(bl_info['name']))"], control_flow: &["if"] },
        MethodDef { name: "_filter_addons_by_category_name", args: &["pattern", "bitflag", "addons", "reverse"], decorators: &["staticmethod"],
            calls: &["re.compile", "fnmatch.translate", "len", "enumerate", "WORKSPACE_UL_addons_items._ui_label_from_addon", "bool", "pattern_regex.match"],
            layout: &[],
            checks: &[("bool(name and pattern_regex.match(name))", "IsNot reverse")], assignments: &[("pattern_regex", "re.compile()"), ("flags", "[0] * len(addons)"), ("name", "WORKSPACE_UL_addons_items._ui_label_from_addon()"), ("flags[i]", "bitflag")],
            returns: &["[]", "flags"], control_flow: &["for", "if"] },
        MethodDef { name: "_sort_addons_by_category_name", args: &["addons"], decorators: &["staticmethod"],
            calls: &["WORKSPACE_UL_addons_items._ui_label_from_addon", "enumerate", "bpy.types.UI_UL_list.sort_items_helper", "e[1]"],
            layout: &[],
            checks: &[], assignments: &[("_sort", "[(idx, WORKSPACE_UL_addons_items._ui_label_from_addon(addon)) for idx, addon in enumerate(addons)]")],
            returns: &["bpy.types.UI_UL_list.sort_items_helper(_sort, lambda e: e[1].lower())"], control_flow: &["listcomp"] },
        MethodDef { name: "filter_items", args: &["self", "_context", "data", "property"], decorators: &[],
            calls: &["getattr", "self._filter_addons_by_category_name", "len", "enumerate", "WORKSPACE_PT_addons.addon_map.get", "self._sort_addons_by_category_name"],
            layout: &[],
            checks: &[], assignments: &[("addons", "getattr()"), ("flags", "[]"), ("indices", "[]"), ("flags", "self._filter_addons_by_category_name()"), ("flags", "[self.bitflag_filter_item] * len(addons)"), ("flags[idx]", "0"), ("indices", "self._sort_addons_by_category_name()")],
            returns: &["(flags, indices)"], control_flow: &["for", "if"] },
        MethodDef { name: "draw_item", args: &["self", "context", "layout", "_data", "addon", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.row", "row.label", "WORKSPACE_UL_addons_items._ui_label_from_addon", "row.row", "row.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "row", target: "context.workspace.use_filter_by_owner", text: "", icon: "" },
                LayoutNode { kind: "set:emboss", receiver: "row", target: "NONE", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "RIGHT", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "'wm.owner_disable' if is_enabled else 'wm.owner_enable'", text: "", icon: "" },
            ],
            checks: &[("addon.module", "In WORKSPACE_PT_addons.owner_ids")], assignments: &[("row", "layout.row()"), ("row.active", "context.workspace.use_filter_by_owner"), ("row.emboss", "NONE"), ("row", "row.row()"), ("row.alignment", "RIGHT"), ("is_enabled", "addon.module in WORKSPACE_PT_addons.owner_ids"), ("row.operator('wm.owner_disable' if is_enabled else 'wm.owner_enable', icon='CHECKBOX_HLT' if is_enabled else 'CHECKBOX_DEHLT', text='').owner_id", "addon.module")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WORKSPACE_PT_custom_props", bases: &["WorkSpaceButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "WORKSPACE_PT_main", bl_options: &[],
        attrs: &[("bl_parent_id", "WORKSPACE_PT_main"), ("_context_path", "workspace"), ("_property_type", "bpy.types.WorkSpace")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["WORKSPACE_UL_addons_items", "WORKSPACE_PT_main", "WORKSPACE_PT_addons", "WORKSPACE_PT_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(WORKSPACE_UL_addons_items, WORKSPACE_PT_main, WORKSPACE_PT_addons, WORKSPACE_PT_custom_props)"), ("bpy.types.WorkSpace.active_addon", "bpy.props.IntProperty(name='Active Add-on', description='Active Add-on in the Workspace Add-ons filter')")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "WorkSpaceButtonsPanel"); assert!(class_by_name("WorkSpaceButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_workspace.py"); assert_eq!(ORIGINAL_LINES, 199); }
}
