//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_scene.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_scene.py";
pub const ORIGINAL_LINES: u32 = 515;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy scene objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin", "bl_ui.properties_physics_common: point_cache_ui, effector_weights_ui", "bpy.app.translations: pgettext_iface as iface_"];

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
        name: "SCENE_UL_keying_set_paths", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.enum_item_icon", "layout.label"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("kspath", "item"), ("icon", "layout.enum_item_icon()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SceneButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "scene", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "scene")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "SCENE_PT_context_scene", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_options", "HIDE_HEADER")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "scene", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("window", "context.window")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_scene", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Scene",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Scene")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "camera", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "background_set", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "active_clip", text: "Active Clip", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_scene_dynamic_override", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Scene Dynamic Overrides",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Scene Dynamic Overrides")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.preferences.experimental.use_dynamic_overrides"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_dynamic_override_tree"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "dynamic_override", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_unit", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Units",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Units"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.column", "subcol.prop", "subcol.prop", "subcol.prop", "subcol.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "system", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:enabled", receiver: "col", target: "unit.system != 'NONE'", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "scale_length", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_separate", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "system_rotation", text: "Rotation", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:enabled", receiver: "subcol", target: "unit.system != 'NONE'", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "length_unit", text: "Length", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "mass_unit", text: "Mass", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "time_unit", text: "Time", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "temperature_unit", text: "Temperature", icon: "" },
            ],
            checks: &[("unit.system", "NotEq 'NONE'"), ("unit.system", "NotEq 'NONE'")], assignments: &[("layout", "self.layout"), ("unit", "context.scene.unit_settings"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("col", "layout.column()"), ("col.enabled", "unit.system != 'NONE'"), ("col", "layout.column()"), ("subcol", "col.column()"), ("subcol.enabled", "unit.system != 'NONE'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SceneKeyingSetsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_keyframing_settings", args: &["context", "layout", "ks", "ksp"], decorators: &["staticmethod"],
            calls: &["SceneKeyingSetsPanel._draw_keyframing_setting", "iface_", "SceneKeyingSetsPanel._draw_keyframing_setting", "iface_"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "_draw_keyframing_setting", args: &["context", "layout", "ks", "ksp", "label", "toggle_prop", "prop", "userpref_fallback"], decorators: &["staticmethod"],
            calls: &["getattr", "layout.row", "row.row", "getattr", "subrow.prop", "subrow.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "getattr()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "item", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "owner", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "item", text: "", icon: "STYLUS_PRESSURE" },
            ],
            checks: &[], assignments: &[("item", "ksp"), ("owner", "ks"), ("propname", "prop"), ("owner", "context.preferences.edit"), ("propname", "userpref_fallback"), ("propname", "prop"), ("item", "ks"), ("owner", "context.preferences.edit"), ("propname", "userpref_fallback"), ("propname", "prop"), ("row", "layout.row()"), ("subrow", "row.row()"), ("subrow.active", "getattr()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_keying_sets", bases: &["SceneButtonsPanel", "SceneKeyingSetsPanel", "Panel"],
        bl_idname: "", bl_label: "Keying Sets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Keying Sets"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "subcol.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "template_list", receiver: "col", target: "UI_UL_list", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "col", target: "anim.keying_set_add", text: "", icon: "ADD" },
                LayoutNode { kind: "operator", receiver: "col", target: "anim.keying_set_remove", text: "", icon: "REMOVE" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "bl_description", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:operator_context", receiver: "subcol", target: "INVOKE_DEFAULT", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "subcol", target: "anim.keying_set_export", text: "Export to File", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("flow", "layout.grid_flow()"), ("ks", "scene.keying_sets.active"), ("col", "flow.column()"), ("subcol", "flow.column()"), ("subcol.operator_context", "INVOKE_DEFAULT"), ("subcol.operator('anim.keying_set_export', text='Export to File').filepath", "keyingset.py")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_keyframing_settings", bases: &["SceneButtonsPanel", "SceneKeyingSetsPanel", "Panel"],
        bl_idname: "", bl_label: "Keyframing Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "SCENE_PT_keying_sets", bl_options: &[],
        attrs: &[("bl_label", "Keyframing Settings"), ("bl_parent_id", "SCENE_PT_keying_sets")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ks", "context.scene.keying_sets.active")],
            returns: &["ks and ks.is_path_absolute"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.label", "self.draw_keyframing_settings", "col.separator", "flow.column", "col.label", "self.draw_keyframing_settings"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "col", target: "RIGHT", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "General Override", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "col", target: "RIGHT", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Active Set Override", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("ks", "scene.keying_sets.active"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col.alignment", "RIGHT"), ("ksp", "ks.paths.active"), ("col", "flow.column()"), ("col.alignment", "RIGHT")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_keying_set_paths", bases: &["SceneButtonsPanel", "SceneKeyingSetsPanel", "Panel"],
        bl_idname: "", bl_label: "Active Keying Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "SCENE_PT_keying_sets", bl_options: &[],
        attrs: &[("bl_label", "Active Keying Set"), ("bl_parent_id", "SCENE_PT_keying_sets")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ks", "context.scene.keying_sets.active")],
            returns: &["ks and ks.is_path_absolute"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.label", "layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator", "layout.grid_flow", "flow.column", "col.template_any_ID", "col.separator", "col.template_path_builder", "flow.column", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Paths:", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "template_list", receiver: "col", target: "SCENE_UL_keying_set_paths", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "col", target: "anim.keying_set_path_add", text: "", icon: "ADD" },
                LayoutNode { kind: "operator", receiver: "col", target: "anim.keying_set_path_remove", text: "", icon: "REMOVE" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:alignment", receiver: "col", target: "RIGHT", text: "", icon: "" },
                LayoutNode { kind: "template_any_ID", receiver: "col", target: "id", text: "Target ID-Block", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_entire_array", text: "Array All Items", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "array_index", text: "Index", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "group_method", text: "F-Curve Grouping", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "group", text: "", icon: "" },
            ],
            checks: &[("ksp.group_method", "Eq 'NAMED'")], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("ks", "scene.keying_sets.active"), ("row", "layout.row()"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("flow", "layout.grid_flow()"), ("ksp", "ks.paths.active"), ("col", "flow.column()"), ("col.alignment", "RIGHT"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_audio", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Audio",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Audio"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.separator", "col.column", "col.prop", "col.prop", "col.prop", "col.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "audio_volume", text: "", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "audio_distance_model", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "audio_doppler_speed", text: "Doppler Speed", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "audio_doppler_factor", text: "Doppler Factor", icon: "" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "sound.bake_animation", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col", "col.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_physics", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Gravity",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Gravity"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_gravity", text: "", icon: "" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "scene.use_gravity", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "gravity", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("layout.active", "scene.use_gravity")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_simulation", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Simulation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Simulation"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column", "subcol.prop", "subcol.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_custom_simulation_range", text: "Simulation Range", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "subcol", target: "scene.use_custom_simulation_range", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "simulation_frame_start", text: "Start", icon: "" },
                LayoutNode { kind: "prop", receiver: "subcol", target: "simulation_frame_end", text: "End", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("col", "layout.column()"), ("subcol", "col.column()"), ("subcol.active", "scene.use_custom_simulation_range")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_rigid_body_world", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Rigid Body World",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Rigid Body World"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "enabled", text: "", icon: "" },
            ],
            checks: &[("rbw", "IsNot None")], assignments: &[("scene", "context.scene"), ("rbw", "scene.rigidbody_world")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "rigidbody.world_add", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "rigidbody.world_remove", text: "", icon: "" },
            ],
            checks: &[("rbw", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("rbw", "scene.rigidbody_world")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RigidBodySubPanel", bases: &["SceneButtonsPanel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "SCENE_PT_rigid_body_world", bl_options: &[],
        attrs: &[("bl_parent_id", "SCENE_PT_rigid_body_world")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.scene")],
            returns: &["scene and scene.rigidbody_world"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_rigid_body_world_settings", bases: &["RigidBodySubPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Settings")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.column", "col.prop", "col.prop", "col.column", "col.prop", "flow.column", "col.prop", "col.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "col", target: "rbw.enabled", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "collection", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "constraints", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "time_scale", text: "Speed", icon: "" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "col", target: "rbw.enabled", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_split_impulse", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "substeps_per_frame", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "solver_iterations", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("rbw", "scene.rigidbody_world"), ("flow", "layout.grid_flow()"), ("col", "flow.column()"), ("col.active", "rbw.enabled"), ("col", "col.column()"), ("col", "col.column()"), ("col", "flow.column()"), ("col.active", "rbw.enabled"), ("col", "col.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_rigid_body_cache", bases: &["RigidBodySubPanel", "Panel"],
        bl_idname: "", bl_label: "Cache",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Cache"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["point_cache_ui"],
            layout: &[],
            checks: &[("rbw.point_cache.is_baked", "Is False")], assignments: &[("scene", "context.scene"), ("rbw", "scene.rigidbody_world")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_rigid_body_field_weights", bases: &["RigidBodySubPanel", "Panel"],
        bl_idname: "", bl_label: "Field Weights",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "SCENE_PT_rigid_body_world", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Field Weights"), ("bl_parent_id", "SCENE_PT_rigid_body_world"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["effector_weights_ui"],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.scene"), ("rbw", "scene.rigidbody_world")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_eevee_light_probes", bases: &["SceneButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Light Probes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Light Probes"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.row", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "gi_cubemap_resolution", text: "Spheres Resolution", icon: "" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.lightprobe_cache_bake", text: "Bake All Light Probe Volumes", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.lightprobe_cache_free", text: "", icon: "TRASH" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("props", "scene.eevee"), ("col", "layout.column()"), ("row", "col.row()"), ("row.operator('object.lightprobe_cache_bake', text='Bake All Light Probe Volumes').subset", "ALL"), ("row.operator('object.lightprobe_cache_free', text='', icon='TRASH').subset", "ALL")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_animation", bases: &["SceneButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "scene")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Scene", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_custom_props", bases: &["SceneButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "scene"), ("_property_type", "bpy.types.Scene")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["SCENE_UL_keying_set_paths", "SCENE_PT_context_scene", "SCENE_PT_scene", "SCENE_PT_scene_dynamic_override", "SCENE_PT_unit", "SCENE_PT_physics", "SCENE_PT_simulation", "SCENE_PT_keying_sets", "SCENE_PT_keying_set_paths", "SCENE_PT_keyframing_settings", "SCENE_PT_audio", "SCENE_PT_rigid_body_world", "SCENE_PT_rigid_body_world_settings", "SCENE_PT_rigid_body_cache", "SCENE_PT_rigid_body_field_weights", "SCENE_PT_eevee_light_probes", "SCENE_PT_animation", "SCENE_PT_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(SCENE_UL_keying_set_paths, SCENE_PT_context_scene, SCENE_PT_scene, SCENE_PT_scene_dynamic_override, SCENE_PT_unit, SCENE_PT_physics, SCENE_PT_simulation, SCENE_PT_keying_sets, SCENE_PT_keying_set_paths, SCENE_PT_keyframing_settings, SCENE_PT_audio, SCENE_PT_rigid_body_world, SCENE_PT_rigid_body_world_settings, SCENE_PT_rigid_body_cache, SCENE_PT_rigid_body_field_weights, SCENE_PT_eevee_light_probes, SCENE_PT_animation, SCENE_PT_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 21); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SCENE_UL_keying_set_paths"); assert!(class_by_name("SCENE_UL_keying_set_paths").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_scene.py"); assert_eq!(ORIGINAL_LINES, 515); }
}
