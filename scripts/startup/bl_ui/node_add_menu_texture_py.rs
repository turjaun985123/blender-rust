//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/node_add_menu_texture.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/node_add_menu_texture.py";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Menu", "bpy.app.translations: contexts as i18n_contexts", "bl_ui: node_add_menu"];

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
        name: "NODE_MT_texture_node_input_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Input",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Input'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeCoordinates')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeCurveTime')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeImage')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexture')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_output_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Output",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Output'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeOutput')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeViewer')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_color_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Color",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Color'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "layout.separator", "self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeHueSaturation')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeInvert')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeMixRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeCurveRGB')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeCombineColor')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeSeparateColor')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_converter_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Converter",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Converter'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeValToRGB')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeDistance')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeMath')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeRGBToBW')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeValToNor')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_distort_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Distort",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Distort'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeAt')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeRotate')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeScale')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTranslate')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_pattern_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Pattern",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Pattern'"), ("bl_translation_context", "i18n_contexts.id_texture")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeBricks')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeChecker')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_texture_base", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Texture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Texture'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator", "self.node_operator"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexBlend')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexClouds')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexDistNoise')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexMagic')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexMarble')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexMusgrave')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexNoise')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexStucci')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexVoronoi')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TextureNodeTexWood')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_texture_node_all_base", bases: &["node_add_menu.NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "''"), ("menu_path", "'Root'"), ("bl_translation_context", "i18n_contexts.operator_default")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_menu", "self.draw_menu", "self.draw_menu", "layout.separator", "self.draw_menu", "self.draw_menu", "self.draw_root_assets"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("del context", ""), ("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["*add_menus", "*swap_menus"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("add_menus", "{'NODE_MT_category_texture_input': NODE_MT_texture_node_input_base, 'NODE_MT_category_texture_output': NODE_MT_texture_node_output_base, 'NODE_MT_category_texture_color': NODE_MT_texture_node_color_base, 'NODE_MT_category_texture_converter': NODE_MT_texture_node_converter_base, 'NODE_MT_category_texture_distort': NODE_MT_texture_node_distort_base, 'NODE_MT_category_texture_pattern': NODE_MT_texture_node_pattern_base, 'NODE_MT_category_texture_texture': NODE_MT_texture_node_texture_base, 'NODE_MT_texture_node_add_all': NODE_MT_texture_node_all_base}"), ("add_menus", "node_add_menu.generate_menus(add_menus, template=node_add_menu.AddNodeMenu, base_dict=node_add_menu.add_base_pathing_dict)"), ("swap_menus", "{'NODE_MT_texture_node_input_swap': NODE_MT_texture_node_input_base, 'NODE_MT_texture_node_output_swap': NODE_MT_texture_node_output_base, 'NODE_MT_texture_node_color_swap': NODE_MT_texture_node_color_base, 'NODE_MT_texture_node_converter_swap': NODE_MT_texture_node_converter_base, 'NODE_MT_texture_node_distort_swap': NODE_MT_texture_node_distort_base, 'NODE_MT_texture_node_pattern_swap': NODE_MT_texture_node_pattern_base, 'NODE_MT_texture_node_texture_swap': NODE_MT_texture_node_texture_base, 'NODE_MT_texture_node_swap_all': NODE_MT_texture_node_all_base}"), ("swap_menus", "node_add_menu.generate_menus(swap_menus, template=node_add_menu.SwapNodeMenu, base_dict=node_add_menu.swap_base_pathing_dict)"), ("classes", "(*add_menus, *swap_menus)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 8); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "NODE_MT_texture_node_input_base"); assert!(class_by_name("NODE_MT_texture_node_input_base").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "NODE_MT_texture_node_all_base"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 36); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/node_add_menu_texture.py"); assert_eq!(ORIGINAL_LINES, 167); }
}
