//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/node_add_menu_compositor.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/node_add_menu_compositor.py";
pub const ORIGINAL_LINES: u32 = 607;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bl_ui: node_add_menu", "bpy.app.translations: pgettext_n as n_, contexts as i18n_contexts", "bpy.utils: register_class"];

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
        name: "NODE_MT_compositor_node_input_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Input", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Input'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.draw_menu", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBlankImage')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBokehImage')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeGroupInput')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeImage')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeImageCoordinates')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeImageInfo')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeImportText')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeMask')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeMovieClip')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeSequencerStripInfo')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeStringToImage')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("context.space_data.node_tree_sub_type", "Eq 'SEQUENCER'")], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_input_constant_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Constant", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Constant'"), ("bl_translation_context", "i18n_contexts.id_nodetree"), ("menu_path", "'Input/Constant'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputBool')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeInputFont')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputInt')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputIntVector')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputMenu')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeNormal')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeInputObject')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputString')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeValue')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInputVector')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_input_scene_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Scene", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Scene'"), ("menu_path", "'Input/Scene'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_outputs", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeInputActiveCamera')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeBoneInfo')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeCameraInfo')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeIsViewport')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeObjectInfo')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeRLayers')" },
                LayoutNode { kind: "node_operator_with_outputs", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'CompositorNodeSceneTime', ['Frame', 'Seconds'])" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeTime')" },
            ],
            checks: &[("context.space_data.node_tree_sub_type", "Eq 'SCENE'")], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_output_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Output", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Output'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum", "layout.separator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeEnableOutput')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeGroupOutput')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeViewer')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'GeometryNodeWarning', 'warning_type')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeOutputFile')" },
            ],
            checks: &[("context.space_data.node_tree_sub_type", "Eq 'SCENE'")], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_color_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Color", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Color'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.color_mix_node", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodePremulKey')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeAlphaOver')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeSetAlpha')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCombineColor')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeSeparateColor')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeZcombine')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeBlackbody')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeValToRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeConvertColorSpace')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeConvertToDisplay')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeInvert')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeRGBToBW')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_color_adjust_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Adjust", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Adjust'"), ("menu_path", "'Color/Adjust'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBrightContrast')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeColorBalance')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeColorCorrection')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeExposure')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeGamma')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeHueCorrect')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeHueSat')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCurveRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeTonemap')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_color_mix_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Mix", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Mix'"), ("menu_path", "'Color/Mix'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_assets_for_catalog"],
            layout: &[],
            checks: &[], assignments: &[("del", "context"), ("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_filter_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Filter", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Filter'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator_with_searchable_enum_socket", "self.node_operator_with_searchable_enum_socket", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeAntiAliasing')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeConvolve')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDenoise')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDespeckle')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDilateErode')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeInpaint')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeMaskToSDF')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator_with_searchable_enum_socket", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'CompositorNodeFilter', 'Type', ['Soften', 'Box Sharpen', 'Diamond Sharpen', 'Laplace', 'Sobel', 'Prewitt', 'Kirsch', 'Shadow'])" },
                LayoutNode { kind: "node_operator_with_searchable_enum_socket", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'CompositorNodeGlare', 'Type', ['Ghosts', 'Streaks', 'Fog Glow', 'Simple Star', 'Sun Beams', 'Kernel'])" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_filter_blur_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Blur", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Blur'"), ("menu_path", "'Filter/Blur'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBilateralblur')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBlur')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBokehBlur')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDefocus')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDBlur')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeVecBlur')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_keying_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Keying", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Keying'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeChannelMatte')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeChromaMatte')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeColorMatte')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeColorSpill')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDiffMatte')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDistanceMatte')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeKeying')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeKeyingScreen')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeLumaMatte')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_mask_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Mask", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Mask'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCryptomatteV2')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCryptomatte')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeBoxMask')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeEllipseMask')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDoubleEdgeMask')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeIDMask')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_tracking_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Tracking", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Tracking'"), ("bl_translation_context", "i18n_contexts.id_movieclip")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodePlaneTrackDeform')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeStabilize')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeTrackPos')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_transform_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Transform", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Transform'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeRotate')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeScale')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeTransform')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeTranslate')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCornerPin')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeCrop')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeDisplace')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeFlip')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeMapUV')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeLensdist')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeMovieDistortion')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_texture_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Texture", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Texture'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexBrick')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexChecker')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexGabor')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexGradient')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexMagic')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexNoise')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexVoronoi')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexWave')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeTexWhiteNoise')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_utilities_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Utilities", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Utilities'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.repeat_zone", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeImplicitConversion')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeLevels')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeNormalize')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRandomValue')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeIndexSwitch')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeMenuSwitch')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GeometryNodeSwitch')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeSplit')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeSwitchView', label='Switch Stereo View')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeRelativeToPixel')" },
            ],
            checks: &[], assignments: &[("del", "context"), ("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_vector_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Vector", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Vector'"), ("menu_path", "'Utilities/Vector'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "props.settings.add", "self.node_operator", "props.settings.add", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeCombineXYZ')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeGetVectorComponent')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMapRange')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix', label='Mix Vector')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeSeparateXYZ')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeRadialTiling')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorCurve')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeVectorMath', 'operation', defaults_callback=node_add_menu.set_vector_math_node_defaults)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeVectorRotate')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("props", "self.node_operator(layout, 'ShaderNodeMapRange')"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'FLOAT_VECTOR'\""), ("props", "self.node_operator(layout, 'ShaderNodeMix', label='Mix Vector')"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'VECTOR'\"")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_math_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Math", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Math'"), ("menu_path", "'Utilities/Math'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator_with_searchable_enum", "self.node_operator_with_searchable_enum", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator", "self.node_operator_with_searchable_enum", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeBitMath', 'operation')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeBooleanMath', 'operation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeClamp')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeCompare')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeFloatCurve')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeFloatToInt', 'rounding_mode')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeHashValue')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'FunctionNodeIntegerMath', 'operation', defaults_callback=node_add_menu.set_int_math_node_default_props)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMapRange')" },
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'ShaderNodeMath', 'operation', defaults_callback=node_add_menu.set_math_node_default_props)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_text_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Text", bl_description: "",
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
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_utilities_bundle_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Bundle", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bundle'"), ("menu_path", "'Utilities/Bundle'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator", "layout.separator", "self.typed_bundle", "n_", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeCombineBundle')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeSeparateBundle')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeGetBundleItem')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeStoreBundleItem')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_utilities_closure_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Closure", bl_description: "",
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
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_utilities_matrix_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Matrix", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Matrix'"), ("menu_path", "'Utilities/Matrix'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeCombineMatrix')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeCombineTransform')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeMatrixDeterminant', label='Determinant')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInvertMatrix')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeMatrixSVD')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeMatrixMultiply')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeProjectPoint')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeSeparateMatrix')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeSeparateTransform')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeTransformDirection')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeTransformPoint')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeTransposeMatrix')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_rotation_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Rotation", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Rotation'"), ("menu_path", "'Utilities/Rotation'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "props.settings.add", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeAlignRotationToVector')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeAxesToRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeAxisAngleToRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeEulerToRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeInvertRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix', label='Mix Rotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeQuaternionToRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRotateRotation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRotateVector')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRotationToAxisAngle')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRotationToEuler')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FunctionNodeRotationToQuaternion')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("props", "self.node_operator(layout, 'ShaderNodeMix', label='Mix Rotation')"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'ROTATION'\"")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_creative_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Creative", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Creative'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodeKuwahara')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodePixelate')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CompositorNodePosterize')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_compositor_node_all_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "''"), ("menu_path", "'Root'"), ("bl_translation_context", "i18n_contexts.operator_default")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_root_assets", "layout.separator", "self.draw_menu", "self.draw_menu"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("del", "context"), ("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["*add_menus", "*swap_menus"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("add_menus", "{'NODE_MT_category_compositor_input': NODE_MT_compositor_node_input_base, 'NODE_MT_category_compositor_input_constant': NODE_MT_compositor_node_input_constant_base, 'NODE_MT_category_compositor_input_scene': NODE_MT_compositor_node_input_scene_base, 'NODE_MT_category_compositor_output': NODE_MT_compositor_node_output_base, 'NODE_MT_category_compositor_color': NODE_MT_compositor_node_color_base, 'NODE_MT_category_compositor_color_adjust': NODE_MT_compositor_node_color_adjust_base, 'NODE_MT_category_compositor_filter': NODE_MT_compositor_node_filter_base, 'NODE_MT_category_compositor_filter_blur': NODE_MT_compositor_node_filter_blur_base, 'NODE_MT_category_compositor_creative': NODE_MT_compositor_node_creative_base, 'NODE_MT_category_compositor_texture': NODE_MT_compositor_node_texture_base, 'NODE_MT_category_compositor_keying': NODE_MT_compositor_node_keying_base, 'NODE_MT_category_compositor_mask': NODE_MT_compositor_node_mask_base, 'NODE_MT_category_compositor_tracking': NODE_MT_compositor_node_tracking_base, 'NODE_MT_category_compositor_transform': NODE_MT_compositor_node_transform_base, 'NODE_MT_category_compositor_utilities': NODE_MT_compositor_node_utilities_base, 'NODE_MT_category_compositor_vector': NODE_MT_compositor_node_vector_base, 'NODE_MT_category_compositor_math': NODE_MT_compositor_node_math_base, 'NODE_MT_category_compositor_text': NODE_MT_compositor_node_text_base, 'NODE_MT_category_compositor_matrix': NODE_MT_compositor_utilities_matrix_base, 'NODE_MT_category_compositor_bundle': NODE_MT_compositor_utilities_bundle_base, 'NODE_MT_category_compositor_closure': NODE_MT_compositor_utilities_closure_base, 'NODE_MT_category_compositor_rotation': NODE_MT_compositor_node_rotation_base, 'NODE_MT_compositor_node_add_all': NODE_MT_compositor_node_all_base}"), ("add_menus", "node_add_menu.generate_menus(add_menus, template=node_add_menu.AddNodeMenu, base_dict=node_add_menu.add_base_pathing_dict)"), ("swap_menus", "{'NODE_MT_compositor_node_input_swap': NODE_MT_compositor_node_input_base, 'NODE_MT_compositor_node_input_constant_swap': NODE_MT_compositor_node_input_constant_base, 'NODE_MT_compositor_node_input_scene_swap': NODE_MT_compositor_node_input_scene_base, 'NODE_MT_compositor_node_output_swap': NODE_MT_compositor_node_output_base, 'NODE_MT_compositor_node_color_swap': NODE_MT_compositor_node_color_base, 'NODE_MT_compositor_node_color_adjust_swap': NODE_MT_compositor_node_color_adjust_base, 'NODE_MT_compositor_node_filter_swap': NODE_MT_compositor_node_filter_base, 'NODE_MT_compositor_node_filter_blur_swap': NODE_MT_compositor_node_filter_blur_base, 'NODE_MT_category_compositor_creative_swap': NODE_MT_compositor_node_creative_base, 'NODE_MT_compositor_node_texture_swap': NODE_MT_compositor_node_texture_base, 'NODE_MT_compositor_node_keying_swap': NODE_MT_compositor_node_keying_base, 'NODE_MT_compositor_node_mask_swap': NODE_MT_compositor_node_mask_base, 'NODE_MT_compositor_node_tracking_swap': NODE_MT_compositor_node_tracking_base, 'NODE_MT_compositor_node_transform_swap': NODE_MT_compositor_node_transform_base, 'NODE_MT_compositor_node_utilities_swap': NODE_MT_compositor_node_utilities_base, 'NODE_MT_compositor_node_vector_swap': NODE_MT_compositor_node_vector_base, 'NODE_MT_compositor_node_math_swap': NODE_MT_compositor_node_math_base, 'NODE_MT_compositor_node_text_swap': NODE_MT_compositor_node_text_base, 'NODE_MT_compositor_node_matrix_swap': NODE_MT_compositor_utilities_matrix_base, 'NODE_MT_compositor_node_bundle_swap': NODE_MT_compositor_utilities_bundle_base, 'NODE_MT_compositor_node_closure_swap': NODE_MT_compositor_utilities_closure_base, 'NODE_MT_compositor_node_rotation_swap': NODE_MT_compositor_node_rotation_base, 'NODE_MT_compositor_node_swap_all': NODE_MT_compositor_node_all_base}"), ("swap_menus", "node_add_menu.generate_menus(swap_menus, template=node_add_menu.SwapNodeMenu, base_dict=node_add_menu.swap_base_pathing_dict)"), ("classes", "(*add_menus, *swap_menus)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from bl_ui import node_add_menu"), ("import", "from bpy.app.translations import pgettext_n as n_, contexts as i18n_contexts"), ("class", "NODE_MT_compositor_node_input_base"), ("class", "NODE_MT_compositor_node_input_constant_base"), ("class", "NODE_MT_compositor_node_input_scene_base"), ("class", "NODE_MT_compositor_node_output_base"), ("class", "NODE_MT_compositor_node_color_base"), ("class", "NODE_MT_compositor_node_color_adjust_base"), ("class", "NODE_MT_compositor_node_color_mix_base"), ("class", "NODE_MT_compositor_node_filter_base"), ("class", "NODE_MT_compositor_node_filter_blur_base"), ("class", "NODE_MT_compositor_node_keying_base"), ("class", "NODE_MT_compositor_node_mask_base"), ("class", "NODE_MT_compositor_node_tracking_base"), ("class", "NODE_MT_compositor_node_transform_base"), ("class", "NODE_MT_compositor_node_texture_base"), ("class", "NODE_MT_compositor_node_utilities_base"), ("class", "NODE_MT_compositor_node_vector_base"), ("class", "NODE_MT_compositor_node_math_base"), ("class", "NODE_MT_compositor_node_text_base"), ("class", "NODE_MT_compositor_utilities_bundle_base"), ("class", "NODE_MT_compositor_utilities_closure_base"), ("class", "NODE_MT_compositor_utilities_matrix_base"), ("class", "NODE_MT_compositor_node_rotation_base"), ("class", "NODE_MT_compositor_node_creative_base"), ("class", "NODE_MT_compositor_node_all_base"), ("assign", "add_menus"), ("assign", "add_menus"), ("assign", "swap_menus"), ("assign", "swap_menus"), ("assign", "classes"), ("if", "__name__ == '__main__'"), ("if:import", "from bpy.utils import register_class"), ("if:for", "cls in classes"), ("if:for:expr", "register_class(cls)")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 24); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "NODE_MT_compositor_node_input_base"); assert!(class_by_name("NODE_MT_compositor_node_input_base").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "NODE_MT_compositor_node_all_base"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 215); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 2); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 5); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/node_add_menu_compositor.py"); assert_eq!(ORIGINAL_LINES, 607); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
