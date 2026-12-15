//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_outliner.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_outliner.py";
pub const ORIGINAL_LINES: u32 = 673;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy outliner ID/collection objects not modelled";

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


/// Whether the context carries selected IDs, either as a single context ID
/// or as a non-empty selection list.
pub fn has_selected_ids(has_context_id: bool, selected_count: usize) -> bool {
    has_context_id || selected_count > 0
}

/// The view-layer filter options only poll in view-layer display mode.
pub fn view_layer_options_poll(display_mode: &str) -> bool {
    display_mode == "VIEW_LAYER"
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Header, Menu, Panel", "bpy.app.translations: contexts as i18n_contexts",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "OUTLINER_HT_header", "OUTLINER_MT_editor_menus", "OUTLINER_MT_edit_datablocks", "OUTLINER_MT_collection",
    "OUTLINER_MT_collection_new", "OUTLINER_MT_collection_visibility", "OUTLINER_MT_collection_view_layer",
    "OUTLINER_MT_id_data", "OUTLINER_MT_object", "OUTLINER_MT_asset", "OUTLINER_MT_liboverride",
    "OUTLINER_MT_context_menu", "OUTLINER_MT_context_menu_view", "OUTLINER_MT_view_pie", "OUTLINER_PT_filter",
    "OUTLINER_PT_options_search", "OUTLINER_PT_options_filter", "OUTLINER_PT_options_object_data",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "OUTLINER_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "OUTLINER",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'OUTLINER'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.prop", "OUTLINER_MT_editor_menus.draw_collapsible",
                    "layout.prop", "layout.separator_spacer", "layout.row", "row.prop",
                    "layout.separator_spacer", "layout.row", "row.prop", "layout.row", "row.popover",
                    "row.prop", "row.row", "sub.prop", "layout.operator", "layout.operator",
                    "layout.separator", "layout.row", "row.operator", "row.operator", "layout.row",
                    "row.prop_search", "layout.row", "row.operator", "row.operator", "layout.row", "row.label",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- space", target: "display_mode", text: "", icon: "", args: "(space, 'display_mode', icon_only=True)" },
                    LayoutNode { kind: "prop", receiver: "layout <- space", target: "lib_override_view_mode", text: "", icon: "", args: "(space, 'lib_override_view_mode', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "filter_text", text: "", icon: "VIEWZOOM", args: "(space, 'filter_text', icon='VIEWZOOM', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_sync_select", text: "", icon: "UV_SYNC_SELECT", args: "(space, 'use_sync_select', icon='UV_SYNC_SELECT', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "popover", receiver: "row", target: "OUTLINER_PT_filter", text: "", icon: "", args: "(panel='OUTLINER_PT_filter', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_id_type", text: "", icon: "'FILTER_FILLED' if space.use_filter_id_type else 'FILTER'", args: "(space, 'use_filter_id_type', text='', icon='FILTER_FILLED' if space.use_filter_id_type else 'FILTER')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "space.use_filter_id_type", text: "", icon: "", args: "space.use_filter_id_type" },
                    LayoutNode { kind: "prop", receiver: "sub <- space", target: "filter_id_type", text: "", icon: "", args: "(space, 'filter_id_type', text='', icon_only=True)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_new", text: "", icon: "COLLECTION_NEW", args: "('outliner.collection_new', text='', icon='COLLECTION_NEW')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.orphans_purge", text: "Purge", icon: "", args: "('outliner.orphans_purge', text='Purge')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "outliner.keyingset_add_selected", text: "", icon: "ADD", args: "('outliner.keyingset_add_selected', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "outliner.keyingset_remove_selected", text: "", icon: "REMOVE", args: "('outliner.keyingset_remove_selected', icon='REMOVE', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_search", receiver: "row <- scene.keying_sets", target: "active", text: "", icon: "", args: "(scene.keying_sets, 'active', scene, 'keying_sets', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.keyframe_insert", text: "", icon: "KEY_HLT", args: "('anim.keyframe_insert', text='', icon='KEY_HLT')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.keyframe_delete", text: "", icon: "KEY_DEHLT", args: "('anim.keyframe_delete', text='', icon='KEY_DEHLT')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "No Keying Set Active", icon: "", args: "(text='No Keying Set Active')" },
                ],
                checks: &[
                    ("display_mode", "Eq 'DATA_API'"), ("display_mode", "Eq 'LIBRARY_OVERRIDES'"),
                    ("display_mode", "Eq 'LIBRARY_OVERRIDES'"),
                    ("space.lib_override_view_mode", "Eq 'HIERARCHIES'"), ("display_mode", "Eq 'SEQUENCE'"),
                    ("display_mode", "In {'SCENES', 'VIEW_LAYER', 'LIBRARY_OVERRIDES'}"),
                    ("display_mode", "In {'LIBRARIES', 'ORPHAN_DATA'}"), ("display_mode", "Eq 'VIEW_LAYER'"),
                    ("display_mode", "Eq 'ORPHAN_DATA'"), ("space.display_mode", "Eq 'DATA_API'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("display_mode", "space.display_mode"), ("scene", "context.scene"),
                    ("ks", "context.scene.keying_sets.active"), ("filter_text_supported", "True"),
                    ("filter_text_supported", "False"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("sub.active", "space.use_filter_id_type"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row()"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "display_mode", "DATA_API", "LIBRARY_OVERRIDES", "lib_override_view_mode", "",
                    "HIERARCHIES", "filter_text", "VIEWZOOM", "SEQUENCE", "use_sync_select", "UV_SYNC_SELECT",
                    "SCENES", "VIEW_LAYER", "OUTLINER_PT_filter", "LIBRARIES", "ORPHAN_DATA",
                    "use_filter_id_type", "FILTER_FILLED", "FILTER", "filter_id_type",
                    "outliner.collection_new", "COLLECTION_NEW", "outliner.orphans_purge", "Purge",
                    "outliner.keyingset_add_selected", "ADD", "outliner.keyingset_remove_selected", "REMOVE",
                    "active", "keying_sets", "anim.keyframe_insert", "KEY_HLT", "anim.keyframe_delete",
                    "KEY_DEHLT", "No Keying Set Active",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "OUTLINER_MT_editor_menus",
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
            ("bl_idname", "'OUTLINER_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_editor_menus", name: "draw",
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
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_edit_datablocks", text: "", icon: "", args: "('OUTLINER_MT_edit_datablocks')" },
                ],
                checks: &[
                    ("space.display_mode", "Eq 'DATA_API'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "DATA_API", "OUTLINER_MT_edit_datablocks",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Outliner",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Outliner'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_context_menu", name: "draw_common_operators",
                args: &[
                    "space", "layout",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_contents", "layout.separator", "layout.operator", "layout.separator",
                    "layout.menu", "layout.separator", "layout.menu", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "OUTLINER_MT_asset", text: "", icon: "", args: "('OUTLINER_MT_asset')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.liboverride_property_remove", text: "Remove", icon: "", args: "('outliner.liboverride_property_remove', text='Remove')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_liboverride", text: "", icon: "LIBRARY_DATA_OVERRIDE", args: "('OUTLINER_MT_liboverride', icon='LIBRARY_DATA_OVERRIDE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_context_menu_view", text: "", icon: "", args: "('OUTLINER_MT_context_menu_view')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("space.display_mode", "NotIn {'SEQUENCE', 'LIBRARY_OVERRIDES'}"),
                    ("space.display_mode", "In {'LIBRARY_OVERRIDES'}"),
                ],
                assignments: &[],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "SEQUENCE", "LIBRARY_OVERRIDES", "OUTLINER_MT_asset",
                    "outliner.liboverride_property_remove", "Remove", "OUTLINER_MT_liboverride",
                    "LIBRARY_DATA_OVERRIDE", "OUTLINER_MT_context_menu_view", "INFO_MT_area",
                ],
            },
            MethodDef {
                owner: "OUTLINER_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "OUTLINER_MT_collection_new.draw_without_context_menu", "layout.separator",
                    "OUTLINER_MT_context_menu.draw_common_operators",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("space.display_mode", "Eq 'VIEW_LAYER'"),
                ],
                assignments: &[
                    ("space", "context.space_data"), ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "VIEW_LAYER",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_context_menu_view", bases: &[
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
                owner: "OUTLINER_MT_context_menu_view", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.show_active", text: "", icon: "", args: "('outliner.show_active')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.expanded_toggle", text: "", icon: "", args: "('outliner.expanded_toggle')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.show_hierarchy", text: "Show Object Hierarchy", icon: "", args: "('outliner.show_hierarchy', text='Show Object Hierarchy')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.show_one_level", text: "Show One Level", icon: "", args: "('outliner.show_one_level', text='Show One Level')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.show_one_level", text: "Hide One Level", icon: "", args: "('outliner.show_one_level', text='Hide One Level')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('outliner.show_one_level', text='Hide One Level').open", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.show_active", "outliner.expanded_toggle", "outliner.show_hierarchy",
                    "Show Object Hierarchy", "outliner.show_one_level", "Show One Level", "Hide One Level",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_view_pie", bases: &[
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
                owner: "OUTLINER_MT_view_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "outliner.show_hierarchy", text: "", icon: "", args: "('outliner.show_hierarchy')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "outliner.show_active", text: "", icon: "ZOOM_SELECTED", args: "('outliner.show_active', icon='ZOOM_SELECTED')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.show_hierarchy", "outliner.show_active", "ZOOM_SELECTED",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_id_data", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Data-block",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Data-block'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_id_data", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "has_selected_ids_in_context",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "has_selected_ids_in_context(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "OUTLINER_MT_id_data", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator_enum", "getattr", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "outliner.id_operation", text: "", icon: "", args: "('outliner.id_operation', 'type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_linked_relocate", text: "Relocate", icon: "", args: "('outliner.id_linked_relocate', text='Relocate')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("id_linked", "getattr(context, 'id', None)"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "outliner.id_operation", "type", "id", "outliner.id_linked_relocate", "Relocate",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_edit_datablocks", bases: &[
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
                owner: "OUTLINER_MT_edit_datablocks", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.keyingset_add_selected", text: "", icon: "", args: "('outliner.keyingset_add_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.keyingset_remove_selected", text: "", icon: "", args: "('outliner.keyingset_remove_selected')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.drivers_add_selected", text: "", icon: "", args: "('outliner.drivers_add_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.drivers_delete_selected", text: "", icon: "", args: "('outliner.drivers_delete_selected')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.keyingset_add_selected", "outliner.keyingset_remove_selected",
                    "outliner.drivers_add_selected", "outliner.drivers_delete_selected",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_collection_view_layer", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "View Layer",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View Layer'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_collection_view_layer", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_exclude_set", text: "", icon: "", args: "('outliner.collection_exclude_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_exclude_clear", text: "", icon: "", args: "('outliner.collection_exclude_clear')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_holdout_set", text: "", icon: "", args: "('outliner.collection_holdout_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_holdout_clear", text: "", icon: "", args: "('outliner.collection_holdout_clear')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_indirect_only_set", text: "", icon: "", args: "('outliner.collection_indirect_only_set')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_indirect_only_clear", text: "", icon: "", args: "('outliner.collection_indirect_only_clear')" },
                ],
                checks: &[
                    ("context.engine", "Eq 'CYCLES'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "outliner.collection_exclude_set", "outliner.collection_exclude_clear",
                    "outliner.collection_holdout_set", "outliner.collection_holdout_clear", "CYCLES",
                    "outliner.collection_indirect_only_set", "outliner.collection_indirect_only_clear",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_collection_visibility", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Visibility",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Visibility'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_collection_visibility", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_isolate", text: "Isolate", icon: "", args: "('outliner.collection_isolate', text='Isolate')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_show", text: "Show", icon: "HIDE_OFF", args: "('outliner.collection_show', text='Show', icon='HIDE_OFF')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_show_inside", text: "Show All Inside", icon: "", args: "('outliner.collection_show_inside', text='Show All Inside')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_hide", text: "Hide", icon: "HIDE_ON", args: "('outliner.collection_hide', text='Hide', icon='HIDE_ON')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_hide_inside", text: "Hide All Inside", icon: "", args: "('outliner.collection_hide_inside', text='Hide All Inside')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_enable", text: "Enable in Viewports", icon: "RESTRICT_VIEW_OFF", args: "('outliner.collection_enable', text='Enable in Viewports', icon='RESTRICT_VIEW_OFF')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_disable", text: "Disable in Viewports", icon: "", args: "('outliner.collection_disable', text='Disable in Viewports')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_enable_render", text: "Enable in Render", icon: "RESTRICT_RENDER_OFF", args: "('outliner.collection_enable_render', text='Enable in Render', icon='RESTRICT_RENDER_OFF')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_disable_render", text: "Disable in Render", icon: "", args: "('outliner.collection_disable_render', text='Disable in Render')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.collection_isolate", "Isolate", "outliner.collection_show", "Show", "HIDE_OFF",
                    "outliner.collection_show_inside", "Show All Inside", "outliner.collection_hide", "Hide",
                    "HIDE_ON", "outliner.collection_hide_inside", "Hide All Inside",
                    "outliner.collection_enable", "Enable in Viewports", "RESTRICT_VIEW_OFF",
                    "outliner.collection_disable", "Disable in Viewports", "outliner.collection_enable_render",
                    "Enable in Render", "RESTRICT_RENDER_OFF", "outliner.collection_disable_render",
                    "Disable in Render",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_collection", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Collection",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Collection'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_collection", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.menu",
                    "layout.separator", "layout.menu", "layout.separator", "layout.row", "row.operator_enum",
                    "layout.separator", "layout.menu", "layout.separator",
                    "OUTLINER_MT_context_menu.draw_common_operators",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_new", text: "New", icon: "", args: "('outliner.collection_new', text='New', text_ctxt=i18n_contexts.id_collection)" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_duplicate", text: "Duplicate Collection", icon: "DUPLICATE", args: "('outliner.collection_duplicate', text='Duplicate Collection', icon='DUPLICATE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_duplicate_linked", text: "Duplicate Linked", icon: "", args: "('outliner.collection_duplicate_linked', text='Duplicate Linked')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_copy", text: "Copy", icon: "COPYDOWN", args: "('outliner.id_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_paste", text: "Paste", icon: "PASTEDOWN", args: "('outliner.id_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.delete", text: "Delete", icon: "X", args: "('outliner.delete', text='Delete', icon='X')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.delete", text: "Delete Hierarchy", icon: "", args: "('outliner.delete', text='Delete Hierarchy')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_objects_select", text: "Select Objects", icon: "RESTRICT_SELECT_OFF", args: "('outliner.collection_objects_select', text='Select Objects', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_objects_deselect", text: "Deselect Objects", icon: "", args: "('outliner.collection_objects_deselect', text='Deselect Objects')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_instance", text: "Instance to Scene", icon: "", args: "('outliner.collection_instance', text='Instance to Scene')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_link", text: "Link to Scene", icon: "", args: "('outliner.collection_link', text='Link to Scene')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_operation", text: "Unlink", icon: "", args: "('outliner.id_operation', text='Unlink')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_collection_visibility", text: "", icon: "", args: "('OUTLINER_MT_collection_visibility')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_collection_view_layer", text: "", icon: "RENDERLAYERS", args: "('OUTLINER_MT_collection_view_layer', icon='RENDERLAYERS')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator_enum", receiver: "row", target: "outliner.collection_color_tag_set", text: "", icon: "", args: "('outliner.collection_color_tag_set', 'color', icon_only=True)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_id_data", text: "", icon: "", args: "('OUTLINER_MT_id_data')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("space.display_mode", "NotEq 'VIEW_LAYER'"), ("space.display_mode", "Eq 'VIEW_LAYER'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("layout.operator('outliner.delete', text='Delete Hierarchy').hierarchy", "True"),
                    ("layout.operator('outliner.id_operation', text='Unlink').type", "'UNLINK'"),
                    ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "outliner.collection_new", "New", "outliner.collection_duplicate", "Duplicate Collection",
                    "DUPLICATE", "outliner.collection_duplicate_linked", "Duplicate Linked",
                    "outliner.id_copy", "Copy", "COPYDOWN", "outliner.id_paste", "Paste", "PASTEDOWN",
                    "outliner.delete", "Delete", "X", "Delete Hierarchy", "outliner.collection_objects_select",
                    "Select Objects", "RESTRICT_SELECT_OFF", "outliner.collection_objects_deselect",
                    "Deselect Objects", "outliner.collection_instance", "Instance to Scene", "VIEW_LAYER",
                    "outliner.collection_link", "Link to Scene", "outliner.id_operation", "Unlink", "UNLINK",
                    "OUTLINER_MT_collection_visibility", "OUTLINER_MT_collection_view_layer", "RENDERLAYERS",
                    "outliner.collection_color_tag_set", "color", "OUTLINER_MT_id_data",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_collection_new", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Collection",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Collection'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_collection_new", name: "draw_without_context_menu",
                args: &[
                    "_context", "layout",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_new", text: "New Collection", icon: "", args: "('outliner.collection_new', text='New Collection')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_paste", text: "Paste Data-Blocks", icon: "PASTEDOWN", args: "('outliner.id_paste', text='Paste Data-Blocks', icon='PASTEDOWN')" },
                ],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.collection_new", "New Collection", "outliner.id_paste", "Paste Data-Blocks",
                    "PASTEDOWN",
                ],
            },
            MethodDef {
                owner: "OUTLINER_MT_collection_new", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.draw_without_context_menu", "layout.separator",
                    "OUTLINER_MT_context_menu.draw_common_operators",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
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
        name: "OUTLINER_MT_object", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Object",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Object'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_object", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.separator",
                    "OUTLINER_MT_context_menu.draw_common_operators",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_copy", text: "Copy", icon: "COPYDOWN", args: "('outliner.id_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_paste", text: "Paste", icon: "PASTEDOWN", args: "('outliner.id_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.delete", text: "Delete", icon: "X", args: "('outliner.delete', text='Delete', icon='X')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.delete", text: "Delete Hierarchy", icon: "", args: "('outliner.delete', text='Delete Hierarchy')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.object_operation", text: "Select", icon: "RESTRICT_SELECT_OFF", args: "('outliner.object_operation', text='Select', icon='RESTRICT_SELECT_OFF')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.object_operation", text: "Select Hierarchy", icon: "", args: "('outliner.object_operation', text='Select Hierarchy')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.object_operation", text: "Deselect", icon: "", args: "('outliner.object_operation', text='Deselect')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.id_operation", text: "Unlink", icon: "", args: "('outliner.id_operation', text='Unlink')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "outliner.collection_new", text: "New Collection", icon: "", args: "('outliner.collection_new', text='New Collection')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "OUTLINER_MT_id_data", text: "", icon: "", args: "('OUTLINER_MT_id_data')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("space.display_mode", "Eq 'VIEW_LAYER'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("layout.operator('outliner.delete', text='Delete Hierarchy').hierarchy", "True"),
                    ("layout.operator('outliner.object_operation', text='Select', icon='RESTRICT_SELECT_OFF').type", "'SELECT'"),
                    ("layout.operator('outliner.object_operation', text='Select Hierarchy').type", "'SELECT_HIERARCHY'"),
                    ("layout.operator('outliner.object_operation', text='Deselect').type", "'DESELECT'"),
                    ("layout.operator('outliner.id_operation', text='Unlink').type", "'UNLINK'"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "outliner.id_copy", "Copy", "COPYDOWN", "outliner.id_paste", "Paste", "PASTEDOWN",
                    "outliner.delete", "Delete", "X", "Delete Hierarchy", "outliner.object_operation",
                    "Select", "RESTRICT_SELECT_OFF", "SELECT", "Select Hierarchy", "SELECT_HIERARCHY",
                    "Deselect", "DESELECT", "VIEW_LAYER", "outliner.id_operation", "Unlink", "UNLINK",
                    "outliner.collection_new", "New Collection", "OUTLINER_MT_id_data",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_asset", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Assets",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Assets'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_asset", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "has_selected_ids_in_context",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "has_selected_ids_in_context(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "OUTLINER_MT_asset", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.mark", text: "", icon: "ASSET_MANAGER", args: "('asset.mark', icon='ASSET_MANAGER')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.clear", text: "Clear Asset", icon: "", args: "('asset.clear', text='Clear Asset')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "asset.clear", text: "Clear Asset (Set Fake User)", icon: "", args: "('asset.clear', text='Clear Asset (Set Fake User)')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('asset.clear', text='Clear Asset').set_fake_user", "False"),
                    ("layout.operator('asset.clear', text='Clear Asset (Set Fake User)').set_fake_user", "True"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "asset.mark", "ASSET_MANAGER", "asset.clear", "Clear Asset", "Clear Asset (Set Fake User)",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_MT_liboverride", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Library Override",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Library Override'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_MT_liboverride", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "has_selected_ids_in_context",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "has_selected_ids_in_context(context)",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "OUTLINER_MT_liboverride", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator_menu_enum", "layout.operator_menu_enum", "layout.operator_menu_enum",
                    "layout.separator", "layout.operator_menu_enum",
                ],
                layout: &[
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "outliner.liboverride_operation", text: "Make", icon: "", args: "('outliner.liboverride_operation', 'selection_set', text='Make')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "outliner.liboverride_operation", text: "Reset", icon: "", args: "('outliner.liboverride_operation', 'selection_set', text='Reset')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "outliner.liboverride_operation", text: "Clear", icon: "", args: "('outliner.liboverride_operation', 'selection_set', text='Clear')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "outliner.liboverride_troubleshoot_operation", text: "Troubleshoot", icon: "", args: "('outliner.liboverride_troubleshoot_operation', 'type', text='Troubleshoot')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator_menu_enum('outliner.liboverride_operation', 'selection_set', text='Make').type", "'OVERRIDE_LIBRARY_CREATE_HIERARCHY'"),
                    ("layout.operator_menu_enum('outliner.liboverride_operation', 'selection_set', text='Reset').type", "'OVERRIDE_LIBRARY_RESET'"),
                    ("layout.operator_menu_enum('outliner.liboverride_operation', 'selection_set', text='Clear').type", "'OVERRIDE_LIBRARY_CLEAR_SINGLE'"),
                    ("layout.operator_menu_enum('outliner.liboverride_troubleshoot_operation', 'type', text='Troubleshoot').selection_set", "'SELECTED'"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "outliner.liboverride_operation", "selection_set", "Make",
                    "OVERRIDE_LIBRARY_CREATE_HIERARCHY", "Reset", "OVERRIDE_LIBRARY_RESET", "Clear",
                    "OVERRIDE_LIBRARY_CLEAR_SINGLE", "outliner.liboverride_troubleshoot_operation", "type",
                    "Troubleshoot", "SELECTED",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_PT_filter", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Options",
        bl_space_type: "OUTLINER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'OUTLINER'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Options'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_PT_filter", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.row", "row.prop", "row.prop", "row.prop", "row.prop", "row.prop",
                    "row.prop", "row.prop", "layout.separator", "layout.label", "layout.row", "row.prop",
                    "row.prop", "row.prop", "row.prop", "layout.separator", "layout.column", "col.column",
                    "sub.prop", "layout.separator", "layout.column", "col.row", "row.prop", "col.row",
                    "row.prop", "col.row", "row.prop", "layout.row", "row.prop", "layout.row", "row.prop",
                    "layout.separator", "layout.row", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Restriction Toggles", icon: "", args: "(text='Restriction Toggles')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_enable", text: "", icon: "", args: "(space, 'show_restrict_column_enable', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_select", text: "", icon: "", args: "(space, 'show_restrict_column_select', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_hide", text: "", icon: "", args: "(space, 'show_restrict_column_hide', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_viewport", text: "", icon: "", args: "(space, 'show_restrict_column_viewport', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_render", text: "", icon: "", args: "(space, 'show_restrict_column_render', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_holdout", text: "", icon: "", args: "(space, 'show_restrict_column_holdout', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_indirect_only", text: "", icon: "", args: "(space, 'show_restrict_column_indirect_only', text='')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Restriction Toggles", icon: "", args: "(text='Restriction Toggles')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_select", text: "", icon: "", args: "(space, 'show_restrict_column_select', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_hide", text: "", icon: "", args: "(space, 'show_restrict_column_hide', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_viewport", text: "", icon: "", args: "(space, 'show_restrict_column_viewport', text='')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_restrict_column_render", text: "", icon: "", args: "(space, 'show_restrict_column_render', text='')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "sub <- space", target: "sort_method", text: "Sort", icon: "", args: "(space, 'sort_method', text='Sort')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_sync_select", text: "Sync Selection", icon: "", args: "(space, 'use_sync_select', text='Sync Selection')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "space.use_sync_select", text: "", icon: "", args: "space.use_sync_select" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "scroll_to_active", text: "Scroll to Active", icon: "", args: "(space, 'scroll_to_active', text='Scroll to Active')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "space.scroll_to_active and space.use_sync_select", text: "", icon: "", args: "space.scroll_to_active and space.use_sync_select" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "expand_on_focus", text: "", icon: "", args: "(space, 'expand_on_focus')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_mode_column", text: "Show Mode Column", icon: "", args: "(space, 'show_mode_column', text='Show Mode Column')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "show_users_column", text: "Show Users Column", icon: "", args: "(space, 'show_users_column', text='Show Users Column')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "LIBRARY_DATA_OVERRIDE", args: "(icon='LIBRARY_DATA_OVERRIDE')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_lib_override_system", text: "System Overrides", icon: "", args: "(space, 'use_filter_lib_override_system', text='System Overrides')" },
                ],
                checks: &[
                    ("display_mode", "Eq 'VIEW_LAYER'"), ("display_mode", "Eq 'SCENES'"),
                    ("display_mode", "NotEq 'DATA_API'"), ("display_mode", "NotEq 'LIBRARY_OVERRIDES'"),
                    ("display_mode", "In {'VIEW_LAYER', 'SCENES'}"),
                    ("display_mode", "Eq 'LIBRARY_OVERRIDES'"),
                    ("space.lib_override_view_mode", "Eq 'PROPERTIES'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("display_mode", "space.display_mode"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row(align=True)"), ("col", "layout.column()"),
                    ("col.use_property_split", "True"), ("col.use_property_decorate", "False"),
                    ("sub", "col.column()"), ("col", "layout.column(align=True)"),
                    ("row", "col.row(align=True)"), ("row", "col.row(align=True)"),
                    ("row.active", "space.use_sync_select"), ("row", "col.row(align=True)"),
                    ("row.active", "space.scroll_to_active and space.use_sync_select"),
                    ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"),
                    ("row", "layout.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "VIEW_LAYER", "Restriction Toggles", "show_restrict_column_enable", "",
                    "show_restrict_column_select", "show_restrict_column_hide",
                    "show_restrict_column_viewport", "show_restrict_column_render",
                    "show_restrict_column_holdout", "show_restrict_column_indirect_only", "SCENES", "DATA_API",
                    "sort_method", "Sort", "LIBRARY_OVERRIDES", "use_sync_select", "Sync Selection",
                    "scroll_to_active", "Scroll to Active", "expand_on_focus", "show_mode_column",
                    "Show Mode Column", "show_users_column", "Show Users Column", "PROPERTIES",
                    "LIBRARY_DATA_OVERRIDE", "use_filter_lib_override_system", "System Overrides",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_PT_options_search", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Search",
        bl_space_type: "OUTLINER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "OUTLINER_PT_filter",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'OUTLINER'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Search'"),
            ("bl_parent_id", "'OUTLINER_PT_filter'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_PT_options_search", name: "poll",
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
                    ("display_mode", "Eq 'LIBRARY_OVERRIDES'"),
                    ("space.lib_override_view_mode", "Eq 'HIERARCHIES'"),
                ],
                assignments: &[
                    ("space", "context.space_data"), ("display_mode", "space.display_mode"),
                    ("filter_text_supported", "True"), ("filter_text_supported", "False"),
                ],
                returns: &[
                    "filter_text_supported",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "LIBRARY_OVERRIDES", "HIERARCHIES",
                ],
            },
            MethodDef {
                owner: "OUTLINER_PT_options_search", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- space", target: "use_filter_complete", text: "Exact Match", icon: "", args: "(space, 'use_filter_complete', text='Exact Match')" },
                    LayoutNode { kind: "prop", receiver: "col <- space", target: "use_filter_case_sensitive", text: "Case Sensitive", icon: "", args: "(space, 'use_filter_case_sensitive', text='Case Sensitive')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_filter_complete", "Exact Match", "use_filter_case_sensitive", "Case Sensitive",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_PT_options_filter", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Filter",
        bl_space_type: "OUTLINER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "OUTLINER_PT_filter",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'OUTLINER'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Filter'"),
            ("bl_parent_id", "'OUTLINER_PT_filter'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_PT_options_filter", name: "poll",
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
                    ("display_mode", "Eq 'VIEW_LAYER'"),
                ],
                assignments: &[
                    ("space", "context.space_data"), ("display_mode", "space.display_mode"),
                ],
                returns: &[
                    "display_mode == 'VIEW_LAYER'",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "VIEW_LAYER",
                ],
            },
            MethodDef {
                owner: "OUTLINER_PT_options_filter", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.label", "row.prop", "col.row", "row.label", "row.prop",
                    "col.row", "row.label", "row.prop", "col.row", "row.label", "row.prop", "row.row",
                    "sub.prop", "col.column", "sub.row", "row.label", "row.prop", "sub.row", "row.label",
                    "row.prop", "sub.row", "row.label", "row.prop", "sub.row", "row.label", "row.prop",
                    "sub.row", "row.label", "row.prop", "sub.row", "row.label", "row.prop", "hasattr",
                    "hasattr", "sub.row", "row.label", "row.prop", "sub.row", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "RENDERLAYERS", args: "(icon='RENDERLAYERS')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_view_layers", text: "All View Layers", icon: "", args: "(space, 'use_filter_view_layers', text='All View Layers')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "GROUP", args: "(icon='GROUP')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_collection", text: "Collections", icon: "", args: "(space, 'use_filter_collection', text='Collections')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "OBJECT_DATAMODE", args: "(icon='OBJECT_DATAMODE')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object", text: "Objects", icon: "", args: "(space, 'use_filter_object', text='Objects')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "filter_state", text: "", icon: "", args: "(space, 'filter_state', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:enabled", receiver: "sub", target: "space.filter_state != 'ALL'", text: "", icon: "", args: "space.filter_state != 'ALL'" },
                    LayoutNode { kind: "prop", receiver: "sub <- space", target: "filter_invert", text: "", icon: "ARROW_LEFTRIGHT", args: "(space, 'filter_invert', text='', icon='ARROW_LEFTRIGHT')" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "space.use_filter_object", text: "", icon: "", args: "space.use_filter_object" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "MESH_DATA", args: "(icon='MESH_DATA')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_mesh", text: "Meshes", icon: "", args: "(space, 'use_filter_object_mesh', text='Meshes')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "ARMATURE_DATA", args: "(icon='ARMATURE_DATA')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_armature", text: "Armatures", icon: "", args: "(space, 'use_filter_object_armature', text='Armatures')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "LIGHT_DATA", args: "(icon='LIGHT_DATA')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_light", text: "Lights", icon: "", args: "(space, 'use_filter_object_light', text='Lights')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "CAMERA_DATA", args: "(icon='CAMERA_DATA')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_camera", text: "Cameras", icon: "", args: "(space, 'use_filter_object_camera', text='Cameras')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "STROKE", args: "(icon='STROKE')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_grease_pencil", text: "Grease Pencil", icon: "", args: "(space, 'use_filter_object_grease_pencil', text='Grease Pencil')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "EMPTY_DATA", args: "(icon='EMPTY_DATA')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_empty", text: "Empties", icon: "", args: "(space, 'use_filter_object_empty', text='Empties')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_others", text: "Others", icon: "", args: "(space, 'use_filter_object_others', text='Others')" },
                    LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_children", text: "Object Children", icon: "", args: "(space, 'use_filter_children', text='Object Children')" },
                ],
                checks: &[
                    ("space.filter_state", "NotEq 'ALL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                    ("col", "layout.column(align=True)"), ("row", "col.row()"), ("row", "col.row()"),
                    ("row", "col.row()"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"),
                    ("sub.enabled", "space.filter_state != 'ALL'"), ("sub", "col.column(align=True)"),
                    ("sub.active", "space.use_filter_object"), ("row", "sub.row()"), ("row", "sub.row()"),
                    ("row", "sub.row()"), ("row", "sub.row()"), ("row", "sub.row()"), ("row", "sub.row()"),
                    ("row", "sub.row()"), ("row", "sub.row()"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "RENDERLAYERS", "use_filter_view_layers", "All View Layers", "GROUP",
                    "use_filter_collection", "Collections", "OBJECT_DATAMODE", "use_filter_object", "Objects",
                    "BLANK1", "filter_state", "", "ALL", "filter_invert", "ARROW_LEFTRIGHT", "MESH_DATA",
                    "use_filter_object_mesh", "Meshes", "ARMATURE_DATA", "use_filter_object_armature",
                    "Armatures", "LIGHT_DATA", "use_filter_object_light", "Lights", "CAMERA_DATA",
                    "use_filter_object_camera", "Cameras", "STROKE", "use_filter_object_grease_pencil",
                    "Grease Pencil", "EMPTY_DATA", "use_filter_object_empty", "Empties", "hair_curves",
                    "pointclouds", "use_filter_object_others", "Others", "use_filter_children",
                    "Object Children",
                ],
            },
        ],
    },
    ClassDef {
        name: "OUTLINER_PT_options_object_data", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "OUTLINER",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "OUTLINER_PT_options_filter",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'OUTLINER'"), ("bl_region_type", "'HEADER'"), ("bl_label", "''"),
            ("bl_parent_id", "'OUTLINER_PT_options_filter'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "OUTLINER_PT_options_object_data", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- space", target: "use_filter_object_content", text: "Object Contents", icon: "", args: "(space, 'use_filter_object_content', text='Object Contents')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "use_filter_object_content", "Object Contents",
                ],
            },
            MethodDef {
                owner: "OUTLINER_PT_options_object_data", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "panel_column.row", "row.label", "row.separator", "row.prop",
                    "panel_column.row", "row.label", "row.separator", "row.prop", "panel_column.row",
                    "row.label", "row.separator", "row.prop", "panel_column.row", "row.label", "row.separator",
                    "row.prop", "panel_column.row", "row.label", "row.separator", "row.prop",
                    "panel_column.row", "row.label", "row.separator", "row.prop", "panel_column.row",
                    "row.label", "row.separator", "row.prop", "panel_column.row", "row.label", "row.separator",
                    "row.prop", "panel_column.row", "row.label", "row.separator", "row.prop",
                    "panel_column.row", "row.label", "row.separator", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:active", receiver: "layout", target: "space.use_filter_object and space.use_filter_object_content", text: "", icon: "", args: "space.use_filter_object and space.use_filter_object_content" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:use_property_split", receiver: "panel_column", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "panel_column", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "OBJECT_DATA", args: "(icon='OBJECT_DATA')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_data", text: "Object Data", icon: "", args: "(space, 'use_filter_object_data', text='Object Data')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "GROUP_VERTEX", args: "(icon='GROUP_VERTEX')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_vertex_groups", text: "Vertex Groups", icon: "", args: "(space, 'use_filter_object_vertex_groups', text='Vertex Groups')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "SHAPEKEY_DATA", args: "(icon='SHAPEKEY_DATA')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_shape_keys", text: "Shape Keys", icon: "", args: "(space, 'use_filter_object_shape_keys', text='Shape Keys')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "ANIM_DATA", args: "(icon='ANIM_DATA')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_animation", text: "Animation Data", icon: "", args: "(space, 'use_filter_object_animation', text='Animation Data')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "CONSTRAINT", args: "(icon='CONSTRAINT')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_constraints", text: "Constraints", icon: "", args: "(space, 'use_filter_object_constraints', text='Constraints')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "MODIFIER_ON", args: "(icon='MODIFIER_ON')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_modifiers", text: "Modifiers", icon: "", args: "(space, 'use_filter_object_modifiers', text='Modifiers')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "GROUP_BONE", args: "(icon='GROUP_BONE')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_bone_collections", text: "Bone Collections", icon: "", args: "(space, 'use_filter_bone_collections', text='Bone Collections')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "SHADERFX", args: "(icon='SHADERFX')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_grease_pencil_effects", text: "Grease Pencil Effects", icon: "", args: "(space, 'use_filter_grease_pencil_effects', text='Grease Pencil Effects')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BONE_DATA", args: "(icon='BONE_DATA')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_pose_bones", text: "Pose Bones", icon: "", args: "(space, 'use_filter_pose_bones', text='Pose Bones')" },
                    LayoutNode { kind: "row", receiver: "panel_column", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "MATERIAL", args: "(icon='MATERIAL')" },
                    LayoutNode { kind: "separator", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "use_filter_object_materials", text: "Materials", icon: "", args: "(space, 'use_filter_object_materials', text='Materials')" },
                ],
                checks: &[],
                assignments: &[
                    ("space", "context.space_data"), ("layout", "self.layout"),
                    ("layout.active", "space.use_filter_object and space.use_filter_object_content"),
                    ("panel_column", "layout.column(align=True)"),
                    ("panel_column.use_property_split", "False"),
                    ("panel_column.use_property_decorate", "False"), ("row", "panel_column.row(align=True)"),
                    ("row", "panel_column.row(align=True)"), ("row", "panel_column.row(align=True)"),
                    ("row", "panel_column.row(align=True)"), ("row", "panel_column.row(align=True)"),
                    ("row", "panel_column.row(align=True)"), ("row", "panel_column.row(align=True)"),
                    ("row", "panel_column.row(align=True)"), ("row", "panel_column.row(align=True)"),
                    ("row", "panel_column.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "OBJECT_DATA", "use_filter_object_data", "Object Data", "GROUP_VERTEX",
                    "use_filter_object_vertex_groups", "Vertex Groups", "SHAPEKEY_DATA",
                    "use_filter_object_shape_keys", "Shape Keys", "ANIM_DATA", "use_filter_object_animation",
                    "Animation Data", "CONSTRAINT", "use_filter_object_constraints", "Constraints",
                    "MODIFIER_ON", "use_filter_object_modifiers", "Modifiers", "GROUP_BONE",
                    "use_filter_bone_collections", "Bone Collections", "SHADERFX",
                    "use_filter_grease_pencil_effects", "Grease Pencil Effects", "BONE_DATA",
                    "use_filter_pose_bones", "Pose Bones", "MATERIAL", "use_filter_object_materials",
                    "Materials",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "has_selected_ids_in_context",
        args: &[
            "context",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "getattr", "len",
        ],
        layout: &[],
        checks: &[
            ("getattr(context, 'id', None)", "IsNot None"), ("len(context.selected_ids)", "Gt 0"),
        ],
        assignments: &[],
        returns: &[
            "True", "True", "False",
        ],
        control_flow: &[
            "If",
        ],
        nested: &[],
        strings: &[
            "id",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 18);
        assert_eq!(REGISTERED_CLASSES.len(), 18);
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(CLASSES[0].name, "OUTLINER_HT_header");
        assert!(is_registered("OUTLINER_HT_header"));
        assert_eq!(layout_node_count(), 256);
        assert!(layout_operator_targets().contains(&"outliner.collection_new"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("OUTLINER_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "OUTLINER");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("OUTLINER_HT_header").is_some());
        assert!(!classes_in_space("OUTLINER").is_empty());
    }

    #[test]
    fn outliner_selection_logic() {
        assert!(has_selected_ids(true, 0));
        assert!(has_selected_ids(false, 3));
        assert!(!has_selected_ids(false, 0));
        assert!(view_layer_options_poll("VIEW_LAYER"));
        assert!(!view_layer_options_poll("SCENES"));
    }
}
