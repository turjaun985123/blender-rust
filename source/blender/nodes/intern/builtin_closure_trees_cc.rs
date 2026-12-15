//! Rust port of `source/blender/nodes/intern/builtin_closure_trees.cc`
//! (upstream 7d892b4e). Builds tiny closure node trees wrapping a builtin
//! curve/ramp node: Closure Input -> builtin node -> Closure Output, with
//! output-node items from the builtin closure signature. The tree is a
//! stand-in record of nodes/items/links; the idname and value-input-index
//! table mirrors upstream exactly.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/builtin_closure_trees.cc";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str =
    "written-partial: real bNodeTree construction and CurveMapping/ColorBand storage copy omitted (tree-record stand-ins)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureSocketValueType {
    None,
    FloatCurve,
    VectorCurves,
    RgbCurves,
    ColorRamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTreeType {
    Shader,
    Composit,
    Other,
}

pub fn tree_idname_for_type(tree_type: NodeTreeType) -> &'static str {
    match tree_type {
        NodeTreeType::Composit => "CompositorNodeTree",
        // Upstream asserts unreachable for other types, falls back here.
        NodeTreeType::Shader | NodeTreeType::Other => "ShaderNodeTree",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinClosureNodeInfo {
    pub idname: &'static str,
    /// Index of the value input; some nodes have a Factor input at 0.
    pub value_input_index: usize,
}

pub fn get_builtin_closure_node_info(
    ty: ClosureSocketValueType,
    tree_type: NodeTreeType,
) -> Option<BuiltinClosureNodeInfo> {
    let info = |idname, value_input_index| Some(BuiltinClosureNodeInfo { idname, value_input_index });
    match ty {
        ClosureSocketValueType::FloatCurve => info("ShaderNodeFloatCurve", 1),
        ClosureSocketValueType::VectorCurves => info("ShaderNodeVectorCurve", 1),
        ClosureSocketValueType::RgbCurves => {
            if tree_type == NodeTreeType::Composit {
                info("CompositorNodeCurveRGB", 0)
            } else {
                info("ShaderNodeRGBCurve", 1)
            }
        }
        ClosureSocketValueType::ColorRamp => info("ShaderNodeValToRGB", 0),
        ClosureSocketValueType::None => None,
    }
}

pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureItem {
    pub key: &'static str,
    pub socket_type: i32,
}

/// Builtin closure signature: single "Value" in/out (see closure.cc).
pub fn builtin_signature(
    ty: ClosureSocketValueType,
) -> Option<(Vec<SignatureItem>, Vec<SignatureItem>)> {
    let item = |socket_type| SignatureItem { key: "Value", socket_type };
    match ty {
        ClosureSocketValueType::None => None,
        ClosureSocketValueType::FloatCurve => Some((vec![item(SOCK_FLOAT)], vec![item(SOCK_FLOAT)])),
        ClosureSocketValueType::VectorCurves => {
            Some((vec![item(SOCK_VECTOR)], vec![item(SOCK_VECTOR)]))
        }
        ClosureSocketValueType::RgbCurves => Some((vec![item(SOCK_RGBA)], vec![item(SOCK_RGBA)])),
        ClosureSocketValueType::ColorRamp => Some((vec![item(SOCK_FLOAT)], vec![item(SOCK_RGBA)])),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinClosureTree {
    pub tree_name: &'static str,
    pub tree_idname: &'static str,
    pub input_node_idname: &'static str,
    pub output_node_idname: &'static str,
    /// The closure input node stores the output node's identifier.
    pub input_references_output: bool,
    pub builtin_node_idname: &'static str,
    pub builtin_value_input_index: usize,
    pub input_items: Vec<SignatureItem>,
    pub output_items: Vec<SignatureItem>,
    /// (from role, from output index, to role, to input index).
    pub links: Vec<(&'static str, usize, &'static str, usize)>,
    pub storage_copied: bool,
}

fn build_tree(
    tree_name: &'static str,
    ty: ClosureSocketValueType,
    tree_type: NodeTreeType,
) -> Option<BuiltinClosureTree> {
    let node_info = get_builtin_closure_node_info(ty, tree_type)?;
    let (input_items, output_items) = builtin_signature(ty)?;
    Some(BuiltinClosureTree {
        tree_name,
        tree_idname: tree_idname_for_type(tree_type),
        input_node_idname: "NodeClosureInput",
        output_node_idname: "NodeClosureOutput",
        input_references_output: true,
        builtin_node_idname: node_info.idname,
        builtin_value_input_index: node_info.value_input_index,
        input_items,
        output_items,
        links: vec![
            ("input", 0, "builtin", node_info.value_input_index),
            ("builtin", 0, "output", 0),
        ],
        storage_copied: true,
    })
}

pub fn build_color_ramp_closure_tree<T>(
    _color_ramp: &T,
    tree_type: NodeTreeType,
) -> Option<BuiltinClosureTree> {
    build_tree("Color Ramp Closure", ClosureSocketValueType::ColorRamp, tree_type)
}

/// Upstream frees the node's default mapping before copying the given one.
pub fn build_curve_mapping_closure_tree<T>(
    _curve_mapping: &T,
    ty: ClosureSocketValueType,
    tree_type: NodeTreeType,
) -> Option<BuiltinClosureTree> {
    build_tree("Curve Closure", ty, tree_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_info_table() {
        let rgb_comp = get_builtin_closure_node_info(
            ClosureSocketValueType::RgbCurves,
            NodeTreeType::Composit,
        )
        .expect("info");
        assert_eq!(rgb_comp.idname, "CompositorNodeCurveRGB");
        assert_eq!(rgb_comp.value_input_index, 0);
        let rgb_shader =
            get_builtin_closure_node_info(ClosureSocketValueType::RgbCurves, NodeTreeType::Shader)
                .expect("info");
        assert_eq!(rgb_shader.idname, "ShaderNodeRGBCurve");
        assert_eq!(rgb_shader.value_input_index, 1);
        assert!(
            get_builtin_closure_node_info(ClosureSocketValueType::None, NodeTreeType::Shader)
                .is_none()
        );
    }

    #[test]
    fn color_ramp_tree_wiring() {
        let tree = build_color_ramp_closure_tree(&(), NodeTreeType::Shader).expect("tree");
        assert_eq!(tree.tree_name, "Color Ramp Closure");
        assert_eq!(tree.tree_idname, "ShaderNodeTree");
        assert_eq!(tree.builtin_node_idname, "ShaderNodeValToRGB");
        assert_eq!(tree.input_items[0].socket_type, SOCK_FLOAT);
        assert_eq!(tree.output_items[0].socket_type, SOCK_RGBA);
        assert_eq!(tree.links.len(), 2);
    }

    #[test]
    fn curve_tree_names() {
        let tree = build_curve_mapping_closure_tree(
            &(),
            ClosureSocketValueType::FloatCurve,
            NodeTreeType::Composit,
        )
        .expect("tree");
        assert_eq!(tree.tree_name, "Curve Closure");
        assert_eq!(tree.tree_idname, "CompositorNodeTree");
        assert_eq!(tree.links[0].3, 1);
    }
}
