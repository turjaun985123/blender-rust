//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/merge_selected.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 480;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_merge_nodes";
pub const BL_LABEL: &str = "Merge Nodes";
pub const BL_DESCRIPTION: &str = "Merge selected nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// `merge_type` enum items. `mode` items are the blend types, then
/// geometry combine operations not already present, then math
/// operations not already present (deduplicated by whole item tuple
/// upstream); its translation context is `id_nodetree`.
pub const MERGE_TYPE_ITEMS: &[(&str, &str, &str)] = &[
    ("AUTO", "Auto", "Automatic output type detection"),
    ("SHADER", "Shader", "Merge using Add or Mix Shader"),
    ("GEOMETRY", "Geometry", "Merge using Mesh Boolean or Join Geometry nodes"),
    ("MIX", "Mix Node", "Merge using Mix nodes"),
    ("MATH", "Math Node", "Merge using Math nodes"),
    ("DEPTH_COMBINE", "Depth Combine Node", "Merge using Depth Combine nodes"),
    ("ALPHAOVER", "Alpha Over Node", "Merge using Alpha Over nodes"),
];
pub const MODE_DESCRIPTION: &str =
    "All possible blend types, boolean operations and math operations";
pub const POLL_TREE_TYPES: &[&str] =
    &["ShaderNodeTree", "CompositorNodeTree", "TextureNodeTree", "GeometryNodeTree"];
/// Input socket indices (first, second) per created merge node type.
pub const SOCKET_DICT: &[(&str, [usize; 2])] = &[
    ("ShaderNodeMix", [6, 7]),
    ("ShaderNodeMath", [0, 1]),
    ("ShaderNodeMixShader", [1, 2]),
    ("ShaderNodeAddShader", [0, 1]),
    ("ShaderNodeVectorMath", [0, 1]),
    ("CompositorNodeZcombine", [0, 2]),
    ("CompositorNodeAlphaOver", [1, 2]),
    ("FunctionNodeBooleanMath", [0, 1]),
    ("FunctionNodeIntegerMath", [0, 1]),
];
pub const CYCLE_DEPTH_LIMIT: usize = 255;

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_type: &str, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library
        && POLL_TREE_TYPES.contains(&tree_type) && selected >= 1
}

/// Dynamic description: for MIX/MATH/GEOMETRY the matching enum item
/// description; for SHADER the `ShaderNode<Mode>Shader` node
/// description; fixed nodes for depth/alpha; empty otherwise.
/// `node_description` resolves a node type description (bpy RNA).
pub fn description(merge_type: &str, mode: &str,
                   blend_types: &[(&str, &str)], operations: &[(&str, &str)],
                   geo_operations: &[(&str, &str)],
                   node_description: &dyn Fn(&str) -> String) -> String {
    let items = match merge_type {
        "MIX" => Some(blend_types),
        "MATH" => Some(operations),
        "GEOMETRY" => Some(geo_operations),
        "SHADER" => {
            let mut chars = mode.chars();
            let capitalized = match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>()
                    + &chars.as_str().to_lowercase(),
                None => String::new(),
            };
            return node_description(&format!("ShaderNode{}Shader", capitalized));
        }
        "DEPTH_COMBINE" => return node_description("CompositorNodeZcombine"),
        "ALPHAOVER" => return node_description("CompositorNodeAlphaOver"),
        _ => None,
    };
    match items {
        Some(list) => list.iter().find(|(id, _)| *id == mode)
            .map(|(_, desc)| desc.to_string()).unwrap_or_default(),
        None => String::new(),
    }
}

/// Node categories the selection is bucketed into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket { Mix, Shader, Geometry, Math, Vector, DepthCombine, AlphaOver, Boolean, String }

#[derive(Debug, Clone, PartialEq)]
pub struct SelectedNode {
    pub index: usize,
    pub name: String,
    pub location: (f32, f32),
    pub width: f32,
    pub hide: bool,
    /// Type of the first enabled output socket.
    pub output_type: String,
    pub output_name: String,
    /// All output (name, type) pairs, for depth-combine Z lookup.
    pub outputs: Vec<(String, String)>,
    /// Destination (node index, input index) of links from the first
    /// enabled output.
    pub output_links: Vec<(usize, usize)>,
}

/// Normalised (merge_type, mode, node_type prefix) after the upstream
/// tree-type corrections.
pub fn normalize(tree_type: &str, merge_type: &str, mode: &str)
    -> (String, String, &'static str) {
    let mut merge_type = merge_type.to_string();
    let mut mode = mode.to_string();
    let mut node_type = match tree_type {
        "GEOMETRY" => "GeometryNode",
        "COMPOSITING" => "CompositorNode",
        "SHADER" => "ShaderNode",
        "TEXTURE" => "TextureNode",
        _ => "",
    };
    if (merge_type == "DEPTH_COMBINE" || merge_type == "ALPHAOVER")
        && tree_type != "COMPOSITING" {
        merge_type = "MIX".into();
        mode = "MIX".into();
    }
    if merge_type != "MATH" && merge_type != "GEOMETRY" && tree_type == "GEOMETRY" {
        merge_type = "AUTO".into();
    }
    if (merge_type == "MATH" || merge_type == "MIX") && tree_type == "GEOMETRY" {
        node_type = "ShaderNode";
    }
    (merge_type, mode, node_type)
}

/// Bucket the selection exactly like upstream, including the boolean/
/// string coercions and the geometry-tree MIX cheats. Returns the
/// buckets in upstream processing order plus final (merge_type, mode).
pub fn classify(tree_type: &str, merge_type: &str, mode: &str,
                selected: &[SelectedNode],
                blend_ids: &[&str], operation_ids: &[&str], geo_ids: &[&str])
    -> (Vec<(Bucket, Vec<SelectedNode>)>, String, String) {
    let (mut merge_type, mut mode, _) = normalize(tree_type, merge_type, mode);
    let mut buckets: Vec<(Bucket, Vec<SelectedNode>)> = [
        Bucket::Mix, Bucket::Shader, Bucket::Geometry, Bucket::Math, Bucket::Vector,
        Bucket::DepthCombine, Bucket::AlphaOver, Bucket::Boolean, Bucket::String,
    ].into_iter().map(|b| (b, Vec::new())).collect();
    let mut push = |bucket: Bucket, node: &SelectedNode,
                    buckets: &mut Vec<(Bucket, Vec<SelectedNode>)>| {
        if let Some((_, list)) = buckets.iter_mut().find(|(b, _)| *b == bucket) {
            list.push(node.clone());
        }
    };
    for node in selected {
        let mut output_type = node.output_type.as_str();
        if output_type == "BOOLEAN" {
            if merge_type == "MATH" && mode != "ADD" {
                merge_type = "AUTO".into();
                mode = "MIX".into();
            }
            if merge_type == "AUTO" && mode == "ADD" { mode = "MIX".into(); }
        }
        if output_type == "STRING" { merge_type = "AUTO".into(); }
        if merge_type == "AUTO" {
            let table: [(&str, Bucket, &[&str]); 8] = [
                ("SHADER", Bucket::Shader, &["MIX", "ADD"]),
                ("GEOMETRY", Bucket::Geometry, geo_ids),
                ("RGBA", Bucket::Mix, blend_ids),
                ("VALUE", Bucket::Math, operation_ids),
                ("INT", Bucket::Math, operation_ids),
                ("VECTOR", Bucket::Vector, &[]),
                ("BOOLEAN", Bucket::Boolean, &[]),
                ("STRING", Bucket::String, &[]),
            ];
            for (kind, bucket, modes) in table {
                let mut valid_mode = modes.contains(&mode.as_str());
                if tree_type == "GEOMETRY" {
                    if mode == "MIX" {
                        let scalar = ["VALUE", "INT"];
                        if scalar.contains(&output_type) && scalar.contains(&kind) {
                            valid_mode = true;
                        } else if output_type == "VECTOR" && kind == "VECTOR" {
                            valid_mode = true;
                        } else if kind == "GEOMETRY" || kind == "BOOLEAN" || kind == "STRING" {
                            valid_mode = true;
                        }
                    }
                } else if output_type != "SHADER" && mode == "MIX" {
                    output_type = "RGBA";
                    valid_mode = true;
                }
                if output_type == kind && valid_mode {
                    push(bucket, node, &mut buckets);
                }
            }
        } else {
            let table: [(&str, Bucket, &[&str]); 7] = [
                ("SHADER", Bucket::Shader, &["MIX", "ADD"]),
                ("GEOMETRY", Bucket::Geometry, geo_ids),
                ("MIX", Bucket::Mix, blend_ids),
                ("MATH", Bucket::Math, operation_ids),
                ("DEPTH_COMBINE", Bucket::DepthCombine, &["MIX"]),
                ("ALPHAOVER", Bucket::AlphaOver, &["MIX"]),
                ("BOOLEAN", Bucket::Boolean, &[""]),
            ];
            for (kind, bucket, modes) in table {
                if merge_type == kind && modes.contains(&mode.as_str()) {
                    push(bucket, node, &mut buckets);
                }
            }
        }
    }
    // RGBA + VALUE together under AUTO merge through Mix only.
    if merge_type == "AUTO" {
        let has_mix = buckets.iter().any(|(b, l)| *b == Bucket::Mix && !l.is_empty());
        let has_math = buckets.iter().any(|(b, l)| *b == Bucket::Math && !l.is_empty());
        if has_mix && has_math {
            let math = buckets.iter_mut().find(|(b, _)| *b == Bucket::Math)
                .map(|(_, l)| std::mem::take(l)).unwrap_or_default();
            if let Some((_, mix)) = buckets.iter_mut().find(|(b, _)| *b == Bucket::Mix) {
                mix.extend(math);
            }
        }
    }
    (buckets, merge_type, mode)
}

/// `link_creates_cycle` over an abstract link graph: `edges` maps a
/// node index to the node indices its outputs feed. Depth beyond 255
/// is treated as a pre-existing cycle and returns false.
pub fn link_creates_cycle(to_node: usize, selected: &[usize],
                          edges: &dyn Fn(usize) -> Vec<usize>, depth: usize) -> bool {
    if depth > CYCLE_DEPTH_LIMIT { return false; }
    if selected.contains(&to_node) { return true; }
    for next in edges(to_node) {
        if link_creates_cycle(next, selected, edges, depth + 1) { return true; }
    }
    false
}

/// Hide flags from the `merge_hide` preference.
pub fn hide_flags(merge_hide: &str) -> (bool, bool) {
    match merge_hide {
        "ALWAYS" => (true, true),
        "NON_SHADER" => (true, false),
        _ => (false, false),
    }
}

/// Created merge node plan for one bucket.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePlan {
    pub bucket: Bucket,
    /// Node types to create, in creation order (last selected merges
    /// first upstream, so the chain is built bottom-up).
    pub created_types: Vec<String>,
    pub locations: Vec<(f32, f32)>,
    pub hide: bool,
    /// Property assignments on created nodes (blend_type/operation,
    /// data_type, factor default, show_preview).
    pub settings: Vec<(String, String)>,
    pub multi_input: bool,
}

fn created_type(bucket: Bucket, mode: &str, node_type_prefix: &str,
                bucket_nodes: &[SelectedNode]) -> (String, Vec<(String, String)>) {
    match bucket {
        Bucket::Mix => {
            let mut settings = vec![("data_type".into(), "RGBA".into()),
                ("blend_type".into(), mode.into()), ("show_preview".into(), "False".into())];
            if mode != "MIX" { settings.push(("inputs[0].default_value".into(), "1.0".into())); }
            ("ShaderNodeMix".into(), settings)
        }
        Bucket::Math => {
            let all_int = bucket_nodes.iter().all(|n| n.output_type == "INT");
            let compare = mode == "GREATER_THAN" || mode == "LESS_THAN";
            let kind = if all_int && !compare { "FunctionNodeIntegerMath" } else { "ShaderNodeMath" };
            (kind.into(), vec![("operation".into(), mode.into())])
        }
        Bucket::Shader => (if mode == "MIX" { "ShaderNodeMixShader" } else { "ShaderNodeAddShader" }
            .into(), Vec::new()),
        Bucket::Geometry => match mode {
            "JOIN" | "MIX" => ("GeometryNodeJoinGeometry".into(), Vec::new()),
            "INSTANCES" => ("GeometryNodeGeometryToInstance".into(), Vec::new()),
            _ => ("GeometryNodeMeshBoolean".into(), vec![("operation".into(), mode.into())]),
        },
        Bucket::Vector => ("ShaderNodeVectorMath".into(),
            vec![("operation".into(), mode.into())]),
        Bucket::DepthCombine => ("CompositorNodeZcombine".into(),
            vec![("show_preview".into(), "False".into())]),
        Bucket::AlphaOver => ("CompositorNodeAlphaOver".into(),
            vec![("show_preview".into(), "False".into())]),
        Bucket::Boolean => ("FunctionNodeBooleanMath".into(),
            vec![("show_preview".into(), "False".into())]),
        Bucket::String => (format!("{}StringJoin", node_type_prefix), Vec::new()),
    }
}

/// Plan one bucket: sort by x descending for the merge column, then by
/// y descending; place `len - 1` merge nodes (one for a single node)
/// stepping up by the offset, or a single multi-input node for
/// geometry/string buckets.
pub fn plan_bucket(bucket: Bucket, nodes: &[SelectedNode], tree_type: &str,
                   mode: &str, node_type_prefix: &str,
                   merge_position: &str, do_hide: bool, do_hide_shader: bool)
    -> MergePlan {
    let mut list: Vec<SelectedNode> = nodes.to_vec();
    list.sort_by(|a, b| b.location.0.partial_cmp(&a.location.0).unwrap());
    let loc_x = list[0].location.0 + list[0].width + 70.0;
    list.sort_by(|a, b| b.location.1.partial_cmp(&a.location.1).unwrap());
    let mut mode = mode.to_string();
    if tree_type == "GEOMETRY"
        && matches!(bucket, Bucket::Math | Bucket::Vector | Bucket::Mix)
        && mode == "MIX" {
        mode = "ADD".into();
    }
    let multi = matches!(bucket, Bucket::Geometry | Bucket::String);
    let (kind, settings) = created_type(bucket, &mode, node_type_prefix, &list);
    if multi {
        let mut loc_y = list[list.len() - 1].location.1;
        if merge_position == "CENTER" {
            loc_y = list.iter().map(|n| n.location.1).sum::<f32>() / list.len() as f32;
        }
        return MergePlan { bucket, created_types: vec![kind],
            locations: vec![(loc_x, loc_y)], hide: do_hide, settings, multi_input: true };
    }
    let mut loc_y = if merge_position == "CENTER" && list.len() >= 2 {
        let mut y = (list[list.len() - 1].location.1 + list[list.len() - 2].location.1) / 2.0;
        if list[list.len() - 1].hide { y += if do_hide { 40.0 } else { 80.0 }; }
        y
    } else { list[list.len() - 1].location.1 };
    let mut offset_y = if do_hide { 100.0 } else { 200.0 };
    if bucket == Bucket::Shader && !do_hide_shader { offset_y = 150.0; }
    let count = if list.len() == 1 { 1 } else { list.len() - 1 };
    let mut locations = Vec::new();
    for _ in 0..count {
        locations.push((loc_x, loc_y));
        loc_y += offset_y;
    }
    MergePlan { bucket, created_types: vec![kind; count], locations,
        hide: do_hide || do_hide_shader, settings, multi_input: false }
}

/// Multi-input socket indices for geometry/string merges: boolean
/// DIFFERENCE uses [0, 1], other booleans [1], join/instance [0],
/// string join [1]. The last index is the repeated multi-input.
pub fn multi_input_indices(bucket: Bucket, mode: &str) -> Vec<usize> {
    match bucket {
        Bucket::Geometry => match mode {
            "JOIN" | "MIX" | "INSTANCES" => vec![0],
            "DIFFERENCE" => vec![0, 1],
            _ => vec![1],
        },
        Bucket::String => vec![1],
        _ => Vec::new(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished(Vec<MergePlan>),
    /// Nothing bucketed: upstream returns PASS_THROUGH.
    PassThrough,
}

/// Mirror of `execute` up to the creation/linking plan. Linking
/// upstream: previous non-cyclic output links of the first selected
/// node (and, for a pair, of the second when the first is unlinked)
/// move to the last merge node; the chain links first-selected into
/// the top merge node and each further selected into the next merge
/// node's second socket, with depth-combine Z sockets routed to
/// inputs 1 and 3. Selected nodes end deselected, last merge active.
pub fn execute(tree_type: &str, merge_type: &str, mode: &str,
               merge_hide: &str, merge_position: &str,
               selected: &[SelectedNode],
               blend_ids: &[&str], operation_ids: &[&str], geo_ids: &[&str])
    -> Outcome {
    let (buckets, merge_type, mode) = classify(tree_type, merge_type, mode, selected,
        blend_ids, operation_ids, geo_ids);
    let _ = merge_type;
    if buckets.iter().all(|(_, list)| list.is_empty()) {
        return Outcome::PassThrough;
    }
    let (_, _, node_type_prefix) = normalize(tree_type, merge_type, &mode);
    let (do_hide, do_hide_shader) = hide_flags(merge_hide);
    let plans = buckets.iter().filter(|(_, list)| !list.is_empty())
        .map(|(bucket, list)| plan_bucket(*bucket, list, tree_type, &mode,
            node_type_prefix, merge_position, do_hide, do_hide_shader))
        .collect();
    Outcome::Finished(plans)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(index: usize, output_type: &str, x: f32, y: f32) -> SelectedNode {
        SelectedNode { index, name: format!("N{}", index), location: (x, y),
            width: 140.0, hide: false, output_type: output_type.into(),
            output_name: "Out".into(), outputs: vec![], output_links: vec![] }
    }
    #[test]
    fn auto_rgba_pair_plans_one_mix() {
        let sel = vec![node(0, "RGBA", 0.0, 100.0), node(1, "RGBA", 0.0, 0.0)];
        match execute("SHADER", "AUTO", "MIX", "NON_SHADER", "CENTER", &sel,
                      &["MIX", "ADD"], &["ADD"], &["JOIN"]) {
            Outcome::Finished(plans) => {
                assert_eq!(plans.len(), 1);
                assert_eq!(plans[0].created_types, vec!["ShaderNodeMix".to_string()]);
                assert!(plans[0].hide);
            }
            Outcome::PassThrough => panic!("expected merge"),
        }
    }
    #[test]
    fn empty_selection_passes_through() {
        assert_eq!(execute("SHADER", "AUTO", "MIX", "NEVER", "BOTTOM", &[],
            &["MIX"], &["ADD"], &["JOIN"]), Outcome::PassThrough);
    }
    #[test]
    fn cycle_detection() {
        let edges = |n: usize| match n { 1 => vec![2], 2 => vec![0], _ => vec![] };
        assert!(link_creates_cycle(1, &[0], &edges, 0));
        assert!(!link_creates_cycle(3, &[0], &edges, 0));
    }
}
