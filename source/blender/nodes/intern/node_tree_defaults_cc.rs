//! Rust port of `source/blender/nodes/intern/node_tree_defaults.cc`: default shader/compositor node trees.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_tree_defaults.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: ID/material/world datablocks represented by tree-spec records";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType { Material, World, Light, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Volume, PointCloudGsplat, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialDefault { Surface, Volume, Gsplat }

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultNode {
    pub idname: &'static str,
    pub location: [f32; 2],
    pub width: f32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultLink {
    pub from_node: usize, pub from_socket: &'static str,
    pub to_node: usize, pub to_socket: &'static str,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultTree {
    pub name: &'static str,
    pub nodes: Vec<DefaultNode>,
    pub links: Vec<DefaultLink>,
    pub active_node: Option<usize>,
    pub interface_inputs: Vec<(&'static str, &'static str)>,
    pub interface_outputs: Vec<(&'static str, &'static str)>,
    /// Color copied into the shader node's Color socket (world horizon color).
    pub color_default: Option<[f32; 3]>,
    pub material_default: Option<MaterialDefault>,
    pub error: Option<&'static str>,
}
impl Default for DefaultTree {
    fn default() -> Self { Self { name: "", nodes: Vec::new(), links: Vec::new(),
        active_node: None, interface_inputs: Vec::new(), interface_outputs: Vec::new(),
        color_default: None, material_default: None, error: None } }
}

/// Which default material tree a material gets, based on the active object.
pub fn material_default_for(object: Option<ObjectType>) -> MaterialDefault {
    match object {
        Some(ObjectType::Volume) => MaterialDefault::Volume,
        Some(ObjectType::PointCloudGsplat) => MaterialDefault::Gsplat,
        _ => MaterialDefault::Surface,
    }
}

/// `node_tree_shader_default` as a spec: material copies a default tree;
/// world gets Background->Output, light gets Emission->Output, both at
/// (-200,100)/(200,100) with the output active.
pub fn node_tree_shader_default(id_type: IdType, active_object: Option<ObjectType>,
    world_horizon_color: [f32; 3]) -> DefaultTree {
    match id_type {
        IdType::Material => DefaultTree {
            name: "Shader Nodetree",
            material_default: Some(material_default_for(active_object)),
            ..Default::default() },
        IdType::World | IdType::Light => {
            let (shader, shader_out, output) = if id_type == IdType::World {
                ("ShaderNodeBackground", "Background", "ShaderNodeOutputWorld")
            } else {
                ("ShaderNodeEmission", "Emission", "ShaderNodeOutputLight")
            };
            DefaultTree {
                name: "Shader Nodetree",
                nodes: vec![
                    DefaultNode { idname: shader, location: [-200.0, 100.0], width: 0.0 },
                    DefaultNode { idname: output, location: [200.0, 100.0], width: 0.0 },
                ],
                links: vec![DefaultLink { from_node: 0, from_socket: shader_out,
                                           to_node: 1, to_socket: "Surface" }],
                active_node: Some(1),
                color_default: if id_type == IdType::World { Some(world_horizon_color) } else { None },
                ..Default::default()
            }
        }
        IdType::Other => DefaultTree {
            error: Some("node_tree_shader_default() called on wrong ID type."),
            ..Default::default() },
    }
}

/// `node_tree_composit_default_init`: Image color in/out interface, group
/// input at (-150-width,100) linked to group output at (200,100), input active.
pub fn node_tree_composit_default_init(group_input_width: f32) -> DefaultTree {
    DefaultTree {
        name: "",
        interface_inputs: vec![("Image", "NodeSocketColor")],
        interface_outputs: vec![("Image", "NodeSocketColor")],
        nodes: vec![
            DefaultNode { idname: "NodeGroupOutput", location: [200.0, 100.0], width: 0.0 },
            DefaultNode { idname: "NodeGroupInput",
                          location: [-150.0 - group_input_width, 100.0], width: group_input_width },
        ],
        links: vec![DefaultLink { from_node: 1, from_socket: "Image",
                                   to_node: 0, to_socket: "Image" }],
        active_node: Some(1),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        assert_eq!(material_default_for(Some(ObjectType::Volume)), MaterialDefault::Volume);
        assert_eq!(material_default_for(Some(ObjectType::PointCloudGsplat)), MaterialDefault::Gsplat);
        assert_eq!(material_default_for(None), MaterialDefault::Surface);
        let w = node_tree_shader_default(IdType::World, None, [0.1, 0.2, 0.3]);
        assert_eq!(w.nodes[0].location, [-200.0, 100.0]);
        assert_eq!(w.links[0].from_socket, "Background");
        assert_eq!(w.color_default, Some([0.1, 0.2, 0.3]));
        let l = node_tree_shader_default(IdType::Light, None, [0.0; 3]);
        assert_eq!(l.nodes[0].idname, "ShaderNodeEmission");
        assert!(node_tree_shader_default(IdType::Other, None, [0.0; 3]).error.is_some());
        let c = node_tree_composit_default_init(140.0);
        assert_eq!(c.nodes[1].location, [-290.0, 100.0]);
        assert_eq!(c.active_node, Some(1));
    }
}
