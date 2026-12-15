//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_properties.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_properties.py";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy properties-space/tab objects not modelled";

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


/// One properties-editor tab: visibility property, label and icon, in the
/// order of `tabs_attr_infos`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabAttrInfo {
    pub prop: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

pub const TABS_ATTR_INFOS: &[TabAttrInfo] = &[
    TabAttrInfo { prop: "show_properties_tool", label: "Tool", icon: "TOOL_SETTINGS" },
    TabAttrInfo { prop: "show_properties_render", label: "Render", icon: "SCENE" },
    TabAttrInfo { prop: "show_properties_output", label: "Output", icon: "OUTPUT" },
    TabAttrInfo { prop: "show_properties_scene", label: "Scene", icon: "SCENE_DATA" },
    TabAttrInfo { prop: "show_properties_view_layer", label: "View Layer", icon: "RENDERLAYERS" },
    TabAttrInfo { prop: "show_properties_compositor", label: "Compositor & Effects", icon: "NODE_COMPOSITING" },
    TabAttrInfo { prop: "show_properties_world", label: "World", icon: "WORLD" },
    TabAttrInfo { prop: "show_properties_collection", label: "Collection", icon: "GROUP" },
    TabAttrInfo { prop: "show_properties_object", label: "Object", icon: "OBJECT_DATA" },
    TabAttrInfo { prop: "show_properties_modifiers", label: "Modifiers", icon: "MODIFIER" },
    TabAttrInfo { prop: "show_properties_effects", label: "Effects", icon: "SHADERFX" },
    TabAttrInfo { prop: "show_properties_particles", label: "Particles", icon: "PARTICLES" },
    TabAttrInfo { prop: "show_properties_physics", label: "Physics", icon: "PHYSICS" },
    TabAttrInfo { prop: "show_properties_constraints", label: "Constraints", icon: "CONSTRAINT" },
    TabAttrInfo { prop: "show_properties_data", label: "Data", icon: "MESH_DATA" },
    TabAttrInfo { prop: "show_properties_bone", label: "Bone", icon: "BONE_DATA" },
    TabAttrInfo { prop: "show_properties_bone_constraints", label: "Bone Constraints", icon: "CONSTRAINT_BONE" },
    TabAttrInfo { prop: "show_properties_material", label: "Material", icon: "MATERIAL" },
    TabAttrInfo { prop: "show_properties_texture", label: "Texture", icon: "TEXTURE" },
    TabAttrInfo { prop: "show_properties_strip", label: "Strip", icon: "SEQ_STRIP" },
    TabAttrInfo { prop: "show_properties_strip_modifier", label: "Strip Modifiers", icon: "SEQ_STRIP_MODIFIER" },
];

pub fn tab_by_prop(prop: &str) -> Option<&'static TabAttrInfo> {
    TABS_ATTR_INFOS.iter().find(|t| t.prop == prop)
}

/// The search field shows when at least one tab is visible.
pub fn search_poll(tab_visible: &[bool]) -> bool {
    tab_visible.iter().any(|v| *v)
}

/// Whether any tab is hidden (the options popover's concern).
pub fn has_hidden_tabs(tab_visible: &[bool]) -> bool {
    !tab_visible.iter().all(|v| *v)
}

pub const IMPORTS: &[&str] = &[
    "bpy.types: Header, Panel", "rna_prop_ui: PropertyPanel", "bl_ui: anim",
    "bpy.app.translations: pgettext_iface as iface_",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("tabs_attr_infos", "(('show_properties_tool', 'Tool', 'TOOL_SETTINGS'), ('show_properties_render', 'Render', 'SCENE'), ('show_properties_output', 'Output', 'OUTPUT'), ('show_properties_scene', 'Scene', 'SCENE_DATA'), ('show_properties_view_layer', 'View Layer', 'RENDERLAYERS'), ('show_properties_compositor', 'Compositor & Effects', 'NODE_COMPOSITING'), ('show_properties_world', 'World', 'WORLD'), ('show_properties_collection', 'Collection', 'GROUP'), ('show_properties_object', 'Object', 'OBJECT_DATA'), ('show_properties_modifiers', 'Modifiers', 'MODIFIER'), ('show_properties_effects', 'Effects', 'SHADERFX'), ('show_properties_particles', 'Particles', 'PARTICLES'), ('show_properties_physics', 'Physics', 'PHYSICS'), ('show_properties_constraints', 'Constraints', 'CONSTRAINT'), ('show_properties_data', 'Data', 'MESH_DATA'), ('show_properties_bone', 'Bone', 'BONE_DATA'), ('show_properties_bone_constraints', 'Bone Constraints', 'CONSTRAINT_BONE'), ('show_properties_material', 'Material', 'MATERIAL'), ('show_properties_texture', 'Texture', 'TEXTURE'), ('show_properties_strip', 'Strip', 'SEQ_STRIP'), ('show_properties_strip_modifier', 'Strip Modifiers', 'SEQ_STRIP_MODIFIER'))"),
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "PROPERTIES_HT_header", "PROPERTIES_PT_navigation_bar", "PROPERTIES_PT_options",
    "PROPERTIES_PT_visibility",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "PROPERTIES_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "PROPERTIES",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'PROPERTIES'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROPERTIES_HT_header", name: "_search_poll",
                args: &[
                    "space",
                ],
                decorators: &[
                    "staticmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "any", "getattr",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "any((getattr(space, tab_info[0]) for tab_info in tabs_attr_infos))",
                ],
                control_flow: &[
                    "GeneratorExp",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PROPERTIES_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.separator_spacer", "self._search_poll", "min", "max",
                    "layout.row", "row.label", "layout.prop", "layout.separator_spacer", "layout.popover",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:scale_x", receiver: "row", target: "layout_scale", text: "", icon: "", args: "layout_scale" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                    LayoutNode { kind: "prop", receiver: "layout <- view", target: "search_filter", text: "", icon: "VIEWZOOM", args: "(view, 'search_filter', icon='VIEWZOOM', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "PROPERTIES_PT_options", text: "", icon: "", args: "(panel='PROPERTIES_PT_options', text='')" },
                ],
                checks: &[
                    ("layout_scale", "Gt 0"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("view", "context.space_data"), ("region", "context.region"),
                    ("ui_scale", "context.preferences.system.ui_scale"),
                    ("content_size_est", "160 * ui_scale"),
                    ("layout_scale", "min(1, max(0, region.width / content_size_est - 1))"),
                    ("row", "layout.row()"), ("row.scale_x", "layout_scale"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "BLANK1", "search_filter", "VIEWZOOM", "", "PROPERTIES_PT_options",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROPERTIES_PT_navigation_bar", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Navigation Bar",
        bl_space_type: "PROPERTIES",
        bl_region_type: "NAVIGATION_BAR",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "HIDE_HEADER",
        ],
        attrs: &[
            ("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'NAVIGATION_BAR'"),
            ("bl_label", "'Navigation Bar'"), ("bl_options", "{'HIDE_HEADER'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROPERTIES_PT_navigation_bar", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop_tabs_enum", "layout.prop_tabs_enum", "layout.row", "sub.separator",
                    "sub.popover", "has_hidden_tabs",
                ],
                layout: &[
                    LayoutNode { kind: "set:scale_x", receiver: "layout", target: "1.4", text: "", icon: "", args: "1.4" },
                    LayoutNode { kind: "set:scale_y", receiver: "layout", target: "1.4", text: "", icon: "", args: "1.4" },
                    LayoutNode { kind: "prop_tabs_enum", receiver: "layout <- view", target: "context", text: "", icon: "", args: "(view, 'context', data_highlight=view, property_highlight='tab_search_results', icon_only=True)" },
                    LayoutNode { kind: "prop_tabs_enum", receiver: "layout <- view", target: "context", text: "", icon: "", args: "(view, 'context', icon_only=True)" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:alignment", receiver: "sub", target: "'CENTER'", text: "", icon: "", args: "'CENTER'" },
                    LayoutNode { kind: "set:emboss", receiver: "sub", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                    LayoutNode { kind: "set:scale_x", receiver: "sub", target: "0.8", text: "", icon: "", args: "0.8" },
                    LayoutNode { kind: "set:scale_y", receiver: "sub", target: "0.8", text: "", icon: "", args: "0.8" },
                    LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "(factor=0.7)" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "PROPERTIES_PT_visibility", text: "", icon: "", args: "(panel='PROPERTIES_PT_visibility', text='', direction='HORIZONTAL')" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "has_hidden_tabs(view)", text: "", icon: "", args: "has_hidden_tabs(view)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("view", "context.space_data"), ("layout.scale_x", "1.4"),
                    ("layout.scale_y", "1.4"), ("sub", "layout.row(align=True)"),
                    ("sub.alignment", "'CENTER'"), ("sub.emboss", "'NONE'"), ("sub.scale_x", "0.8"),
                    ("sub.scale_y", "0.8"), ("sub.active", "has_hidden_tabs(view)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "context", "tab_search_results", "CENTER", "NONE", "PROPERTIES_PT_visibility", "",
                    "HORIZONTAL",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROPERTIES_PT_options", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Options",
        bl_space_type: "PROPERTIES",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("__doc__", "Show options for the properties editor"), ("bl_space_type", "'PROPERTIES'"),
            ("bl_region_type", "'HEADER'"), ("bl_label", "'Options'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROPERTIES_PT_options", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.row().prop", "col.row",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Sync with Outliner", icon: "", args: "(text='Sync with Outliner')" },
                    LayoutNode { kind: "prop", receiver: "col.row() <- space", target: "outliner_sync", text: "", icon: "", args: "(space, 'outliner_sync', expand=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("space", "context.space_data"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "Sync with Outliner", "outliner_sync",
                ],
            },
        ],
    },
    ClassDef {
        name: "PropertiesAnimationMixin", bases: &[],
        bl_idname: "",
        bl_label: "Animation",
        bl_space_type: "PROPERTIES",
        bl_region_type: "WINDOW",
        bl_context: "data",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("__doc__", "Mix-in class for Animation panels.\n\n    This class can be used to show a generic 'Animation' panel for IDs shown in\n    the properties editor. Specific ID types need specific subclasses.\n\n    For an example, see DATA_PT_camera_animation in properties_data_camera.py\n    "),
            ("__expr__", "context.{_animatable_id_context_property} is used to find the animated ID."),
            ("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'"),
            ("bl_label", "'Animation'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
            ("bl_order", "PropertyPanel.bl_order - 1"), ("_animated_id_context_property", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PropertiesAnimationMixin", name: "_animated_id",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "'set _animated_id_context_property on {!r}'.format", "getattr",
                ],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[
                    "getattr(context, cls._animated_id_context_property, None)",
                ],
                control_flow: &[
                    "Assert",
                ],
                nested: &[],
                strings: &[
                    "set _animated_id_context_property on {!r}",
                ],
            },
            MethodDef {
                owner: "PropertiesAnimationMixin", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls._animated_id",
                ],
                layout: &[],
                checks: &[
                    ("animated_id", "IsNot None"),
                ],
                assignments: &[
                    ("animated_id", "cls._animated_id(context)"),
                ],
                returns: &[
                    "animated_id is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PropertiesAnimationMixin", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "self.draw_action_and_slot_selector", "self._animated_id",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("col", "layout.column(align=True)"),
                    ("col.use_property_split", "True"), ("col.use_property_decorate", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "PropertiesAnimationMixin", name: "draw_action_and_slot_selector",
                args: &[
                    "cls", "context", "layout", "animated_id",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "cls.mro", "print",
                    "'PropertiesAnimationMixin: no animatable data-block, this is a bug in one of these classes: {!r}'.format",
                    "layout.label", "anim.draw_action_and_slot_selector_for_id",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "No animatable data-block, please report as bug", icon: "STATUS_ERROR", args: "(text='No animatable data-block, please report as bug', icon='STATUS_ERROR')" },
                ],
                checks: &[],
                assignments: &[
                    ("class_list", "[c.__name__ for c in cls.mro()]"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "ListComp",
                ],
                nested: &[],
                strings: &[
                    "PropertiesAnimationMixin: no animatable data-block, this is a bug in one of these classes: {!r}",
                    "No animatable data-block, please report as bug", "STATUS_ERROR",
                ],
            },
        ],
    },
    ClassDef {
        name: "PROPERTIES_PT_visibility", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Visibility",
        bl_space_type: "PROPERTIES",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("__doc__", "Choose visibility of tabs in the properties editor"),
            ("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Visibility'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "PROPERTIES_PT_visibility", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.row", "row.label", "iface_", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Visible Tabs", icon: "", args: "(text='Visible Tabs')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "iface_(name)", icon: "icon", args: "(text=iface_(name), icon=icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- space", target: "prop", text: "", icon: "", args: "(space, prop, text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("space", "context.space_data"), ("layout", "self.layout"),
                    ("layout.use_property_decorate", "False"), ("col", "layout.column(align=True)"),
                    ("for (prop, name, icon)", "tabs_attr_infos"), ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "For",
                ],
                nested: &[],
                strings: &[
                    "Visible Tabs", "",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "has_hidden_tabs",
        args: &[
            "space",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "all", "getattr",
        ],
        layout: &[],
        checks: &[],
        assignments: &[],
        returns: &[
            "not all((getattr(space, tab_info[0]) for tab_info in tabs_attr_infos))",
        ],
        control_flow: &[
            "GeneratorExp",
        ],
        nested: &[],
        strings: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 5);
        assert_eq!(REGISTERED_CLASSES.len(), 4);
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(CLASSES[0].name, "PROPERTIES_HT_header");
        assert!(is_registered("PROPERTIES_HT_header"));
        assert!(!is_registered("PropertiesAnimationMixin"));
        assert_eq!(layout_node_count(), 34);
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("PROPERTIES_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "PROPERTIES");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("PROPERTIES_HT_header").is_some());
        assert!(!classes_in_space("PROPERTIES").is_empty());
    }

    #[test]
    fn tab_visibility_logic() {
        assert_eq!(TABS_ATTR_INFOS.len(), 21);
        assert_eq!(TABS_ATTR_INFOS[0].prop, "show_properties_tool");
        assert_eq!(tab_by_prop("show_properties_material").unwrap().icon,
                   "MATERIAL");
        assert!(tab_by_prop("show_properties_nope").is_none());
        assert!(search_poll(&[false, true]));
        assert!(!search_poll(&[false, false]));
        assert!(has_hidden_tabs(&[true, false]));
        assert!(!has_hidden_tabs(&[true, true]));
    }
}
