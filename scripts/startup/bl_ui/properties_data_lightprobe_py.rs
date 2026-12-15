//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_lightprobe.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_lightprobe.py";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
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
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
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


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "DataButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.lightprobe and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_lightprobe", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("probe", "context.lightprobe"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Probe",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Probe'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "sub.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "Distance", icon: "", args: "(probe, 'influence_distance', text='Distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff", text: "", icon: "", args: "(probe, 'falloff')" },
                LayoutNode { kind: "prop", receiver: "col", target: "intensity", text: "", icon: "", args: "(probe, 'intensity')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_x", text: "Resolution X", icon: "", args: "(probe, 'resolution_x', text='Resolution X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_y", text: "Y", icon: "", args: "(probe, 'resolution_y', text='Y')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_z", text: "Z", icon: "", args: "(probe, 'resolution_z', text='Z')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "Distance", icon: "", args: "(probe, 'influence_distance', text='Distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff", text: "", icon: "", args: "(probe, 'falloff')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_type", text: "", icon: "", args: "(probe, 'influence_type')" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "Radius", icon: "", args: "(probe, 'influence_distance', text='Radius')" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "Size", icon: "", args: "(probe, 'influence_distance', text='Size')" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff", text: "", icon: "", args: "(probe, 'falloff')" },
                LayoutNode { kind: "prop", receiver: "col", target: "intensity", text: "", icon: "", args: "(probe, 'intensity')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_start", text: "Clipping Offset", icon: "", args: "(probe, 'clip_start', text='Clipping Offset')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_start", text: "Clipping Start", icon: "", args: "(probe, 'clip_start', text='Clipping Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_end", text: "End", icon: "", args: "(probe, 'clip_end', text='End', text_ctxt=i18n_contexts.id_camera)" },
            ],
            checks: &[("probe.type", "Eq 'VOLUME'"), ("probe.type", "Eq 'PLANE'"), ("probe.influence_type", "Eq 'ELIPSOID'"), ("probe.type", "Eq 'PLANE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("col", "layout.column()"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_eevee", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Probe",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Probe'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.separator", "col.column", "sub.prop", "sub.prop", "sub.prop", "col.separator", "col.prop", "col.column", "sub.prop", "sub.prop", "col.separator", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "intensity", text: "", icon: "", args: "(probe, 'intensity')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "normal_bias", text: "", icon: "", args: "(probe, 'normal_bias')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "view_bias", text: "", icon: "", args: "(probe, 'view_bias')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "facing_bias", text: "", icon: "", args: "(probe, 'facing_bias')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "validity_threshold", text: "", icon: "", args: "(probe, 'validity_threshold')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "dilation_threshold", text: "", icon: "", args: "(probe, 'dilation_threshold')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "dilation_radius", text: "Radius", icon: "", args: "(probe, 'dilation_radius', text='Radius')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_type", text: "", icon: "", args: "(probe, 'influence_type')" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "influence_text", icon: "", args: "(probe, 'influence_distance', text=influence_text)" },
                LayoutNode { kind: "prop", receiver: "col", target: "falloff", text: "", icon: "", args: "(probe, 'falloff')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "influence_distance", text: "Distance", icon: "", args: "(probe, 'influence_distance', text='Distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "parallax_distance", text: "Parallax", icon: "", args: "(probe, 'parallax_distance', text='Parallax')" },
            ],
            checks: &[("probe.type", "Eq 'VOLUME'"), ("probe.type", "Eq 'SPHERE'"), ("probe.influence_type", "Eq 'ELIPSOID'"), ("probe.type", "Eq 'PLANE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("col", "layout.column()"), ("influence_text", "'Radius'"), ("influence_text", "'Size'"), ("col", "layout.column()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_visibility", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Visibility",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_lightprobe", bl_options: &[],
        attrs: &[("bl_label", "'Visibility'"), ("bl_parent_id", "'DATA_PT_lightprobe'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.row", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "visibility_buffer_bias", text: "Bias", icon: "", args: "(probe, 'visibility_buffer_bias', text='Bias')" },
                LayoutNode { kind: "prop", receiver: "col", target: "visibility_bleed_bias", text: "Bleed Bias", icon: "", args: "(probe, 'visibility_bleed_bias', text='Bleed Bias')" },
                LayoutNode { kind: "prop", receiver: "col", target: "visibility_blur", text: "Blur", icon: "", args: "(probe, 'visibility_blur', text='Blur')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "visibility_collection", text: "", icon: "", args: "(probe, 'visibility_collection')" },
                LayoutNode { kind: "prop", receiver: "row", target: "invert_visibility_collection", text: "", icon: "ARROW_LEFTRIGHT", args: "(probe, 'invert_visibility_collection', text='', icon='ARROW_LEFTRIGHT')" },
            ],
            checks: &[("probe.type", "Eq 'VOLUME'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("row", "col.row(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_capture", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Capture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Capture'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.lightprobe.type", "In {'SPHERE', 'PLANE'}"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.lightprobe and context.lightprobe.type in {'SPHERE', 'PLANE'} and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_start", text: "Clipping Start", icon: "", args: "(probe, 'clip_start', text='Clipping Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_end", text: "End", icon: "", args: "(probe, 'clip_end', text='End', text_ctxt=i18n_contexts.id_camera)" },
                LayoutNode { kind: "prop", receiver: "col", target: "clip_start", text: "Clipping Offset", icon: "", args: "(probe, 'clip_start', text='Clipping Offset')" },
            ],
            checks: &[("probe.type", "Eq 'SPHERE'"), ("probe.type", "Eq 'PLANE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_bake", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Bake",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bake'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.lightprobe.type", "Eq 'VOLUME'"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.lightprobe and context.lightprobe.type == 'VOLUME' and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.lightprobe_cache_bake", text: "", icon: "", args: "('object.lightprobe_cache_bake')" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.lightprobe_cache_free", text: "", icon: "TRASH", args: "('object.lightprobe_cache_free', text='', icon='TRASH')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.operator('object.lightprobe_cache_bake').subset", "'ACTIVE'"), ("row.operator('object.lightprobe_cache_free', text='', icon='TRASH').subset", "'ACTIVE'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_bake_resolution", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Resolution",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_lightprobe_bake", bl_options: &[],
        attrs: &[("bl_label", "'Resolution'"), ("bl_parent_id", "'DATA_PT_lightprobe_bake'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop", "sub.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_x", text: "Resolution X", icon: "", args: "(probe, 'resolution_x', text='Resolution X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_y", text: "Y", icon: "", args: "(probe, 'resolution_y', text='Y')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_z", text: "Z", icon: "", args: "(probe, 'resolution_z', text='Z')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bake_samples", text: "", icon: "", args: "(probe, 'bake_samples')" },
                LayoutNode { kind: "prop", receiver: "col", target: "surfel_density", text: "", icon: "", args: "(probe, 'surfel_density')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_bake_capture", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Capture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_lightprobe_bake", bl_options: &[],
        attrs: &[("bl_label", "'Capture'"), ("bl_parent_id", "'DATA_PT_lightprobe_bake'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "capture_distance", text: "Distance", icon: "", args: "(probe, 'capture_distance', text='Distance')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Contributions', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "capture_world", text: "World", icon: "", args: "(probe, 'capture_world', text='World')" },
                LayoutNode { kind: "prop", receiver: "col", target: "capture_indirect", text: "Indirect Light", icon: "", args: "(probe, 'capture_indirect', text='Indirect Light')" },
                LayoutNode { kind: "prop", receiver: "col", target: "capture_emission", text: "Emission", icon: "", args: "(probe, 'capture_emission', text='Emission')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("col", "layout.column(heading='Contributions', align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_bake_offset", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Offset",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_lightprobe_bake_capture", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Offset'"), ("bl_parent_id", "'DATA_PT_lightprobe_bake_capture'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "surface_bias", text: "", icon: "", args: "(probe, 'surface_bias')" },
                LayoutNode { kind: "prop", receiver: "col", target: "escape_bias", text: "", icon: "", args: "(probe, 'escape_bias')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("probe", "context.lightprobe"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_bake_clamping", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Clamping",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_lightprobe_bake_capture", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Clamping'"), ("bl_parent_id", "'DATA_PT_lightprobe_bake_capture'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "clamp_direct", text: "Direct Light", icon: "", args: "(probe, 'clamp_direct', text='Direct Light')" },
                LayoutNode { kind: "prop", receiver: "col", target: "clamp_indirect", text: "Indirect Light", icon: "", args: "(probe, 'clamp_indirect', text='Indirect Light')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("probe", "context.lightprobe"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_parallax", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Custom Parallax",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Custom Parallax'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.lightprobe.type", "Eq 'SPHERE'"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.lightprobe and context.lightprobe.type == 'SPHERE' and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_custom_parallax", text: "", icon: "", args: "(probe, 'use_custom_parallax', text='')" },
            ],
            checks: &[], assignments: &[("probe", "context.lightprobe")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "probe.use_custom_parallax", text: "", icon: "", args: "probe.use_custom_parallax" },
                LayoutNode { kind: "prop", receiver: "col", target: "parallax_type", text: "", icon: "", args: "(probe, 'parallax_type')" },
                LayoutNode { kind: "prop", receiver: "col", target: "parallax_distance", text: "Radius", icon: "", args: "(probe, 'parallax_distance', text='Radius')" },
                LayoutNode { kind: "prop", receiver: "col", target: "parallax_distance", text: "Size", icon: "", args: "(probe, 'parallax_distance', text='Size')" },
            ],
            checks: &[("probe.parallax_type", "Eq 'ELIPSOID'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("col.active", "probe.use_custom_parallax")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_display", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Viewport Display'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "empty_display_size", text: "Arrow Size", icon: "", args: "(ob, 'empty_display_size', text='Arrow Size')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_influence", text: "", icon: "", args: "(probe, 'show_influence')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_influence", text: "", icon: "", args: "(probe, 'show_influence')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_clip", text: "", icon: "", args: "(probe, 'show_clip')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "probe.use_custom_parallax", text: "", icon: "", args: "probe.use_custom_parallax" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_parallax", text: "", icon: "", args: "(probe, 'show_parallax')" },
            ],
            checks: &[("probe.type", "Eq 'PLANE'"), ("probe.type", "In {'VOLUME', 'SPHERE'}"), ("probe.type", "Eq 'SPHERE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("ob", "context.object"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "probe.use_custom_parallax")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_display_eevee", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Viewport Display'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.prop", "row.row", "subrow.prop", "col.prop", "col.prop", "col.column", "sub.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(heading='Data')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_data_display", text: "", icon: "", args: "(probe, 'use_data_display', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "probe.use_data_display", text: "", icon: "", args: "probe.use_data_display" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "data_display_size", text: "Size", icon: "", args: "(probe, 'data_display_size', text='Size', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_clip", text: "", icon: "", args: "(probe, 'show_clip')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_influence", text: "", icon: "", args: "(probe, 'show_influence')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "probe.use_custom_parallax", text: "", icon: "", args: "probe.use_custom_parallax" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_parallax", text: "", icon: "", args: "(probe, 'show_parallax')" },
                LayoutNode { kind: "prop", receiver: "col", target: "empty_display_size", text: "Arrow Size", icon: "", args: "(ob, 'empty_display_size', text='Arrow Size')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_data_display", text: "Capture", icon: "", args: "(probe, 'use_data_display', text='Capture')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_influence", text: "", icon: "", args: "(probe, 'show_influence')" },
            ],
            checks: &[("probe.type", "In {'VOLUME', 'SPHERE'}"), ("probe.type", "Eq 'SPHERE'"), ("probe.type", "Eq 'PLANE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("ob", "context.object"), ("probe", "context.lightprobe"), ("col", "layout.column()"), ("row", "col.row(heading='Data')"), ("subrow", "row.row()"), ("subrow.active", "probe.use_data_display"), ("sub", "col.column()"), ("sub.active", "probe.use_custom_parallax")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lightprobe_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_EEVEE'}"), ("_animated_id_context_property", "'lightprobe'")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_lightprobe", "DATA_PT_lightprobe", "DATA_PT_lightprobe_eevee", "DATA_PT_lightprobe_capture", "DATA_PT_lightprobe_bake", "DATA_PT_lightprobe_bake_resolution", "DATA_PT_lightprobe_bake_capture", "DATA_PT_lightprobe_bake_clamping", "DATA_PT_lightprobe_bake_offset", "DATA_PT_lightprobe_visibility", "DATA_PT_lightprobe_parallax", "DATA_PT_lightprobe_display", "DATA_PT_lightprobe_display_eevee", "DATA_PT_lightprobe_animation"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_lightprobe, DATA_PT_lightprobe, DATA_PT_lightprobe_eevee, DATA_PT_lightprobe_capture, DATA_PT_lightprobe_bake, DATA_PT_lightprobe_bake_resolution, DATA_PT_lightprobe_bake_capture, DATA_PT_lightprobe_bake_clamping, DATA_PT_lightprobe_bake_offset, DATA_PT_lightprobe_visibility, DATA_PT_lightprobe_parallax, DATA_PT_lightprobe_display, DATA_PT_lightprobe_display_eevee, DATA_PT_lightprobe_animation)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 15); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_lightprobe_animation"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 125); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_lightprobe.py"); assert_eq!(ORIGINAL_LINES, 414); }
}
