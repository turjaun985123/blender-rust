//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/add_texture_setup.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_add_texture";
pub const BL_LABEL: &str = "Add Texture Setup";
pub const BL_DESCRIPTION: &str = "Add a texture node setup to selected shaders";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// `add_mapping` BoolProperty: name, description, default.
pub const ADD_MAPPING_NAME: &str = "Add Mapping Nodes";
pub const ADD_MAPPING_DESCRIPTION: &str =
    "Create coordinate and mapping nodes for the texture (ignored for selected texture nodes)";
pub const ADD_MAPPING_DEFAULT: bool = true;
pub const PADDING: f32 = 40.0;
/// Poll additionally requires a `ShaderNodeTree`.
pub const POLL_TREE_TYPES: &[&str] = &["ShaderNodeTree"];

#[derive(Debug, Clone, PartialEq)]
pub struct InputSocket { pub name: String, pub enabled: bool, pub is_linked: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub bl_idname: String,
    pub select: bool,
    pub location: (f32, f32),
    pub width: f32,
    pub inputs: Vec<InputSocket>,
}

/// One node the operator would insert, left of the target node.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedNode {
    pub bl_idname: &'static str,
    pub location: (f32, f32),
    /// (from this node's output index, description of the destination)
    pub connects_output_to: (usize, String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodePlan {
    pub target_node: String,
    pub inserted: Vec<PlannedNode>,
    /// Warning text when no free input exists (node is then skipped).
    pub warning: Option<String>,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_type: &str, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library
        && POLL_TREE_TYPES.contains(&tree_type) && selected >= 1
}

/// First enabled, unlinked input, plus its 1-based count among enabled
/// inputs (upstream counts enabled inputs up to and including it).
/// `None` when every enabled input is linked (or none is enabled and
/// the loop never breaks, which upstream also reports as no free input
/// unless there are no inputs at all, handled by the caller).
pub fn first_free_input(node: &Node) -> Option<(usize, usize)> {
    let mut input_index = 0usize;
    for (i, socket) in node.inputs.iter().enumerate() {
        if socket.enabled {
            input_index += 1;
            if !socket.is_linked { return Some((i, input_index)); }
        }
    }
    None
}

/// Mirror of `execute` for one selected node. Widths of created nodes
/// are supplied by the caller (`image_width`, `mapping_width`,
/// `tex_coord_width`) since bpy assigns them. The target node is
/// deselected and a created image texture becomes active upstream.
pub fn plan_for_node(node: &Node, add_mapping: bool, texture_types: &[&str],
                     widths: (f32, f32, f32)) -> Option<NodePlan> {
    if node.inputs.is_empty() { return None; }
    let (target_idx, input_index) = match first_free_input(node) {
        Some(v) => v,
        None => return Some(NodePlan { target_node: node.name.clone(), inserted: Vec::new(),
            warning: Some(format!("No free inputs for node {}", node.name)) }),
    };
    let locx = node.location.0;
    let locy = node.location.1 - input_index as f32 * PADDING;
    let is_texture = texture_types.contains(&node.bl_idname.as_str());
    let use_environment = node.node_type == "BACKGROUND";
    let mut inserted = Vec::new();
    let mut x_offset = 0.0f32;
    let mut target_desc = format!("{}.{}", node.name, node.inputs[target_idx].name);
    if !is_texture {
        let kind = if use_environment { "ShaderNodeTexEnvironment" } else { "ShaderNodeTexImage" };
        x_offset += widths.0 + PADDING;
        inserted.push(PlannedNode { bl_idname: kind, location: (locx - x_offset, locy),
            connects_output_to: (0, target_desc.clone()) });
        target_desc = format!("{}.Vector", kind);
    }
    if is_texture || add_mapping {
        x_offset += widths.1 + PADDING;
        inserted.push(PlannedNode { bl_idname: "ShaderNodeMapping",
            location: (locx - x_offset, locy), connects_output_to: (0, target_desc) });
        x_offset += widths.2 + PADDING;
        let procedural = is_texture && node.node_type != "TEX_IMAGE";
        let generated = procedural || use_environment;
        inserted.push(PlannedNode { bl_idname: "ShaderNodeTexCoord",
            location: (locx - x_offset, locy),
            connects_output_to: (if generated { 0 } else { 2 }, "ShaderNodeMapping.Vector".into()) });
    }
    Some(NodePlan { target_node: node.name.clone(), inserted, warning: None })
}

/// Mirror of `execute` over the whole selection; always `FINISHED`.
pub fn execute(nodes: &[Node], add_mapping: bool, texture_types: &[&str],
               widths: (f32, f32, f32)) -> Vec<NodePlan> {
    nodes.iter().filter(|n| n.select)
        .filter_map(|n| plan_for_node(n, add_mapping, texture_types, widths)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(bl: &str, ty: &str) -> Node {
        Node { name: "N".into(), node_type: ty.into(), bl_idname: bl.into(), select: true,
            location: (300.0, 0.0), width: 150.0,
            inputs: vec![InputSocket { name: "Vector".into(), enabled: true, is_linked: false }] }
    }
    #[test]
    fn shader_gets_image_mapping_and_uv_coords() {
        let plan = plan_for_node(&node("ShaderNodeBsdfPrincipled", "BSDF_PRINCIPLED"),
            true, &["ShaderNodeTexImage"], (240.0, 140.0, 140.0)).unwrap();
        let kinds: Vec<_> = plan.inserted.iter().map(|n| n.bl_idname).collect();
        assert_eq!(kinds, ["ShaderNodeTexImage", "ShaderNodeMapping", "ShaderNodeTexCoord"]);
        assert_eq!(plan.inserted[2].connects_output_to.0, 2);
    }
    #[test]
    fn procedural_texture_uses_generated_coords() {
        let plan = plan_for_node(&node("ShaderNodeTexNoise", "TEX_NOISE"),
            false, &["ShaderNodeTexNoise"], (240.0, 140.0, 140.0)).unwrap();
        assert_eq!(plan.inserted.len(), 2);
        assert_eq!(plan.inserted[1].connects_output_to.0, 0);
    }
}
