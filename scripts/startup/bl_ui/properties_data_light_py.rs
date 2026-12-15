//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_light.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_light.py";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.app.translations: contexts as i18n_contexts", "bpy.types: Panel", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
            returns: &["context.light and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_light", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("light", "context.light"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_preview", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Preview",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Preview'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.template_preview"],
            layout: &[
                LayoutNode { kind: "template_preview", receiver: "self.layout", target: "", text: "", icon: "", args: "(context.light)" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_light", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Light",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Light'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row().prop", "layout.row", "layout.row().prop", "layout.row"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "type", text: "", icon: "", args: "(light, 'type', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "type", text: "", icon: "", args: "(light, 'type')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("self.bl_space_type", "Eq 'PROPERTIES'")], assignments: &[("layout", "self.layout"), ("light", "context.light"), ("layout.use_property_split", "True"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_EEVEE_light", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Light",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Light'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row().prop", "layout.row", "layout.row().prop", "layout.row", "layout.column", "col.column", "heading.column(align=True).row", "heading.column", "row.prop", "row.split", "sub.prop", "sub.prop", "row.row", "sub.prop", "row.prop_decorator", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "type", text: "", icon: "", args: "(light, 'type', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "type", text: "", icon: "", args: "(light, 'type')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True, heading='Temperature')" },
                LayoutNode { kind: "row", receiver: "heading.column(align=True)", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "column", receiver: "heading", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_temperature", text: "", icon: "", args: "(light, 'use_temperature', text='')" },
                LayoutNode { kind: "split", receiver: "row", target: "", text: "", icon: "", args: "(factor=0.7, align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "light.use_temperature", text: "", icon: "", args: "light.use_temperature" },
                LayoutNode { kind: "prop", receiver: "sub", target: "temperature", text: "", icon: "", args: "(light, 'temperature', text='')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "temperature_color", text: "", icon: "", args: "(light, 'temperature_color', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "light.use_temperature", text: "", icon: "", args: "light.use_temperature" },
                LayoutNode { kind: "prop", receiver: "sub", target: "temperature", text: "", icon: "", args: "(light, 'temperature', text='')" },
                LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(light, 'temperature')" },
                LayoutNode { kind: "prop", receiver: "col", target: "color", text: "Tint", icon: "", args: "(light, 'color', text='Tint')" },
                LayoutNode { kind: "prop", receiver: "col", target: "color", text: "Color", icon: "", args: "(light, 'color', text='Color')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "energy", text: "", icon: "", args: "(light, 'energy')" },
                LayoutNode { kind: "prop", receiver: "col", target: "exposure", text: "", icon: "", args: "(light, 'exposure')" },
                LayoutNode { kind: "prop", receiver: "col", target: "normalize", text: "", icon: "", args: "(light, 'normalize')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "shadow_soft_size", text: "Radius", icon: "", args: "(light, 'shadow_soft_size', text='Radius')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_soft_falloff", text: "", icon: "", args: "(light, 'use_soft_falloff')" },
                LayoutNode { kind: "prop", receiver: "col", target: "angle", text: "", icon: "", args: "(light, 'angle')" },
                LayoutNode { kind: "prop", receiver: "col", target: "shape", text: "", icon: "", args: "(light, 'shape')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size", text: "", icon: "", args: "(light, 'size')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size", text: "Size X", icon: "", args: "(light, 'size', text='Size X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "size_y", text: "Y", icon: "", args: "(light, 'size_y', text='Y')" },
            ],
            checks: &[("self.bl_space_type", "Eq 'PROPERTIES'"), ("light.type", "In {'POINT', 'SPOT'}"), ("light.type", "Eq 'SUN'"), ("light.type", "Eq 'AREA'"), ("light.shape", "In {'SQUARE', 'DISK'}"), ("light.shape", "In {'RECTANGLE', 'ELLIPSE'}")], assignments: &[("layout", "self.layout"), ("light", "context.light"), ("layout.use_property_split", "True"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("heading", "col.column(align=True, heading='Temperature')"), ("row", "heading.column(align=True).row(align=True)"), ("row.use_property_decorate", "False"), ("sub", "row.split(factor=0.7, align=True)"), ("sub.active", "light.use_temperature"), ("sub", "row.row()"), ("sub.active", "light.use_temperature"), ("col", "layout.column()"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_EEVEE_light_distance", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Custom Distance",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_EEVEE_light", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Custom Distance'"), ("bl_parent_id", "'DATA_PT_EEVEE_light'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("light.type", "NotEq 'SUN'"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("light", "context.light"), ("engine", "context.engine")],
            returns: &["(light and light.type != 'SUN') and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "use_custom_distance", text: "", icon: "", args: "(light, 'use_custom_distance', text='')" },
            ],
            checks: &[], assignments: &[("light", "context.light"), ("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "layout", target: "light.use_custom_distance", text: "", icon: "", args: "light.use_custom_distance" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "cutoff_distance", text: "Distance", icon: "", args: "(light, 'cutoff_distance', text='Distance')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("light", "context.light"), ("layout.active", "light.use_custom_distance"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_EEVEE_light_shadow", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Shadow",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_EEVEE_light", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Shadow'"), ("bl_parent_id", "'DATA_PT_EEVEE_light'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_shadow", text: "", icon: "", args: "(light, 'use_shadow', text='')" },
            ],
            checks: &[], assignments: &[("light", "context.light")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "layout.column", "col.prop", "col.column", "sub.row", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "context.scene.eevee.use_shadows and light.use_shadow", text: "", icon: "", args: "context.scene.eevee.use_shadows and light.use_shadow" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Jitter')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_shadow_jitter", text: "", icon: "", args: "(light, 'use_shadow_jitter', text='')" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "light.use_shadow_jitter", text: "", icon: "", args: "light.use_shadow_jitter" },
                LayoutNode { kind: "prop", receiver: "sub", target: "shadow_jitter_overblur", text: "Overblur", icon: "", args: "(light, 'shadow_jitter_overblur', text='Overblur')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "shadow_filter_radius", text: "Filter", icon: "", args: "(light, 'shadow_filter_radius', text='Filter')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "shadow_maximum_resolution", text: "Resolution Limit", icon: "", args: "(light, 'shadow_maximum_resolution', text='Resolution Limit')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_absolute_resolution", text: "", icon: "DRIVER_DISTANCE", args: "(light, 'use_absolute_resolution', text='', icon='DRIVER_DISTANCE')" },
            ],
            checks: &[("light.type", "NotEq 'SUN'")], assignments: &[("layout", "self.layout"), ("light", "context.light"), ("layout.use_property_split", "True"), ("layout.active", "context.scene.eevee.use_shadows and light.use_shadow"), ("col", "layout.column(align=False, heading='Jitter')"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "light.use_shadow_jitter"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("row", "sub.row(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_EEVEE_light_influence", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Influence",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_EEVEE_light", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Influence'"), ("bl_parent_id", "'DATA_PT_EEVEE_light'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "col.column", "sub.prop", "col.column", "sub.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ob is None or ob.visible_diffuse", text: "", icon: "", args: "ob is None or ob.visible_diffuse" },
                LayoutNode { kind: "prop", receiver: "sub", target: "diffuse_factor", text: "Diffuse", icon: "", args: "(light, 'diffuse_factor', text='Diffuse')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ob is None or ob.visible_glossy", text: "", icon: "", args: "ob is None or ob.visible_glossy" },
                LayoutNode { kind: "prop", receiver: "sub", target: "specular_factor", text: "Glossy", icon: "", args: "(light, 'specular_factor', text='Glossy')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ob is None or ob.visible_transmission", text: "", icon: "", args: "ob is None or ob.visible_transmission" },
                LayoutNode { kind: "prop", receiver: "sub", target: "transmission_factor", text: "Transmission", icon: "", args: "(light, 'transmission_factor', text='Transmission')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ob is None or ob.visible_volume_scatter", text: "", icon: "", args: "ob is None or ob.visible_volume_scatter" },
                LayoutNode { kind: "prop", receiver: "sub", target: "volume_factor", text: "Volume Scatter", icon: "", args: "(light, 'volume_factor', text='Volume Scatter', text_ctxt=i18n_contexts.id_id)" },
            ],
            checks: &[("ob", "Is None"), ("ob", "Is None"), ("ob", "Is None"), ("ob", "Is None")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("light", "context.light"), ("layout.use_property_split", "True"), ("col", "layout.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.active", "ob is None or ob.visible_diffuse"), ("sub", "col.column(align=True)"), ("sub.active", "ob is None or ob.visible_glossy"), ("sub", "col.column(align=True)"), ("sub.active", "ob is None or ob.visible_transmission"), ("sub", "col.column(align=True)"), ("sub.active", "ob is None or ob.visible_volume_scatter")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_spot", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Beam Shape",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_EEVEE_light", bl_options: &[],
        attrs: &[("bl_label", "'Beam Shape'"), ("bl_parent_id", "'DATA_PT_EEVEE_light'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("light.type", "Eq 'SPOT'"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("light", "context.light"), ("engine", "context.engine")],
            returns: &["(light and light.type == 'SPOT') and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "spot_size", text: "Angle", icon: "", args: "(light, 'spot_size', text='Angle')" },
                LayoutNode { kind: "prop", receiver: "col", target: "spot_blend", text: "Blend", icon: "", args: "(light, 'spot_blend', text='Blend', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_cone", text: "", icon: "", args: "(light, 'show_cone')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("light", "context.light"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_light_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector", "layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Light", icon: "", args: "(text='Light')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Shader Node Tree", icon: "", args: "(text='Shader Node Tree')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("light", "context.light"), ("col", "layout.column(align=True)"), ("node_tree", "light.node_tree"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_custom_props_light", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Light")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_light", "DATA_PT_preview", "DATA_PT_light", "DATA_PT_EEVEE_light", "DATA_PT_spot", "DATA_PT_EEVEE_light_shadow", "DATA_PT_EEVEE_light_influence", "DATA_PT_EEVEE_light_distance", "DATA_PT_light_animation", "DATA_PT_custom_props_light"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_light, DATA_PT_preview, DATA_PT_light, DATA_PT_EEVEE_light, DATA_PT_spot, DATA_PT_EEVEE_light_shadow, DATA_PT_EEVEE_light_influence, DATA_PT_EEVEE_light_distance, DATA_PT_light_animation, DATA_PT_custom_props_light)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 11); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_light"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 91); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_light.py"); assert_eq!(ORIGINAL_LINES, 315); }
}
