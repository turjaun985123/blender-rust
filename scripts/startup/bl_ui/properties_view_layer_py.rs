//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_view_layer.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_view_layer.py";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy view-layer/freestyle objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Menu, Panel, UIList, ViewLayer", "bpy.app.translations: contexts as i18n_contexts", "rna_prop_ui: PropertyPanel"];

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
        name: "VIEWLAYER_UL_aov", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "aov_icon", args: &["item"], decorators: &["staticmethod"],
            calls: &["ValueError"],
            layout: &[],
            checks: &[("aov_type", "Eq 'VALUE'"), ("aov_type", "Eq 'COLOR'")], assignments: &[("aov_type", "item.type")],
            returns: &["'ERROR'", "'NODE_SOCKET_FLOAT'", "'NODE_SOCKET_RGBA'"], control_flow: &["if"] },
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname"], decorators: &[],
            calls: &["layout.row", "row.split", "split.row()", "split.row", "self.aov_icon", "split.row()", "split.row"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "split", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "split.row()", target: "name", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "split.row()", target: "type", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("row", "layout.row()"), ("split", "row.split()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "ViewLayerButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "view_layer", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "view_layer")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_context_layer", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_options", "HIDE_HEADER"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_search"],
            layout: &[
                LayoutNode { kind: "template_search", receiver: "layout", target: "view_layer", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("window", "context.window"), ("scene", "context.scene")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "View Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "View Layer"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use", text: "Use for Rendering", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_single_layer", text: "Render Single Layer", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("scene", "context.scene"), ("rd", "scene.render"), ("layer", "context.view_layer"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer_passes", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Passes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Passes"), ("COMPAT_ENGINES", "BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_eevee_layer_passes_data", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Data",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_label", "Data"), ("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "col.prop", "layout.column", "col.prop", "col.column", "sub.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_combined", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_mist", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_normal", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_position", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "not scene.render.use_motion_blur", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_pass_vector", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_grease_pencil", text: "Grease Pencil", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "denoising_store_passes", text: "Denoising Data", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "view_layer_eevee.denoising_store_passes", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "denoising_pass_use_albedo_roughness_weighting", text: "Albedo Roughness Weighting", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "denoising_store_passes", text: "Denoising Data", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("view_layer", "context.view_layer"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "not scene.render.use_motion_blur"), ("view_layer_eevee", "view_layer.eevee"), ("prefs", "context.preferences"), ("use_debug", "prefs.view.show_developer_ui"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "view_layer_eevee.denoising_store_passes")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_workbench_layer_passes_data", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Data",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_label", "Data"), ("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_combined", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_z", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_grease_pencil", text: "Grease Pencil", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_eevee_layer_passes_light", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Light",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_label", "Light"), ("bl_translation_context", "i18n_contexts.render_layer"), ("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_diffuse_direct", text: "Light", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_diffuse_color", text: "Color", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_glossy_direct", text: "Light", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_glossy_color", text: "Color", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_transmission_direct", text: "Light", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_transmission_color", text: "Color", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_volume_direct", text: "Light", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_emit", text: "Emission", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_environment", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_shadow", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_ambient_occlusion", text: "Ambient Occlusion", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_transparent", text: "Transparent", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "col", target: "view_layer.use_pass_ambient_occlusion", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "ambient_occlusion_distance", text: "Occlusion Distance", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer"), ("view_layer_eevee", "view_layer.eevee"), ("col", "layout.column()"), ("col", "layout.column()"), ("col", "layout.column()"), ("col", "layout.column()"), ("col", "layout.column()"), ("col", "layout.column()"), ("col.active", "view_layer.use_pass_ambient_occlusion")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "ViewLayerAOVPanelHelper", bases: &["ViewLayerButtonsPanel"],
        bl_idname: "", bl_label: "Shader AOV",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Shader AOV")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.column", "sub.operator", "sub.operator", "layout.label_multiline"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "template_list", receiver: "col", target: "VIEWLAYER_UL_aov", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "sub", target: "scene.view_layer_add_aov", text: "", icon: "ADD" },
                LayoutNode { kind: "operator", receiver: "sub", target: "scene.view_layer_remove_aov", text: "", icon: "REMOVE" },
                LayoutNode { kind: "label_multiline", receiver: "layout", target: "", text: "Conflicts with another render pass with the same name", icon: "STATUS_ERROR" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("sub", "col.column()"), ("aov", "view_layer.active_aov")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer_passes_aov", bases: &["ViewLayerAOVPanelHelper", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "ViewLayerCryptomattePanelHelper", bases: &["ViewLayerButtonsPanel"],
        bl_idname: "", bl_label: "Cryptomatte",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Cryptomatte")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "any", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_cryptomatte_object", text: "Object", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_cryptomatte_material", text: "Material", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_pass_cryptomatte_asset", text: "Asset", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "set:active", receiver: "col", target: "any()", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "pass_cryptomatte_depth", text: "Levels", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer"), ("col", "layout.column()"), ("col", "layout.column()"), ("col.active", "any()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer_passes_cryptomatte", bases: &["ViewLayerCryptomattePanelHelper", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "VIEWLAYER_MT_lightgroup_sync", bases: &["Menu"],
        bl_idname: "", bl_label: "Lightgroup Sync",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Lightgroup Sync")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "scene.view_layer_add_used_lightgroups", text: "", icon: "ADD" },
                LayoutNode { kind: "operator", receiver: "layout", target: "scene.view_layer_remove_unused_lightgroups", text: "", icon: "REMOVE" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "ViewLayerLightgroupsPanelHelper", bases: &["ViewLayerButtonsPanel"],
        bl_idname: "", bl_label: "Light Groups",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Light Groups")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.column", "sub.operator", "sub.operator", "sub.separator", "sub.menu"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "template_list", receiver: "col", target: "UI_UL_list", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "sub", target: "scene.view_layer_add_lightgroup", text: "", icon: "ADD" },
                LayoutNode { kind: "operator", receiver: "sub", target: "scene.view_layer_remove_lightgroup", text: "", icon: "REMOVE" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "" },
                LayoutNode { kind: "menu", receiver: "sub", target: "VIEWLAYER_MT_lightgroup_sync", text: "", icon: "DOWNARROW_HLT" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("sub", "col.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer_passes_lightgroups", bases: &["ViewLayerLightgroupsPanelHelper", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEWLAYER_PT_layer_passes", bl_options: &[],
        attrs: &[("bl_parent_id", "VIEWLAYER_PT_layer_passes"), ("COMPAT_ENGINES", "CYCLES")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "VIEWLAYER_PT_filter", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Filter",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Filter"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.column", "col.row", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_sky", text: "Environment", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_solid", text: "Surfaces", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_strand", text: "Curves", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_volumes", text: "Volumes", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_grease_pencil", text: "Grease Pencil", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_motion_blur", text: "Motion Blur", icon: "" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "scene.render.use_motion_blur", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("view_layer", "context.view_layer"), ("col", "layout.column()"), ("col", "layout.column()"), ("sub", "col.row()"), ("sub.active", "scene.render.use_motion_blur")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_override", bases: &["ViewLayerButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Override",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Override"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE, CYCLES")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "material_override", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "world_override", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "layout", target: "samples", text: "", icon: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("view_layer", "context.view_layer")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEWLAYER_PT_layer_custom_props", bases: &["PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "view_layer", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "view_layer"), ("_context_path", "view_layer"), ("_property_type", "ViewLayer")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["VIEWLAYER_MT_lightgroup_sync", "VIEWLAYER_PT_context_layer", "VIEWLAYER_PT_layer", "VIEWLAYER_PT_layer_passes", "VIEWLAYER_PT_workbench_layer_passes_data", "VIEWLAYER_PT_eevee_layer_passes_data", "VIEWLAYER_PT_eevee_layer_passes_light", "VIEWLAYER_PT_layer_passes_cryptomatte", "VIEWLAYER_PT_layer_passes_aov", "VIEWLAYER_PT_layer_passes_lightgroups", "VIEWLAYER_PT_filter", "VIEWLAYER_PT_override", "VIEWLAYER_PT_layer_custom_props", "VIEWLAYER_UL_aov", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(VIEWLAYER_MT_lightgroup_sync, VIEWLAYER_PT_context_layer, VIEWLAYER_PT_layer, VIEWLAYER_PT_layer_passes, VIEWLAYER_PT_workbench_layer_passes_data, VIEWLAYER_PT_eevee_layer_passes_data, VIEWLAYER_PT_eevee_layer_passes_light, VIEWLAYER_PT_layer_passes_cryptomatte, VIEWLAYER_PT_layer_passes_aov, VIEWLAYER_PT_layer_passes_lightgroups, VIEWLAYER_PT_filter, VIEWLAYER_PT_override, VIEWLAYER_PT_layer_custom_props, VIEWLAYER_UL_aov)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 18); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "VIEWLAYER_UL_aov"); assert!(class_by_name("VIEWLAYER_UL_aov").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_view_layer.py"); assert_eq!(ORIGINAL_LINES, 387); }
}
