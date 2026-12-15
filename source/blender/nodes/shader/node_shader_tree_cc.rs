//! Rust port of `source/blender/nodes/shader/node_shader_tree.cc`: shader tree type, output selection and GPU preparation.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/node_shader_tree.cc";
pub const ORIGINAL_LINES: u32 = 1279;
pub const STATUS: &str = "written-partial: GPU material construction (weight-tree inversion, custom lighting zone, branch copying) represented by transformation plans over node records; context/scene lookup substituted by records";

use std::collections::{HashMap, HashSet};

pub const NTREE_SHADER: i32 = 0;
pub const NODE_CLASS_INPUT: i32 = 0;
pub const NODE_CLASS_OUTPUT: i32 = 1;
pub const NODE_CLASS_OP_COLOR: i32 = 3;
pub const NODE_CLASS_OP_VECTOR: i32 = 4;
pub const NODE_CLASS_GROUP: i32 = 6;
pub const NODE_CLASS_CONVERTER: i32 = 8;
pub const NODE_CLASS_TEXTURE: i32 = 13;
pub const NODE_CLASS_SCRIPT: i32 = 32;
pub const NODE_CLASS_INTERFACE: i32 = 33;
pub const NODE_CLASS_SHADER: i32 = 40;
pub const NODE_CLASS_LAYOUT: i32 = 100;
pub const NODE_DO_OUTPUT: i32 = 1 << 6;
pub const SHD_OUTPUT_ALL: i32 = 0;

pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_MENU: i32 = 15;
pub const SOCK_BUNDLE: i32 = 17;
pub const SOCK_CLOSURE: i32 = 18;

pub mod legacy {
    pub const SH_NODE_VALUE: i32 = 102;
    pub const SH_NODE_SHADERTORGB: i32 = 106;
    pub const SH_NODE_MATH: i32 = 115;
    pub const SH_NODE_OUTPUT_MATERIAL: i32 = 124;
    pub const SH_NODE_OUTPUT_WORLD: i32 = 125;
    pub const SH_NODE_OUTPUT_LIGHT: i32 = 126;
    pub const SH_NODE_MIX_SHADER: i32 = 128;
    pub const SH_NODE_ATTRIBUTE: i32 = 129;
    pub const SH_NODE_BACKGROUND: i32 = 130;
    pub const SH_NODE_BSDF_GLOSSY: i32 = 131;
    pub const SH_NODE_BSDF_DIFFUSE: i32 = 132;
    pub const SH_NODE_BSDF_GLASS: i32 = 134;
    pub const SH_NODE_EMISSION: i32 = 140;
    pub const SH_NODE_ADD_SHADER: i32 = 156;
    pub const SH_NODE_SCRIPT: i32 = 171;
    pub const SH_NODE_BSDF_HAIR: i32 = 185;
    pub const SH_NODE_OUTPUT_LINESTYLE: i32 = 190;
    pub const SH_NODE_BSDF_HAIR_PRINCIPLED: i32 = 701;
    pub const SH_NODE_OUTPUT_AOV: i32 = 707;
    pub const SH_NODE_MIX: i32 = 713;
    pub const SH_NODE_LIGHT_INFO: i32 = 720;
    pub const SH_NODE_LIGHT_ACCUMULATION: i32 = 721;
    pub const SH_NODE_LIGHT_EVALUATION: i32 = 722;
    pub const SH_NODE_SHADOW_RAYCAST: i32 = 723;
}
pub const NODE_MATH_ADD: i32 = 0;
pub const NODE_MATH_SUBTRACT: i32 = 1;
pub const NODE_MATH_MULTIPLY: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderFrom { Object, LineStyle, World }

/// The shader editor is available for Cycles, empty (legacy) engine ids, or
/// engines without custom shading nodes.
pub fn shader_tree_poll(engine_id: &str, use_shading_nodes_custom: bool) -> bool {
    engine_id.is_empty() || engine_id == "CYCLES" || !use_shading_nodes_custom
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextTree {
    Light { object_id: u64 },
    Material { object_id: u64, material_id: u64 },
    LineStyle { linestyle_id: u64 },
    World { world_id: u64 },
    None,
}
pub fn shader_get_from_context(shader_from: ShaderFrom,
                               active_object: Option<(u64, bool)>,
                               material_id: Option<u64>,
                               linestyle_id: Option<u64>,
                               world_id: Option<u64>,
                               with_freestyle: bool) -> ContextTree {
    match shader_from {
        ShaderFrom::Object => match active_object {
            Some((object_id, true)) => ContextTree::Light { object_id },
            Some((object_id, false)) => match material_id {
                Some(material_id) => ContextTree::Material { object_id, material_id },
                None => ContextTree::None,
            },
            None => ContextTree::None,
        },
        ShaderFrom::LineStyle if with_freestyle => match linestyle_id {
            Some(linestyle_id) => ContextTree::LineStyle { linestyle_id },
            None => ContextTree::None,
        },
        _ => match world_id {
            Some(world_id) => ContextTree::World { world_id },
            None => ContextTree::None,
        },
    }
}
pub const NODE_CLASSES: &[(i32, &str)] = &[
    (NODE_CLASS_INPUT, "Input"), (NODE_CLASS_OUTPUT, "Output"),
    (NODE_CLASS_SHADER, "Shader"), (NODE_CLASS_TEXTURE, "Texture"),
    (NODE_CLASS_OP_COLOR, "Color"), (NODE_CLASS_OP_VECTOR, "Vector"),
    (NODE_CLASS_CONVERTER, "Converter"), (NODE_CLASS_SCRIPT, "Script"),
    (NODE_CLASS_GROUP, "Group"), (NODE_CLASS_INTERFACE, "Interface"),
    (NODE_CLASS_LAYOUT, "Layout"),
];
pub fn foreach_nodeclass<F: FnMut(i32, &str)>(mut func: F) {
    for (class, name) in NODE_CLASSES { func(*class, name); }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub socket_type: i32,
    pub linked: bool,
    pub default_float: f32,
    pub default_vector: [f32; 3],
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), socket_type, linked: false,
               default_float: 0.0, default_vector: [0.0; 3] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinkRecord {
    pub from_node: usize, pub from_socket: usize,
    pub to_node: usize, pub to_socket: usize,
    pub valid: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub name: String,
    pub legacy_type: i32,
    pub flag: i32,
    pub custom1: i32,
    pub muted: bool,
    pub reroute: bool,
    pub is_group: bool,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    pub tmp_flag: i32,
    pub need_exec: bool,
    /// Attribute node storage type / vector-transform conversion kinds.
    pub attribute_type: i32,
    pub convert_from: i32,
    pub convert_to: i32,
    pub mix_data_type: i32,
    pub mix_factor_mode: i32,
    pub mix_clamp_factor: bool,
}
impl NodeRecord {
    pub fn new(name: &str, legacy_type: i32) -> Self {
        Self { name: name.to_string(), legacy_type, flag: 0, custom1: 0,
               muted: false, reroute: false, is_group: false,
               inputs: Vec::new(), outputs: Vec::new(), tmp_flag: -1,
               need_exec: false, attribute_type: 0, convert_from: 0,
               convert_to: 0, mix_data_type: SOCK_FLOAT, mix_factor_mode: 0,
               mix_clamp_factor: false }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub nodes: Vec<NodeRecord>,
    pub links: Vec<LinkRecord>,
}

/// Localize: muted and reroute nodes are replaced by internal links (their
/// incoming links rewired to their outgoing targets) and removed. Returns
/// the indices removed, in order.
pub fn localize(tree: &mut TreeRecord) -> Vec<usize> {
    let mut removed = Vec::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        if node.muted || node.reroute { removed.push(i); }
    }
    // Rewire: for each removed node, connect its input sources to its
    // output targets.
    let mut new_links = Vec::new();
    for link in &tree.links {
        if removed.contains(&link.to_node) {
            for out_link in &tree.links {
                if out_link.from_node == link.to_node {
                    new_links.push(LinkRecord {
                        from_node: link.from_node, from_socket: link.from_socket,
                        to_node: out_link.to_node, to_socket: out_link.to_socket,
                        valid: true });
                }
            }
        } else if !removed.contains(&link.from_node) {
            new_links.push(link.clone());
        }
    }
    tree.links = new_links;
    removed
}
/// Update: ensure a single output is tagged and reroutes are refreshed.
pub fn update(tree: &mut TreeRecord) {
    node_tree_set_output(tree);
}
pub fn node_tree_set_output(tree: &mut TreeRecord) {
    let mut seen_output = false;
    for node in &mut tree.nodes {
        if matches!(node.legacy_type, legacy::SH_NODE_OUTPUT_MATERIAL
            | legacy::SH_NODE_OUTPUT_WORLD | legacy::SH_NODE_OUTPUT_LIGHT)
            && node.flag & NODE_DO_OUTPUT != 0 {
            if seen_output { node.flag &= !NODE_DO_OUTPUT; }
            seen_output = true;
        }
    }
}
pub fn shader_validate_link(from: i32, to: i32) -> bool {
    if from == SOCK_SHADER { return to == SOCK_SHADER; }
    let restricted = |t: i32| matches!(t, SOCK_BUNDLE | SOCK_CLOSURE
                                       | SOCK_MENU | SOCK_STRING);
    if restricted(to) || restricted(from) { return from == to; }
    true
}
pub fn shader_node_tree_socket_type_valid(socket_type: i32, is_static: bool) -> bool {
    is_static && matches!(socket_type, SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN
        | SOCK_VECTOR | SOCK_RGBA | SOCK_SHADER | SOCK_BUNDLE | SOCK_CLOSURE
        | SOCK_MENU | SOCK_STRING)
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeTreeType {
    pub tree_type: i32,
    pub idname: &'static str,
    pub group_idname: &'static str,
    pub ui_name: &'static str,
    pub ui_icon: &'static str,
    pub ui_description: &'static str,
    pub asset_catalog_path_prefix: &'static str,
}
pub fn register_node_tree_type_sh() -> NodeTreeType {
    NodeTreeType { tree_type: NTREE_SHADER, idname: "ShaderNodeTree",
        group_idname: "ShaderNodeGroup", ui_name: "Shader Editor",
        ui_icon: "ICON_NODE_MATERIAL",
        ui_description: "Edit materials, lights, and world shading using nodes",
        asset_catalog_path_prefix: "Shading" }
}

/// Pick the output node for a target: exact target beats all-targets, and
/// the active (do-output) node wins ties.
pub fn ntree_shader_output_node(tree: &mut TreeRecord, target: i32) -> Option<usize> {
    node_tree_set_output(tree);
    let mut output: Option<usize> = None;
    for (i, node) in tree.nodes.iter().enumerate() {
        if !matches!(node.legacy_type, legacy::SH_NODE_OUTPUT_MATERIAL
            | legacy::SH_NODE_OUTPUT_WORLD | legacy::SH_NODE_OUTPUT_LIGHT) {
            continue;
        }
        if node.custom1 == SHD_OUTPUT_ALL {
            match output {
                None => output = Some(i),
                Some(current) if tree.nodes[current].custom1 == SHD_OUTPUT_ALL
                    && node.flag & NODE_DO_OUTPUT != 0
                    && tree.nodes[current].flag & NODE_DO_OUTPUT == 0 => {
                    output = Some(i);
                }
                _ => {}
            }
        } else if node.custom1 == target {
            match output {
                None => output = Some(i),
                Some(current) if tree.nodes[current].custom1 == SHD_OUTPUT_ALL => {
                    output = Some(i);
                }
                Some(current) if node.flag & NODE_DO_OUTPUT != 0
                    && tree.nodes[current].flag & NODE_DO_OUTPUT == 0 => {
                    output = Some(i);
                }
                _ => {}
            }
        }
    }
    output
}
pub fn find_socket<'a>(sockets: &'a [SocketRecord], identifier: &str)
    -> Option<&'a SocketRecord> {
    sockets.iter().find(|s| s.identifier == identifier)
}
pub fn find_input<'a>(node: &'a NodeRecord, identifier: &str)
    -> Option<&'a SocketRecord> { find_socket(&node.inputs, identifier) }
pub fn find_output<'a>(node: &'a NodeRecord, identifier: &str)
    -> Option<&'a SocketRecord> { find_socket(&node.outputs, identifier) }

/// Disconnect script nodes (unsupported in EEVEE) before GPU preparation.
pub fn unlink_script_nodes(tree: &mut TreeRecord) -> usize {
    let before = tree.links.len();
    tree.links.retain(|link| {
        tree.nodes[link.to_node].legacy_type != legacy::SH_NODE_SCRIPT
            && tree.nodes[link.from_node].legacy_type != legacy::SH_NODE_SCRIPT
    });
    before - tree.links.len()
}

/// Tag branch nodes reachable from the given roots; returns the count.
/// The filter decides which nodes belong to the branch.
pub fn branch_count_and_tag_nodes(tree: &mut TreeRecord, roots: &[usize],
                                  filter: &dyn Fn(&NodeRecord) -> bool) -> i32 {
    let mut count = 0;
    let mut stack: Vec<usize> = roots.to_vec();
    let mut visited: HashSet<usize> = HashSet::new();
    while let Some(node_i) = stack.pop() {
        if !visited.insert(node_i) { continue; }
        if tree.nodes[node_i].tmp_flag == -1 && filter(&tree.nodes[node_i]) {
            tree.nodes[node_i].tmp_flag = count;
            count += 1;
        }
        for link in &tree.links {
            if link.to_node == node_i { stack.push(link.from_node); }
        }
    }
    count
}
/// Plan for copying a tagged branch: which nodes/links are copied, and
/// which links cross the branch boundary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BranchCopyPlan {
    pub copied_nodes: Vec<usize>,
    pub copied_links: Vec<usize>,
    pub boundary_in_links: Vec<usize>,
    pub boundary_out_links: Vec<usize>,
}
pub fn copy_branch_plan(tree: &TreeRecord) -> BranchCopyPlan {
    let mut plan = BranchCopyPlan::default();
    plan.copied_nodes = tree.nodes.iter().enumerate()
        .filter(|(_, n)| n.tmp_flag >= 0).map(|(i, _)| i).collect();
    for (i, link) in tree.links.iter().enumerate() {
        let from_copy = tree.nodes[link.from_node].tmp_flag >= 0;
        let to_copy = tree.nodes[link.to_node].tmp_flag >= 0;
        if from_copy && to_copy { plan.copied_links.push(i); }
        else if to_copy { plan.boundary_in_links.push(i); }
        else if from_copy { plan.boundary_out_links.push(i); }
    }
    plan
}

/// Implicit closure casts: non-shader into shader inserts an emission node;
/// shader into non-shader is invalid. Returns (valid, emission insertions).
pub fn implicit_closure_cast(tree: &TreeRecord) -> (bool, Vec<usize>) {
    let mut valid = true;
    let mut insertions = Vec::new();
    for (i, link) in tree.links.iter().enumerate() {
        let from_type = tree.nodes[link.from_node].outputs[link.from_socket].socket_type;
        let to_type = tree.nodes[link.to_node].inputs[link.to_socket].socket_type;
        if from_type != SOCK_SHADER && to_type == SOCK_SHADER {
            insertions.push(i);
        } else if from_type == SOCK_SHADER && to_type != SOCK_SHADER {
            valid = false;
        }
    }
    (valid, insertions)
}

/// Weight-tree node kinds and the math operation each becomes when the
/// weight tree is inverted for closure weighting.
pub fn weight_tree_math_operation(legacy_type: i32) -> Option<Option<i32>> {
    // Some(None) = becomes a value node; Some(Some(op)) = math node.
    match legacy_type {
        legacy::SH_NODE_SHADERTORGB | legacy::SH_NODE_OUTPUT_LIGHT
        | legacy::SH_NODE_OUTPUT_WORLD | legacy::SH_NODE_OUTPUT_MATERIAL =>
            Some(None),
        legacy::SH_NODE_ADD_SHADER => Some(Some(NODE_MATH_ADD)),
        legacy::SH_NODE_MIX_SHADER => Some(Some(NODE_MATH_MULTIPLY)),
        _ => None,
    }
}
pub fn is_weight_leaf(legacy_type: i32) -> bool {
    matches!(legacy_type,
        legacy::SH_NODE_BACKGROUND | legacy::SH_NODE_BSDF_DIFFUSE
        | legacy::SH_NODE_BSDF_GLASS | legacy::SH_NODE_BSDF_GLOSSY
        | legacy::SH_NODE_BSDF_HAIR_PRINCIPLED | legacy::SH_NODE_BSDF_HAIR
        | legacy::SH_NODE_EMISSION | legacy::SH_NODE_LIGHT_ACCUMULATION)
        || closure_node_filter(legacy_type)
}
pub fn closure_node_filter(legacy_type: i32) -> bool {
    matches!(legacy_type,
        legacy::SH_NODE_ADD_SHADER | legacy::SH_NODE_MIX_SHADER
        | legacy::SH_NODE_BACKGROUND | legacy::SH_NODE_BSDF_DIFFUSE
        | legacy::SH_NODE_BSDF_GLASS | legacy::SH_NODE_BSDF_GLOSSY
        | legacy::SH_NODE_BSDF_HAIR_PRINCIPLED | legacy::SH_NODE_BSDF_HAIR
        | legacy::SH_NODE_EMISSION)
        || (legacy_type >= 700 && legacy_type != legacy::SH_NODE_OUTPUT_AOV
            && legacy_type != legacy::SH_NODE_MIX)
}
/// Tag weight-tree nodes; mix-shader nodes count as four.
pub fn weight_tree_tag_count(tree: &TreeRecord) -> i32 {
    let mut count = 0;
    for link in &tree.links {
        let to = tree.nodes[link.to_node].legacy_type;
        let from = tree.nodes[link.from_node].legacy_type;
        let to_in_weight = matches!(to, legacy::SH_NODE_ADD_SHADER
            | legacy::SH_NODE_MIX_SHADER | legacy::SH_NODE_OUTPUT_WORLD
            | legacy::SH_NODE_OUTPUT_MATERIAL | legacy::SH_NODE_SHADERTORGB);
        if to_in_weight {
            count += if to == legacy::SH_NODE_MIX_SHADER { 4 } else { 1 };
        }
        if matches!(from, legacy::SH_NODE_ADD_SHADER | legacy::SH_NODE_MIX_SHADER) {
            count += if from == legacy::SH_NODE_MIX_SHADER { 4 } else { 1 };
        }
    }
    count
}

/// Shader-to-RGB branch depth per node: how many ShaderToRGB nodes are on
/// the path from the output. Returns (depth by node, max depth).
pub fn shader_to_rgba_depths(tree: &TreeRecord, roots: &[usize])
    -> (HashMap<usize, i16>, i16) {
    let mut depths: HashMap<usize, i16> = HashMap::new();
    let mut max_depth: i16 = 0;
    let mut stack: Vec<(usize, i16)> = roots.iter().map(|r| (*r, 0)).collect();
    while let Some((node_i, depth)) = stack.pop() {
        if depths.get(&node_i).map(|d| *d >= depth).unwrap_or(false) {
            continue;
        }
        let mut level = depth;
        if tree.nodes[node_i].legacy_type == legacy::SH_NODE_SHADERTORGB {
            level += 1;
            max_depth = max_depth.max(level);
        }
        depths.insert(node_i, level);
        for link in &tree.links {
            if link.to_node == node_i && link.valid {
                stack.push((link.from_node, level));
            }
        }
    }
    (depths, max_depth)
}

/// Disconnect the inactive branch of mix / mix-shader nodes whose factor is
/// a constant 0 or 1 (clamped when requested). Returns disconnected links.
pub fn disconnect_inactive_mix_branches(tree: &mut TreeRecord) -> Vec<usize> {
    let mut disconnected = Vec::new();
    for (node_i, node) in tree.nodes.iter().enumerate() {
        let (factor_socket, a_socket, b_socket, clamp) =
            if node.legacy_type == legacy::SH_NODE_MIX_SHADER {
                (0usize, 1isize, 2isize, true)
            } else if node.legacy_type == legacy::SH_NODE_MIX {
                let factor = if node.mix_factor_mode == 0 { 0 } else { 1 };
                // A/B positions depend on data type; record model uses the
                // two sockets after the factor inputs.
                (factor, 2, 3, node.mix_clamp_factor)
            } else { continue };
        let Some(factor_input) = node.inputs.get(factor_socket) else { continue };
        if factor_input.linked { continue; }
        let factor = if factor_input.socket_type == SOCK_VECTOR {
            let v = factor_input.default_vector;
            if v[0] == v[1] && v[0] == v[2] { v[0] } else { continue };
        } else {
            factor_input.default_float
        };
        let factor = if clamp { factor.clamp(0.0, 1.0) } else { factor };
        let drop_socket = if factor == 1.0 && a_socket >= 0 {
            Some(a_socket as usize)
        } else if factor == 0.0 && b_socket >= 0 {
            Some(b_socket as usize)
        } else { None };
        if let Some(drop_socket) = drop_socket {
            for (link_i, link) in tree.links.iter().enumerate() {
                if link.to_node == node_i && link.to_socket == drop_socket {
                    disconnected.push(link_i);
                }
            }
        }
    }
    let drop_set: HashSet<usize> = disconnected.iter().copied().collect();
    let mut index = 0;
    tree.links.retain(|_| {
        let keep = !drop_set.contains(&index);
        index += 1;
        keep
    });
    disconnected
}

/// Prune nodes not reachable from the output (AOV outputs are kept).
/// Returns removed node indices; a lone output node is never removed.
pub fn pruned_unused(tree: &TreeRecord, output: Option<usize>) -> Vec<usize> {
    let mut keep: HashSet<usize> = HashSet::new();
    let mut roots: Vec<usize> = output.into_iter().collect();
    for (i, node) in tree.nodes.iter().enumerate() {
        if node.legacy_type == legacy::SH_NODE_OUTPUT_AOV {
            roots.push(i);
        }
    }
    let mut stack = roots;
    while let Some(node_i) = stack.pop() {
        if !keep.insert(node_i) { continue; }
        for link in &tree.links {
            if link.to_node == node_i { stack.push(link.from_node); }
        }
    }
    if tree.nodes.len() <= 1 { return Vec::new(); }
    (0..tree.nodes.len()).filter(|i| !keep.contains(i)).collect()
}

pub const SHD_ATTRIBUTE_LIGHT: i32 = 4;
pub fn is_material_lighting_node(node: &NodeRecord) -> bool {
    matches!(node.legacy_type, legacy::SH_NODE_LIGHT_ACCUMULATION
        | legacy::SH_NODE_LIGHT_INFO | legacy::SH_NODE_LIGHT_EVALUATION
        | legacy::SH_NODE_SHADOW_RAYCAST)
        || (node.legacy_type == legacy::SH_NODE_ATTRIBUTE
            && node.attribute_type == SHD_ATTRIBUTE_LIGHT)
        || (node.legacy_type == 182 && node.convert_from != node.convert_to)
}
/// Custom lighting zone is set up when a light-accumulation node exists.
pub fn setup_custom_lighting_zone(tree: &TreeRecord) -> bool {
    tree.nodes.iter().any(|n| n.legacy_type == legacy::SH_NODE_LIGHT_ACCUMULATION)
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpuPreparation {
    pub valid_tree: bool,
    pub output_node: Option<usize>,
    pub pruned_nodes: Vec<usize>,
    pub emission_insertions: Vec<usize>,
    pub lighting_zone: bool,
    pub max_depth: i16,
    /// Execution order: depths from max down to 0.
    pub depth_order: Vec<i16>,
}
/// GPU material preparation pipeline over the record tree.
pub fn gpu_material_nodes(tree: &mut TreeRecord, eevee_target: i32) -> GpuPreparation {
    unlink_script_nodes(tree);
    let output = ntree_shader_output_node(tree, eevee_target);
    let (valid_tree, insertions) = implicit_closure_cast(tree);
    let mut pruned = Vec::new();
    let mut lighting_zone = false;
    if valid_tree {
        pruned = pruned_unused(tree, output);
        lighting_zone = setup_custom_lighting_zone(tree);
    }
    let mut roots: Vec<usize> = output.into_iter().collect();
    for (i, node) in tree.nodes.iter().enumerate() {
        if node.legacy_type == legacy::SH_NODE_OUTPUT_AOV { roots.push(i); }
    }
    let (_, max_depth) = shader_to_rgba_depths(tree, &roots);
    GpuPreparation { valid_tree, output_node: output, pruned_nodes: pruned,
        emission_insertions: insertions, lighting_zone, max_depth,
        depth_order: (0..=max_depth).rev().collect() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecTree {
    pub node_count: usize,
    pub need_exec: Vec<bool>,
    pub thread_stack_count: usize,
}
pub const BLENDER_MAX_THREADS: usize = 64;
pub fn begin_exec_tree(tree: &mut TreeRecord) -> ExecTree {
    node_tree_set_output(tree);
    ExecTree { node_count: tree.nodes.len(),
               need_exec: vec![true; tree.nodes.len()],
               thread_stack_count: BLENDER_MAX_THREADS }
}
pub fn end_exec_tree(exec: &mut Option<ExecTree>) {
    *exec = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn output_selection_and_validation() {
        let mut tree = TreeRecord::default();
        let mut all = NodeRecord::new("OutAll", legacy::SH_NODE_OUTPUT_MATERIAL);
        all.custom1 = SHD_OUTPUT_ALL;
        let mut exact = NodeRecord::new("OutExact", legacy::SH_NODE_OUTPUT_MATERIAL);
        exact.custom1 = 1;
        tree.nodes = vec![all, exact];
        assert_eq!(ntree_shader_output_node(&mut tree, 1), Some(1));
        assert!(shader_validate_link(SOCK_FLOAT, SOCK_SHADER));
        assert!(!shader_validate_link(SOCK_SHADER, SOCK_FLOAT));
        assert!(!shader_validate_link(SOCK_MENU, SOCK_FLOAT));
        assert!(shader_tree_poll("", false));
        assert!(!shader_tree_poll("BLENDER_EEVEE", true));
    }
    #[test] fn prune_and_depth() {
        let mut tree = TreeRecord::default();
        tree.nodes = vec![
            NodeRecord::new("BSDF", legacy::SH_NODE_BSDF_DIFFUSE),
            NodeRecord::new("ToRGB", legacy::SH_NODE_SHADERTORGB),
            NodeRecord::new("Out", legacy::SH_NODE_OUTPUT_MATERIAL),
            NodeRecord::new("Unused", legacy::SH_NODE_VALUE),
        ];
        tree.links = vec![
            LinkRecord { from_node: 0, from_socket: 0, to_node: 1, to_socket: 0, valid: true },
            LinkRecord { from_node: 1, from_socket: 0, to_node: 2, to_socket: 0, valid: true },
        ];
        assert_eq!(pruned_unused(&tree, Some(2)), vec![3]);
        let (_, max_depth) = shader_to_rgba_depths(&tree, &[2]);
        assert_eq!(max_depth, 1);
    }
}
