//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_curve.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_curve.py";
pub const ORIGINAL_LINES: u32 = 465;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin", "bpy.types: Curve, SurfaceCurve, TextCurve"];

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
        name: "CurveButtonsPanel", bases: &[], decorators: &[],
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
            checks: &[("context.curve", "IsNot None")], assignments: &[],
            returns: &["context.curve is not None"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CurveButtonsPanelCurve", bases: &["CurveButtonsPanel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "Is Curve")], assignments: &[],
            returns: &["type(context.curve) is Curve"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CurveButtonsPanelSurface", bases: &["CurveButtonsPanel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "Is SurfaceCurve")], assignments: &[],
            returns: &["type(context.curve) is SurfaceCurve"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CurveButtonsPanelText", bases: &["CurveButtonsPanel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "Is TextCurve")], assignments: &[],
            returns: &["type(context.curve) is TextCurve"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CurveButtonsPanelActive", bases: &["CurveButtonsPanel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Same as above but for curves only")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(curve)", "IsNot TextCurve")], assignments: &[("curve", "context.curve")],
            returns: &["curve and type(curve) is not TextCurve and curve.splines.active"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_curve", bases: &["CurveButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(obj, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("obj", "context.object"), ("curve", "context.curve"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_shape_curve", bases: &["CurveButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Shape",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Shape'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["type", "type", "type", "layout.row", "row.prop", "layout.column", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.separator", "col.prop", "col.prop", "col.prop", "layout.column", "col.separator", "col.column", "sub.prop", "sub.prop", "sub.column", "sub_rule.prop", "layout.column", "col.separator", "col.column", "sub.prop", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "dimensions", text: "", icon: "", args: "(curve, 'dimensions', expand=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_u", text: "Resolution Preview U", icon: "", args: "(curve, 'resolution_u', text='Resolution Preview U')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "resolution_v", text: "V", icon: "", args: "(curve, 'resolution_v', text='V')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "render_resolution_u", text: "Render U", icon: "", args: "(curve, 'render_resolution_u', text='Render U')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "render_resolution_v", text: "V", icon: "", args: "(curve, 'render_resolution_v', text='V')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "twist_mode", text: "", icon: "", args: "(curve, 'twist_mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "twist_smooth", text: "Smooth", icon: "", args: "(curve, 'twist_smooth', text='Smooth')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fast_edit", text: "Fast Editing", icon: "", args: "(curve, 'use_fast_edit', text='Fast Editing')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "curve.dimensions == '2D' or (curve.bevel_mode != 'OBJECT' and curve.dimensions == '3D')", text: "", icon: "", args: "curve.dimensions == '2D' or (curve.bevel_mode != 'OBJECT' and curve.dimensions == '3D')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "fill_mode", text: "", icon: "", args: "(curve, 'fill_mode')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "fill_solver", text: "", icon: "", args: "(curve, 'fill_solver')" },
                LayoutNode { kind: "column", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub_rule", target: "curve.fill_solver == 'CDT'", text: "", icon: "", args: "curve.fill_solver == 'CDT'" },
                LayoutNode { kind: "prop", receiver: "sub_rule", target: "fill_rule", text: "", icon: "", args: "(curve, 'fill_rule')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(heading='Curve Deform', align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_radius", text: "", icon: "", args: "(curve, 'use_radius')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_stretch", text: "", icon: "", args: "(curve, 'use_stretch')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_deform_bounds", text: "", icon: "", args: "(curve, 'use_deform_bounds')" },
            ],
            checks: &[("type(curve)", "Is SurfaceCurve"), ("type(curve)", "Is Curve"), ("type(curve)", "Is TextCurve"), ("curve.dimensions", "Eq '2D'"), ("curve.bevel_mode", "NotEq 'OBJECT'"), ("curve.dimensions", "Eq '3D'"), ("curve.fill_solver", "Eq 'CDT'")], assignments: &[("layout", "self.layout"), ("curve", "context.curve"), ("is_surf", "type(curve) is SurfaceCurve"), ("is_curve", "type(curve) is Curve"), ("is_text", "type(curve) is TextCurve"), ("row", "layout.row()"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "curve.dimensions == '2D' or (curve.bevel_mode != 'OBJECT' and curve.dimensions == '3D')"), ("sub_rule", "sub.column()"), ("sub_rule.active", "curve.fill_solver == 'CDT'"), ("col", "layout.column()"), ("sub", "col.column(heading='Curve Deform', align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_curve_texture_space", bases: &["CurveButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Texture Space",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Texture Space'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_auto_texspace", text: "", icon: "", args: "(curve, 'use_auto_texspace')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "texspace_location", text: "", icon: "", args: "(curve, 'texspace_location')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texspace_size", text: "", icon: "", args: "(curve, 'texspace_size')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "curve.match_texture_space", text: "", icon: "", args: "('curve.match_texture_space')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("curve", "context.curve"), ("col", "layout.column()"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_geometry_curve", bases: &["CurveButtonsPanelCurve", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Geometry",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Geometry'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "In {Curve, TextCurve}")], assignments: &[],
            returns: &["type(context.curve) in {Curve, TextCurve}"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column", "sub.prop", "col.prop", "col.prop", "type", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset", text: "", icon: "", args: "(curve, 'offset')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "curve.bevel_mode != 'OBJECT'", text: "", icon: "", args: "curve.bevel_mode != 'OBJECT'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "extrude", text: "", icon: "", args: "(curve, 'extrude')" },
                LayoutNode { kind: "prop", receiver: "col", target: "taper_object", text: "", icon: "", args: "(curve, 'taper_object')" },
                LayoutNode { kind: "prop", receiver: "col", target: "taper_radius_mode", text: "", icon: "", args: "(curve, 'taper_radius_mode')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "curve.taper_object is not None", text: "", icon: "", args: "curve.taper_object is not None" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_map_taper", text: "", icon: "", args: "(curve, 'use_map_taper')" },
            ],
            checks: &[("curve.bevel_mode", "NotEq 'OBJECT'"), ("type(curve)", "IsNot TextCurve"), ("curve.taper_object", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("curve", "context.curve"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "curve.bevel_mode != 'OBJECT'"), ("sub", "col.column()"), ("sub.active", "curve.taper_object is not None")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_geometry_curve_bevel", bases: &["CurveButtonsPanelCurve", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Bevel",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_geometry_curve", bl_options: &[],
        attrs: &[("bl_label", "'Bevel'"), ("bl_parent_id", "'DATA_PT_geometry_curve'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "In {Curve, TextCurve}")], assignments: &[],
            returns: &["type(context.curve) in {Curve, TextCurve}"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.template_curveprofile"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "bevel_mode", text: "", icon: "", args: "(curve, 'bevel_mode', expand=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "bevel_object", text: "Object", icon: "", args: "(curve, 'bevel_object', text='Object')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bevel_depth", text: "Depth", icon: "", args: "(curve, 'bevel_depth', text='Depth')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bevel_resolution", text: "Resolution", icon: "", args: "(curve, 'bevel_resolution', text='Resolution')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill_caps", text: "", icon: "", args: "(curve, 'use_fill_caps')" },
                LayoutNode { kind: "template_curveprofile", receiver: "col", target: "", text: "", icon: "", args: "(curve, 'bevel_profile')" },
            ],
            checks: &[("curve.bevel_mode", "Eq 'OBJECT'"), ("curve.bevel_mode", "Eq 'PROFILE'")], assignments: &[("layout", "self.layout"), ("curve", "context.curve"), ("layout.use_property_split", "True"), ("col", "layout.column()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_curve_animation", bases: &["CurveButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector", "layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "curve.bl_rna.name", icon: "", args: "(text=curve.bl_rna.name)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Shape Keys", icon: "", args: "(text='Shape Keys')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("curve", "context.curve"), ("col", "layout.column(align=True)"), ("shape_keys", "curve.shape_keys"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_geometry_curve_start_end", bases: &["CurveButtonsPanelCurve", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Start & End Mapping",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_geometry_curve", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Start & End Mapping'"), ("bl_parent_id", "'DATA_PT_geometry_curve'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["type"],
            layout: &[],
            checks: &[("type(context.curve)", "Is Curve")], assignments: &[],
            returns: &["type(context.curve) is Curve"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "(curve.bevel_depth > 0.0 or curve.extrude > 0.0) or (curve.bevel_mode == 'OBJECT' and curve.bevel_object is not None)", text: "", icon: "", args: "(curve.bevel_depth > 0.0 or curve.extrude > 0.0) or (curve.bevel_mode == 'OBJECT' and curve.bevel_object is not None)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "bevel_factor_start", text: "Factor Start", icon: "", args: "(curve, 'bevel_factor_start', text='Factor Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "bevel_factor_end", text: "End", icon: "", args: "(curve, 'bevel_factor_end', text='End')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "bevel_factor_mapping_start", text: "Mapping Start", icon: "", args: "(curve, 'bevel_factor_mapping_start', text='Mapping Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "bevel_factor_mapping_end", text: "End", icon: "", args: "(curve, 'bevel_factor_mapping_end', text='End')" },
            ],
            checks: &[("curve.bevel_depth", "Gt 0.0"), ("curve.extrude", "Gt 0.0"), ("curve.bevel_mode", "Eq 'OBJECT'"), ("curve.bevel_object", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("curve", "context.curve"), ("col", "layout.column()"), ("col.active", "(curve.bevel_depth > 0.0 or curve.extrude > 0.0) or (curve.bevel_mode == 'OBJECT' and curve.bevel_object is not None)"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_pathanim", bases: &["CurveButtonsPanelCurve", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Path Animation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Path Animation'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_path", text: "", icon: "", args: "(curve, 'use_path', text='')" },
            ],
            checks: &[], assignments: &[("curve", "context.curve")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "curve.use_path", text: "", icon: "", args: "curve.use_path" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "path_duration", text: "Frames", icon: "", args: "(curve, 'path_duration', text='Frames')" },
                LayoutNode { kind: "prop", receiver: "col", target: "eval_time", text: "", icon: "", args: "(curve, 'eval_time')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_path_clamp", text: "", icon: "", args: "(curve, 'use_path_clamp')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_path_follow", text: "", icon: "", args: "(curve, 'use_path_follow')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("curve", "context.curve"), ("layout.active", "curve.use_path"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_font", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Font",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Font'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.split", "row.label", "row.template_ID", "layout.split", "row.label", "row.template_ID", "layout.split", "row.label", "row.template_ID", "layout.split", "row.label", "row.template_ID", "layout.separator", "layout.row", "row.prop", "row.prop", "row.prop", "row.prop", "layout.row", "row.operator", "row.operator", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.25)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Regular", icon: "", args: "(text='Regular')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "", text: "", icon: "", args: "(text, 'font', open='font.open', unlink='font.unlink')" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.25)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Bold", icon: "", args: "(text='Bold')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "", text: "", icon: "", args: "(text, 'font_bold', open='font.open', unlink='font.unlink')" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.25)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Italic", icon: "", args: "(text='Italic')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "", text: "", icon: "", args: "(text, 'font_italic', open='font.open', unlink='font.unlink')" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.25)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Bold & Italic", icon: "", args: "(text='Bold & Italic')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "", text: "", icon: "", args: "(text, 'font_bold_italic', open='font.open', unlink='font.unlink')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_bold", text: "", icon: "", args: "(char, 'use_bold', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_italic", text: "", icon: "", args: "(char, 'use_italic', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_underline", text: "", icon: "", args: "(char, 'use_underline', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_small_caps", text: "", icon: "", args: "(char, 'use_small_caps', toggle=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "font.style_toggle", text: "Bold", icon: "BOLD", args: "('font.style_toggle', text='Bold', icon='BOLD', depress=text.is_select_bold)" },
                LayoutNode { kind: "operator", receiver: "row", target: "font.style_toggle", text: "Italic", icon: "ITALIC", args: "('font.style_toggle', text='Italic', icon='ITALIC', depress=text.is_select_italic)" },
                LayoutNode { kind: "operator", receiver: "row", target: "font.style_toggle", text: "Underline", icon: "UNDERLINE", args: "('font.style_toggle', text='Underline', icon='UNDERLINE', depress=text.is_select_underline)" },
                LayoutNode { kind: "operator", receiver: "row", target: "font.style_toggle", text: "Small Caps", icon: "SMALL_CAPS", args: "('font.style_toggle', text='Small Caps', icon='SMALL_CAPS', depress=text.is_select_smallcaps)" },
            ],
            checks: &[("mode", "Eq 'EDIT_TEXT'")], assignments: &[("layout", "self.layout"), ("text", "context.curve"), ("char", "text.edit_format"), ("mode", "context.mode"), ("row", "layout.split(factor=0.25)"), ("row", "layout.split(factor=0.25)"), ("row", "layout.split(factor=0.25)"), ("row", "layout.split(factor=0.25)"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("row.operator('font.style_toggle', text='Bold', icon='BOLD', depress=text.is_select_bold).style", "'BOLD'"), ("row.operator('font.style_toggle', text='Italic', icon='ITALIC', depress=text.is_select_italic).style", "'ITALIC'"), ("row.operator('font.style_toggle', text='Underline', icon='UNDERLINE', depress=text.is_select_underline).style", "'UNDERLINE'"), ("row.operator('font.style_toggle', text='Small Caps', icon='SMALL_CAPS', depress=text.is_select_smallcaps).style", "'SMALL_CAPS'")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_font_transform", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_font", bl_options: &[],
        attrs: &[("bl_label", "'Transform'"), ("bl_parent_id", "'DATA_PT_font'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.separator", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop", "col.separator", "col.column", "sub.prop", "sub.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "size", text: "Size", icon: "", args: "(text, 'size', text='Size')" },
                LayoutNode { kind: "prop", receiver: "col", target: "shear", text: "", icon: "", args: "(text, 'shear')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "family", text: "", icon: "", args: "(text, 'family')" },
                LayoutNode { kind: "prop", receiver: "col", target: "follow_curve", text: "", icon: "", args: "(text, 'follow_curve')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "underline_position", text: "Underline Position", icon: "", args: "(text, 'underline_position', text='Underline Position')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "underline_height", text: "Underline Thickness", icon: "", args: "(text, 'underline_height', text='Underline Thickness')" },
                LayoutNode { kind: "prop", receiver: "col", target: "small_caps_scale", text: "Small Caps Scale", icon: "", args: "(text, 'small_caps_scale', text='Small Caps Scale')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("text", "context.curve"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_paragraph", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Paragraph",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Paragraph'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_paragraph_alignment", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Alignment",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_paragraph", bl_options: &[],
        attrs: &[("bl_parent_id", "'DATA_PT_paragraph'"), ("bl_label", "'Alignment'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "align_x", text: "Horizontal", icon: "", args: "(text, 'align_x', text='Horizontal')" },
                LayoutNode { kind: "prop", receiver: "col", target: "align_y", text: "Vertical", icon: "", args: "(text, 'align_y', text='Vertical')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("text", "context.curve"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_paragraph_spacing", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Spacing",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_paragraph", bl_options: &[],
        attrs: &[("bl_parent_id", "'DATA_PT_paragraph'"), ("bl_label", "'Spacing'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "space_character", text: "Character Spacing", icon: "", args: "(text, 'space_character', text='Character Spacing')" },
                LayoutNode { kind: "prop", receiver: "col", target: "space_word", text: "Word Spacing", icon: "", args: "(text, 'space_word', text='Word Spacing')" },
                LayoutNode { kind: "prop", receiver: "col", target: "space_line", text: "Line Spacing", icon: "", args: "(text, 'space_line', text='Line Spacing')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset_x", text: "Offset X", icon: "", args: "(text, 'offset_x', text='Offset X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset_y", text: "Y", icon: "", args: "(text, 'offset_y', text='Y')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("text", "context.curve"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_text_boxes", bases: &["CurveButtonsPanelText", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Text Boxes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Text Boxes'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.prop", "enumerate", "layout.box", "boxy.row", "row.column", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "sub.prop", "row.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "font.textbox_add", text: "", icon: "ADD", args: "('font.textbox_add', icon='ADD')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "overflow", text: "Overflow", icon: "", args: "(text, 'overflow', text='Overflow')" },
                LayoutNode { kind: "box", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "boxy", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "width", text: "Size X", icon: "", args: "(box, 'width', text='Size X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "height", text: "Y", icon: "", args: "(box, 'height', text='Y')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "x", text: "Offset X", icon: "", args: "(box, 'x', text='Offset X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "y", text: "Y", icon: "", args: "(box, 'y', text='Y')" },
                LayoutNode { kind: "operator", receiver: "row", target: "font.textbox_remove", text: "", icon: "X", args: "('font.textbox_remove', text='', icon='X', emboss=False)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("text", "context.curve"), ("for (i, box)", "enumerate(text.text_boxes)"), ("boxy", "layout.box()"), ("row", "boxy.row()"), ("col", "row.column()"), ("col.use_property_split", "True"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("row.operator('font.textbox_remove', text='', icon='X', emboss=False).index", "i")],
            returns: &[], control_flow: &["for"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_custom_props_curve", bases: &["CurveButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "'object.data'"), ("_property_type", "bpy.types.Curve")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_curve", "DATA_PT_shape_curve", "DATA_PT_curve_texture_space", "DATA_PT_geometry_curve", "DATA_PT_geometry_curve_bevel", "DATA_PT_geometry_curve_start_end", "DATA_PT_pathanim", "DATA_PT_font", "DATA_PT_font_transform", "DATA_PT_paragraph", "DATA_PT_paragraph_alignment", "DATA_PT_paragraph_spacing", "DATA_PT_text_boxes", "DATA_PT_curve_animation", "DATA_PT_custom_props_curve"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_curve, DATA_PT_shape_curve, DATA_PT_curve_texture_space, DATA_PT_geometry_curve, DATA_PT_geometry_curve_bevel, DATA_PT_geometry_curve_start_end, DATA_PT_pathanim, DATA_PT_font, DATA_PT_font_transform, DATA_PT_paragraph, DATA_PT_paragraph_alignment, DATA_PT_paragraph_spacing, DATA_PT_text_boxes, DATA_PT_curve_animation, DATA_PT_custom_props_curve)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 20); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CurveButtonsPanel"); assert!(class_by_name("CurveButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_curve"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 143); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_curve.py"); assert_eq!(ORIGINAL_LINES, 465); }
}
