//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/node_add_menu_shader.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/node_add_menu_shader.py";
pub const ORIGINAL_LINES: u32 = 659;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bl_ui: node_add_menu", "bpy.app.translations: contexts as i18n_contexts"];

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
        name: "NODE_MT_shader_node_input_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Input",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Input'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "layout.separator", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "self.node_operator", "object_eevee_shader_nodes_poll", "self.node_operator", "object_eevee_shader_nodes_poll", "self.node_operator_with_outputs", "object_shader_nodes_poll", "self.node_operator_with_outputs", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "self.node_operator", "object_eevee_shader_nodes_poll", "self.node_operator", "self.node_operator_with_outputs", "self.node_operator", "line_style_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator_with_outputs", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeAmbientOcclusion', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeAttribute')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBevel', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeCameraData', ['View Vector', 'View Z Depth', 'View Distance'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVertexColor', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeHairInfo', ['Is Strand', 'Intercept', 'Length', 'Thickness', 'Tangent Normal', 'Random'], poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeFresnel', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeNewGeometry', ['Position', 'Normal', 'Tangent', 'True Normal', 'Incoming', 'Parametric', 'Backfacing', 'Pointiness', 'Random Per Island'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeLayerWeight', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeLightPath', ['Is Camera Ray', 'Is Shadow Ray', 'Is Diffuse Ray', 'Is Glossy Ray', 'Is Singular Ray', 'Is Reflection Ray', 'Is Transmission Ray', 'Is Volume Scatter Ray', 'Ray Length', 'Ray Depth', 'Diffuse Depth', 'Glossy Depth', 'Transparent Depth', 'Transmission Depth', 'Portal Depth'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeLightEvaluation', poll=object_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeLightInfo', poll=object_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeObjectInfo', ['Location', 'Color', 'Alpha', 'Object Index', 'Material Index', 'Random'], poll=object_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeParticleInfo', ['Index', 'Random', 'Age', 'Lifetime', 'Location', 'Size', 'Velocity', 'Angular Velocity'], poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodePointInfo', ['Position', 'Radius', 'Random'], poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRaycast', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'GeometryNodeInputSceneTime', ['Frame', 'Seconds'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeShadowRaycast', poll=object_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTangent')" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeTexCoord', ['Generated', 'Normal', 'UV', 'Object', 'Camera', 'Window', 'Reflection'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeUVAlongStroke', poll=line_style_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeUVMap', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeVolumeInfo', ['Color', 'Density', 'Flame', 'Temperature'], poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeWireframe', poll=object_material_shader_nodes_poll(context))" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_input_constant_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Constant",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Constant'"), ("bl_translation_context", "i18n_contexts.id_nodetree"), ("menu_path", "'Input/Constant'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputBool')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputInt')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputMenu')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeValue')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputVector')" },
            ],
            checks: &[], assignments: &[("del context", ""), ("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_output_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Output",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Output'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "object_material_shader_nodes_poll", "world_shader_nodes_poll", "self.node_operator", "object_not_eevee_shader_nodes_poll", "self.node_operator", "line_style_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "world_shader_nodes_poll", "layout.separator", "self.node_operator", "self.node_operator_with_searchable_enum", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeOutputAOV', poll=object_material_shader_nodes_poll(context) or world_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeOutputLight', poll=object_not_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeOutputLineStyle', poll=line_style_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeOutputMaterial', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeOutputWorld', poll=world_shader_nodes_poll(context))" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeEnableOutput')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'GeometryNodeWarning', 'warning_type')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_shader_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Shader",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Shader'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["super().poll", "super", "line_style_shader_nodes_poll"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["super().poll(context) and (not line_style_shader_nodes_poll(context))"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "world_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "eevee_shader_nodes_poll", "self.node_operator", "object_eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "eevee_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "self.node_operator", "object_material_shader_nodes_poll", "object_light_shader_nodes_poll", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeAddShader')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMixShader')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBackground', poll=world_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfDiffuse', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeEmission')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfGlass', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfGlossy', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfHair', poll=object_material_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context)))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeHoldout', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeLightAccumulation', poll=object_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfMetallic', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfOpenPBR', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfPrincipled', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfHairPrincipled', poll=object_material_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context)))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfRayPortal', poll=object_material_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context)))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfRefraction', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfSheen', poll=object_material_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context)))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeEeveeSpecular', poll=object_eevee_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeSubsurfaceScattering', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfToon', poll=object_material_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context)))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfTranslucent', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBsdfTransparent', poll=object_material_shader_nodes_poll(context))" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVolumePrincipled')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVolumeAbsorption')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVolumeCoefficients')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVolumeScatter')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_color_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Color",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Color'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.color_mix_node", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "object_eevee_shader_nodes_poll", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBlackbody')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBrightContrast')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeValToRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeGamma')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeHueSaturation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeInvert')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeLightFalloff')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRGBCurve')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeWavelength')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeCombineColor')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeSeparateColor')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRGBToBW')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeShaderToRGB', poll=object_eevee_shader_nodes_poll(context))" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_texture_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Texture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Texture'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexBrick')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexChecker')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexEnvironment')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexGabor')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexGradient')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexIES')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexImage')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexMagic')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexNoise')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexSky')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexVoronoi')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexWave')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexWhiteNoise')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_vector_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Vector",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Vector'"), ("menu_path", "'Utilities/Vector'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "props.settings.add", "self.node_operator", "props.settings.add", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeCombineXYZ')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeGetVectorComponent')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMapRange')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix', label='Mix Vector')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeSeparateXYZ')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMapping')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeNormal')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRadialTiling')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorCurve')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeVectorMath', 'operation', defaults_callback=node_add_menu.set_vector_math_node_defaults)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorRotate')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorTransform')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("props", "self.node_operator(layout, 'ShaderNodeMapRange')"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'FLOAT_VECTOR'\""), ("props", "self.node_operator(layout, 'ShaderNodeMix', label='Mix Vector')"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'VECTOR'\"")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_math_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Math",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Math'"), ("menu_path", "'Utilities/Math'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator_with_searchable_enum", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator_with_searchable_enum", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeBooleanMath', 'operation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeClamp')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeFloatCurve')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMapRange')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeIntegerMath', 'operation', defaults_callback=node_add_menu.set_int_math_node_default_props)" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeMath', 'operation', defaults_callback=node_add_menu.set_math_node_default_props)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_text_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Text",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Text'"), ("menu_path", "'Utilities/Text'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum_socket", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeFormatString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeMatchString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeReplaceString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeReverseString')" },
                LayoutNode { kind: "node_operator_with_searchable_enum_socket", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeSetStringCase', 'Case', ['Uppercase', 'Lowercase'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeSliceString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeTrimString')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeFindInString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeStringLength')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeStringToValue')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeValueToString')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputSpecialCharacters')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_displacement_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Displacement",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Displacement'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["super().poll", "super", "line_style_shader_nodes_poll"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["super().poll(context) and (not line_style_shader_nodes_poll(context))"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBump')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeDisplacement')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeNormalMap')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorDisplacement')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_utilities_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Utilities",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Utilities'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "layout.separator", "self.node_operator", "self.repeat_zone", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "cycles_shader_nodes_poll", "layout.separator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeImplicitConversion')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeIndexSwitch')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeMenuSwitch')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeSwitch')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeScript')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_category_utilities_bundle_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Bundle",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bundle'"), ("menu_path", "'Utilities/Bundle'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeCombineBundle')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeJoinBundle')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeSeparateBundle')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_category_utilities_closure_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Closure",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Closure'"), ("menu_path", "'Utilities/Closure'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.closure_zone", "self.evaluate_closure_node", "self.draw_assets_for_catalog"],
            layout: &[],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_shader_node_all_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "''"), ("menu_path", "'Root'"), ("bl_translation_context", "i18n_contexts.operator_default")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_root_assets", "layout.separator", "self.draw_menu", "self.draw_menu"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("del context", ""), ("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "line_style_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("snode.tree_type", "Eq 'ShaderNodeTree'"), ("snode.shader_type", "Eq 'LINESTYLE'")], assignments: &[("snode", "context.space_data")],
        returns: &["snode.tree_type == 'ShaderNodeTree' and snode.shader_type == 'LINESTYLE'"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "world_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("snode.tree_type", "Eq 'ShaderNodeTree'"), ("snode.shader_type", "Eq 'WORLD'")], assignments: &[("snode", "context.space_data")],
        returns: &["snode.tree_type == 'ShaderNodeTree' and snode.shader_type == 'WORLD'"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "object_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("snode.tree_type", "Eq 'ShaderNodeTree'"), ("snode.shader_type", "Eq 'OBJECT'")], assignments: &[("snode", "context.space_data")],
        returns: &["snode.tree_type == 'ShaderNodeTree' and snode.shader_type == 'OBJECT'"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "object_material_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &["object_shader_nodes_poll"],
        layout: &[],
        checks: &[("owner", "Is None"), ("owner.type", "NotEq 'LIGHT'")], assignments: &[("owner", "context.space_data.id_from")],
        returns: &["object_shader_nodes_poll(context) and (owner is None or owner.type != 'LIGHT')"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "object_light_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &["object_shader_nodes_poll"],
        layout: &[],
        checks: &[("owner", "Is None"), ("owner.type", "Eq 'LIGHT'")], assignments: &[("owner", "context.space_data.id_from")],
        returns: &["object_shader_nodes_poll(context) and (owner is None or owner.type == 'LIGHT')"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "cycles_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("context.engine", "Eq 'CYCLES'")], assignments: &[],
        returns: &["context.engine == 'CYCLES'"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "eevee_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("context.engine", "Eq 'BLENDER_EEVEE'")], assignments: &[],
        returns: &["context.engine == 'BLENDER_EEVEE'"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "object_not_eevee_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &["object_shader_nodes_poll", "eevee_shader_nodes_poll"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["object_shader_nodes_poll(context) and (not eevee_shader_nodes_poll(context))"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "object_eevee_shader_nodes_poll", args: &["context"], decorators: &[],
        calls: &["object_shader_nodes_poll", "eevee_shader_nodes_poll"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["object_shader_nodes_poll(context) and eevee_shader_nodes_poll(context)"], control_flow: &[], nested_functions: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["*add_menus", "*swap_menus"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("add_menus", "{'NODE_MT_category_shader_input': NODE_MT_shader_node_input_base, 'NODE_MT_category_shader_input_constant': NODE_MT_shader_node_input_constant_base, 'NODE_MT_category_shader_output': NODE_MT_shader_node_output_base, 'NODE_MT_category_shader_color': NODE_MT_shader_node_color_base, 'NODE_MT_category_shader_shader': NODE_MT_shader_node_shader_base, 'NODE_MT_category_shader_texture': NODE_MT_shader_node_texture_base, 'NODE_MT_category_shader_displacement': NODE_MT_shader_node_displacement_base, 'NODE_MT_category_shader_vector': NODE_MT_shader_node_vector_base, 'NODE_MT_category_shader_math': NODE_MT_shader_node_math_base, 'NODE_MT_category_shader_text': NODE_MT_shader_node_text_base, 'NODE_MT_category_shader_utilities': NODE_MT_shader_node_utilities_base, 'NODE_MT_category_shader_utilities_bundle': NODE_MT_category_utilities_bundle_base, 'NODE_MT_category_shader_utilities_closure': NODE_MT_category_utilities_closure_base, 'NODE_MT_shader_node_add_all': NODE_MT_shader_node_all_base}"), ("add_menus", "node_add_menu.generate_menus(add_menus, template=node_add_menu.AddNodeMenu, base_dict=node_add_menu.add_base_pathing_dict)"), ("swap_menus", "{'NODE_MT_shader_node_input_swap': NODE_MT_shader_node_input_base, 'NODE_MT_shader_node_input_constant_swap': NODE_MT_shader_node_input_constant_base, 'NODE_MT_shader_node_output_swap': NODE_MT_shader_node_output_base, 'NODE_MT_shader_node_color_swap': NODE_MT_shader_node_color_base, 'NODE_MT_shader_node_shader_swap': NODE_MT_shader_node_shader_base, 'NODE_MT_shader_node_texture_swap': NODE_MT_shader_node_texture_base, 'NODE_MT_shader_node_displacement_swap': NODE_MT_shader_node_displacement_base, 'NODE_MT_shader_node_vector_swap': NODE_MT_shader_node_vector_base, 'NODE_MT_shader_node_math_swap': NODE_MT_shader_node_math_base, 'NODE_MT_shader_node_text_swap': NODE_MT_shader_node_text_base, 'NODE_MT_shader_node_utilities_swap': NODE_MT_shader_node_utilities_base, 'NODE_MT_shader_node_utilities_bundle_swap': NODE_MT_category_utilities_bundle_base, 'NODE_MT_shader_node_utilities_closure_swap': NODE_MT_category_utilities_closure_base, 'NODE_MT_shader_node_swap_all': NODE_MT_shader_node_all_base}"), ("swap_menus", "node_add_menu.generate_menus(swap_menus, template=node_add_menu.SwapNodeMenu, base_dict=node_add_menu.swap_base_pathing_dict)"), ("classes", "(*add_menus, *swap_menus)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 14); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 9); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "NODE_MT_shader_node_input_base"); assert!(class_by_name("NODE_MT_shader_node_input_base").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "NODE_MT_shader_node_all_base"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 151); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/node_add_menu_shader.py"); assert_eq!(ORIGINAL_LINES, 659); }
}
