//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/reload_images.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_reload_images";
pub const BL_LABEL: &str = "Reload Images";
pub const BL_DESCRIPTION: &str = "Update all the image nodes to match their files on disk";
pub const POLL_TREE_TYPES: &[&str] =
    &["ShaderNodeTree", "CompositorNodeTree", "TextureNodeTree", "GeometryNodeTree"];
/// Node types carrying an `image` attribute directly.
pub const IMAGE_NODE_TYPES: &[&str] = &[
    "CompositorNodeImage", "GeometryNodeInputImage", "ShaderNodeTexEnvironment",
    "ShaderNodeTexImage", "TextureNodeImage",
];
/// Geometry node types whose image sockets are inspected.
pub const SOCKET_IMAGE_NODE_TYPES: &[&str] = &[
    "GeometryNodeGroup", "GeometryNodeImageInfo", "GeometryNodeImageTexture",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub bl_idname: String,
    /// Direct image name, when set.
    pub image: Option<String>,
    /// Legacy texture node: (texture type, image name).
    pub texture: Option<(String, Option<String>)>,
    /// Input sockets: (socket bl_idname, default image name).
    pub input_sockets: Vec<(String, Option<String>)>,
}

/// Modifier image values for geometry group interface inputs:
/// (object, modifier is NODES with this group, interface id, image).
#[derive(Debug, Clone, PartialEq)]
pub struct ModifierImage {
    pub is_nodes_modifier_for_tree: bool,
    pub interface_id: String,
    pub image: Option<String>,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, tree_type: &str)
    -> bool {
    is_node_editor && has_tree && !tree_is_library && POLL_TREE_TYPES.contains(&tree_type)
}

/// Collect the unique image names to reload, in first-seen order
/// (upstream uses a set). `interface_image_input_ids` are the geometry
/// tree interface sockets of image type with INPUT direction.
pub fn collect_images(nodes: &[Node], edit_tree_is_geometry: bool,
                      interface_image_input_ids: &[String],
                      modifier_images: &[ModifierImage]) -> Vec<String> {
    let mut images: Vec<String> = Vec::new();
    let mut push = |name: &str, images: &mut Vec<String>| {
        if !images.iter().any(|n| n == name) { images.push(name.to_string()); }
    };
    for node in nodes {
        if node.bl_idname == "TextureNodeTexture" {
            if let Some((texture_type, Some(image))) = &node.texture {
                if texture_type == "IMAGE" { push(image, &mut images); }
            }
        } else if IMAGE_NODE_TYPES.contains(&node.bl_idname.as_str()) {
            if let Some(image) = &node.image { push(image, &mut images); }
        } else if SOCKET_IMAGE_NODE_TYPES.contains(&node.bl_idname.as_str()) {
            for (socket_type, default) in &node.input_sockets {
                if socket_type == "NodeSocketImage" {
                    if let Some(image) = default { push(image, &mut images); }
                }
            }
        }
    }
    if edit_tree_is_geometry && !interface_image_input_ids.is_empty() {
        for entry in modifier_images {
            if entry.is_nodes_modifier_for_tree
                && interface_image_input_ids.contains(&entry.interface_id) {
                if let Some(image) = &entry.image { push(image, &mut images); }
            }
        }
    }
    images
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Reload each image, force update, refresh the tree interface.
    Finished { images: Vec<String>, info: String },
    /// Warning "No images found to reload in this node tree".
    Cancelled,
}

pub fn execute(nodes: &[Node], edit_tree_is_geometry: bool,
               interface_image_input_ids: &[String],
               modifier_images: &[ModifierImage]) -> Outcome {
    let images = collect_images(nodes, edit_tree_is_geometry,
        interface_image_input_ids, modifier_images);
    if images.is_empty() { return Outcome::Cancelled; }
    let info = format!("Reloaded {} image(s)", images.len());
    Outcome::Finished { images, info }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(bl: &str, image: Option<&str>) -> Node {
        Node { bl_idname: bl.into(), image: image.map(|s| s.to_string()),
            texture: None, input_sockets: vec![] }
    }
    #[test]
    fn dedupes_and_counts() {
        let nodes = vec![node("ShaderNodeTexImage", Some("a.png")),
                         node("ShaderNodeTexEnvironment", Some("a.png")),
                         node("ShaderNodeMath", Some("b.png"))];
        match execute(&nodes, false, &[], &[]) {
            Outcome::Finished { images, info } => {
                assert_eq!(images, vec!["a.png".to_string()]);
                assert_eq!(info, "Reloaded 1 image(s)");
            }
            Outcome::Cancelled => panic!("expected reload"),
        }
    }
}
