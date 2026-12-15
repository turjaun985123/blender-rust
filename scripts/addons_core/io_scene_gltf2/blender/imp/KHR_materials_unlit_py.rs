//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_unlit import: Emission + LightPath-trick node
//! graph, modelled as a node/link plan with exact node types,
//! locations and socket wiring; bpy node creation is the omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/KHR_materials_unlit.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node creation omitted (full node/link/location plan and socket-info registration modelled as data)";

/// One planned node.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedNode {
    pub id: &'static str,
    pub node_type: &'static str,
    pub location: (i32, i32),
}

/// One planned link.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedLink {
    pub from: (&'static str, &'static str),
    pub to: (&'static str, &'static str),
}

/// The complete unlit graph plan.
#[derive(Debug, Clone, PartialEq)]
pub struct UnlitGraph {
    pub nodes: Vec<PlannedNode>,
    pub links: Vec<PlannedLink>,
    /// socket_infos registrations: key -> (node, socket).
    pub socket_infos: Vec<(&'static str, &'static str, &'static str)>,
    pub base_color_location: (i32, i32),
    pub has_alpha_socket: bool,
}

/// `unlit(...)` plan. Opaque: single Mix to output. Otherwise a
/// second Mix-with-Transparent carries alpha.
pub fn unlit_graph(is_opaque: bool) -> UnlitGraph {
    let mut nodes = vec![
        PlannedNode { id: "emission", node_type: "ShaderNodeEmission", location: (10, 126) },
        PlannedNode { id: "lightpath", node_type: "ShaderNodeLightPath", location: (10, 600) },
        PlannedNode { id: "transparent", node_type: "ShaderNodeBsdfTransparent", location: (10, 240) },
        PlannedNode { id: "mix", node_type: "ShaderNodeMixShader", location: (260, 320) },
    ];
    let mut links = vec![
        PlannedLink { from: ("lightpath", "Is Camera Ray"), to: ("mix", "Fac") },
        PlannedLink { from: ("transparent", "0"), to: ("mix", "1") },
        PlannedLink { from: ("emission", "0"), to: ("mix", "2") },
    ];
    let mut socket_infos = vec![("rgb_socket", "emission", "Color")];
    if is_opaque {
        nodes.push(PlannedNode {
            id: "output",
            node_type: "ShaderNodeOutputMaterial",
            location: (490, 290),
        });
        links.push(PlannedLink { from: ("mix", "0"), to: ("output", "0") });
    } else {
        nodes.push(PlannedNode {
            id: "mix2",
            node_type: "ShaderNodeMixShader",
            location: (490, -50),
        });
        nodes.push(PlannedNode {
            id: "output",
            node_type: "ShaderNodeOutputMaterial",
            location: (700, -70),
        });
        links.push(PlannedLink { from: ("transparent", "0"), to: ("mix2", "1") });
        links.push(PlannedLink { from: ("mix", "0"), to: ("mix2", "2") });
        links.push(PlannedLink { from: ("mix2", "0"), to: ("output", "0") });
        socket_infos.push(("alpha_socket", "mix2", "Fac"));
    }
    UnlitGraph {
        nodes,
        links,
        socket_infos,
        base_color_location: (-200, 380),
        has_alpha_socket: !is_opaque,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_vs_alpha_graph() {
        assert_eq!(unlit_graph(true).nodes.len(), 5);
        let g = unlit_graph(false);
        assert_eq!(g.nodes.len(), 6);
        assert!(g.has_alpha_socket);
        assert_eq!(g.socket_infos.len(), 2);
    }
}
