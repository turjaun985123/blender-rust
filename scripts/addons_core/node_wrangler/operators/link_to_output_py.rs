//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/link_to_output.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 89;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_link_out";
pub const BL_LABEL: &str = "Connect to Output";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const POLL_TREE_TYPES: &[&str] =
    &["ShaderNodeTree", "CompositorNodeTree", "TextureNodeTree", "GeometryNodeTree"];
/// Shader output node type per shader type.
pub const SHADER_OUTPUTS: &[(&str, &str)] = &[
    ("OBJECT", "ShaderNodeOutputMaterial"),
    ("WORLD", "ShaderNodeOutputWorld"),
    ("LINESTYLE", "ShaderNodeOutputLineStyle"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub socket_type: String,
    pub hide: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub bl_idname: String,
    pub is_active_output: Option<bool>,
    pub location: (f32, f32),
    pub width: f32,
    pub outputs: Vec<Socket>,
    pub inputs: Vec<Socket>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished {
        /// Existing output node name, or the type to create (placed at
        /// active.x + width + 80, active.y, after deselecting all).
        output_node: String,
        create_output_type: Option<String>,
        from_socket_index: usize,
        to_input_index: usize,
    },
    /// Geometry tree whose chosen output is not GEOMETRY.
    Cancelled,
}

pub fn is_visible_socket(socket: &Socket) -> bool {
    !socket.hide && socket.enabled && socket.socket_type != "CUSTOM"
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_type: &str, active_selected: bool, active_outputs: &[Socket]) -> bool {
    is_node_editor && has_tree && !tree_is_library
        && POLL_TREE_TYPES.contains(&tree_type) && active_selected
        && active_outputs.iter().any(is_visible_socket)
}

/// Output node type for a tree (and shader type for shader trees).
pub fn output_type(tree_type: &str, shader_type: &str) -> Option<&'static str> {
    match tree_type {
        "ShaderNodeTree" => SHADER_OUTPUTS.iter()
            .find(|(k, _)| *k == shader_type).map(|(_, v)| *v),
        "CompositorNodeTree" | "GeometryNodeTree" => Some("NodeGroupOutput"),
        "TextureNodeTree" => Some("TextureNodeOutput"),
        _ => None,
    }
}

/// Mirror of `execute`: find (or plan creation of) the active output
/// node, pick the first visible output, preferring one whose type
/// matches the output node's first input, route Volume/Displacement to
/// shader inputs 1/2, and force a viewport update upstream.
pub fn execute(tree_type: &str, shader_type: &str, active: &Node, nodes: &[Node])
    -> Outcome {
    let Some(wanted) = output_type(tree_type, shader_type) else {
        return Outcome::Cancelled;
    };
    let existing = nodes.iter().find(|n| n.bl_idname == wanted
        && n.is_active_output.unwrap_or(true));
    let (output_node, create, first_input_type) = match existing {
        Some(node) => (node.name.clone(), None,
            node.inputs.first().map(|s| s.socket_type.clone()).unwrap_or_default()),
        None => (wanted.to_string(), Some(wanted.to_string()),
            // A fresh output node's first input type is not knowable
            // without bpy; upstream reads it after creation.
            String::new()),
    };
    if active.outputs.is_empty() {
        return Outcome::Finished { output_node, create_output_type: create,
            from_socket_index: 0, to_input_index: 0 };
    }
    let mut output_index = active.outputs.iter().position(is_visible_socket).unwrap_or(0);
    for (i, socket) in active.outputs.iter().enumerate() {
        if socket.socket_type == first_input_type && is_visible_socket(socket) {
            output_index = i;
            break;
        }
    }
    let chosen = &active.outputs[output_index];
    let mut to_input_index = 0usize;
    if tree_type == "ShaderNodeTree" {
        if chosen.name == "Volume" { to_input_index = 1; }
        else if chosen.name == "Displacement" { to_input_index = 2; }
    } else if tree_type == "GeometryNodeTree" && chosen.socket_type != "GEOMETRY" {
        return Outcome::Cancelled;
    }
    Outcome::Finished { output_node, create_output_type: create,
        from_socket_index: output_index, to_input_index }
}

/// Placement of a newly created output node.
pub fn new_output_location(active: &Node) -> (f32, f32) {
    (active.location.0 + active.width + 80.0, active.location.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(name: &str, ty: &str) -> Socket {
        Socket { name: name.into(), socket_type: ty.into(), hide: false, enabled: true }
    }
    #[test]
    fn volume_routes_to_second_input() {
        let active = Node { name: "Vol".into(), bl_idname: "ShaderNodeVolumePrincipled".into(),
            is_active_output: None, location: (0.0, 0.0), width: 140.0,
            outputs: vec![sock("Volume", "SHADER")], inputs: vec![] };
        let out = Node { name: "Out".into(), bl_idname: "ShaderNodeOutputMaterial".into(),
            is_active_output: Some(true), location: (300.0, 0.0), width: 140.0,
            outputs: vec![], inputs: vec![sock("Surface", "SHADER")] };
        match execute("ShaderNodeTree", "OBJECT", &active, &[out]) {
            Outcome::Finished { to_input_index, .. } => assert_eq!(to_input_index, 1),
            Outcome::Cancelled => panic!("expected link"),
        }
    }
}
