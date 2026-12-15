//! Node-graph construction and cleanup: constant/uniform/attribute/texture
//! links, function linking through a socket stack, uniform-attribute sets
//! (hash/compare/copy), tagging reachable nodes, pruning unused nodes and
//! baking uniforms into constants for the optimized variant.
//!
//! Graph data is fully mirrored on the CPU; shader text generation lives
//! with codegen and is recorded here only as link descriptors.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_node_graph.cc";
pub const ORIGINAL_LINES: u32 = 1352;
pub const STATUS: &str = "written-partial: bNode socket lookup and material-library function bodies are stand-in descriptors";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuType { None, Float, Vec2, Vec3, Vec4, Mat4, Int, Bool, Closure }
impl GpuType {
    pub fn components(self) -> usize {
        match self { Self::None => 0, Self::Float | Self::Int | Self::Bool => 1,
            Self::Vec2 => 2, Self::Vec3 => 3, Self::Vec4 | Self::Closure => 4,
            Self::Mat4 => 16 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ConstantData {
    Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Int(i32), Bool(bool),
}
impl ConstantData {
    pub fn float_span(&self) -> Vec<f32> {
        match self { Self::Float(v) => vec![*v], Self::Vec2(v) => v.to_vec(),
            Self::Vec3(v) => v.to_vec(), Self::Vec4(v) => v.to_vec(),
            Self::Int(v) => vec![*v as f32],
            Self::Bool(v) => vec![if *v { 1.0 } else { 0.0 }] }
    }
    pub fn int_span(&self) -> Vec<i32> {
        match self { Self::Int(v) => vec![*v], Self::Bool(v) => vec![*v as i32],
            other => other.float_span().iter().map(|v| *v as i32).collect() }
    }
    pub fn to_bool(&self) -> bool {
        self.float_span().first().map(|v| *v != 0.0).unwrap_or(false)
    }
    pub fn ty(&self) -> GpuType {
        match self { Self::Float(_) => GpuType::Float, Self::Vec2(_) => GpuType::Vec2,
            Self::Vec3(_) => GpuType::Vec3, Self::Vec4(_) => GpuType::Vec4,
            Self::Int(_) => GpuType::Int, Self::Bool(_) => GpuType::Bool }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkType { None, Attr, UniformAttr, LayerAttr, ColorBand, Constant, Image,
    ImageTiled, ImageTiledMapping, ImageSky, Output, Uniform, DifferentiateFloatFn,
    ShadingData, KernelGlobals }

#[derive(Clone, Debug)]
pub struct NodeLink {
    pub link_type: LinkType,
    pub users: i32,
    pub data: Option<ConstantData>,
    pub output_node: Option<usize>,
    pub name: String,
    pub filter_width: f32,
}
impl NodeLink {
    fn new(link_type: LinkType) -> Self {
        Self { link_type, users: 0, data: None, output_node: None,
            name: String::new(), filter_width: 0.0 }
    }
}

#[derive(Clone, Debug)]
pub struct NodeInput {
    pub ty: GpuType,
    pub link: Option<usize>,
    pub is_zone_io: bool,
}
#[derive(Clone, Debug)]
pub struct NodeOutput {
    pub ty: GpuType,
    pub link: Option<usize>,
    pub is_zone_io: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: String,
    pub tag: u32,
    pub inputs: Vec<NodeInput>,
    pub outputs: Vec<NodeOutput>,
    pub zone_index: i32,
    pub is_zone_end: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniformAttr { pub name: String, pub use_dupli: bool }
#[derive(Clone, Debug, Default)]
pub struct UniformAttrList { pub attrs: Vec<UniformAttr> }
impl UniformAttrList {
    pub fn hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for attr in &self.attrs {
            for byte in attr.name.bytes().chain([attr.use_dupli as u8]) {
                hash ^= byte as u64;
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        }
        hash
    }
    pub fn equals(&self, other: &Self) -> bool { self.attrs == other.attrs }
    pub fn copy_from(&mut self, src: &Self) { self.attrs = src.attrs.clone(); }
    pub fn free(&mut self) { self.attrs.clear(); }
    pub fn sort(&mut self) {
        self.attrs.sort_by(|a, b| a.name.cmp(&b.name)
            .then(a.use_dupli.cmp(&b.use_dupli)));
    }
    pub fn add(&mut self, name: &str, use_dupli: bool) -> usize {
        if let Some(pos) = self.attrs.iter()
            .position(|a| a.name == name && a.use_dupli == use_dupli) {
            return pos;
        }
        self.attrs.push(UniformAttr { name: name.into(), use_dupli });
        self.attrs.len() - 1
    }
}

#[derive(Clone, Debug, Default)]
pub struct MaterialAttribute { pub name: String, pub input_name: String, pub ty: GpuType }
impl Default for GpuType { fn default() -> Self { Self::None } }
#[derive(Clone, Debug, Default)]
pub struct MaterialTexture {
    pub name: String, pub sampler_name: String, pub image_user: i32, pub is_sky: bool,
}

#[derive(Debug, Default)]
pub struct NodeGraph {
    pub nodes: Vec<Node>,
    pub links: Vec<NodeLink>,
    pub outlink_surface: Option<usize>,
    pub outlink_volume: Option<usize>,
    pub outlink_displacement: Option<usize>,
    pub outlink_thickness: Option<usize>,
    pub outlink_aovs: Vec<(i32, usize)>,
    pub material_functions: Vec<(String, usize)>,
    pub attributes: Vec<MaterialAttribute>,
    pub textures: Vec<MaterialTexture>,
    pub uniform_attrs: UniformAttrList,
    pub layer_attrs: Vec<String>,
}
impl NodeGraph {
    pub fn new() -> Self { Self::default() }
    fn link_create(&mut self, link: NodeLink) -> usize {
        self.links.push(link);
        self.links.len() - 1
    }
    pub fn link_free(&mut self, link: usize) {
        if let Some(link) = self.links.get_mut(link) {
            link.users -= 1;
            if link.users <= 0 { link.link_type = LinkType::None; }
        }
    }
    pub fn node_create(&mut self, name: &str) -> usize {
        self.nodes.push(Node { name: name.into(), ..Default::default() });
        self.nodes.len() - 1
    }
    pub fn node_input_link(&mut self, node: usize, link: usize, ty: GpuType) {
        if let Some(node) = self.nodes.get_mut(node) {
            node.inputs.push(NodeInput { ty, link: Some(link), is_zone_io: false });
        }
        if let Some(link) = self.links.get_mut(link) { link.users += 1; }
    }
    pub fn node_output(&mut self, node: usize, ty: GpuType) -> usize {
        let mut link = NodeLink::new(LinkType::Output);
        link.output_node = Some(node);
        let link_id = self.link_create(link);
        if let Some(node) = self.nodes.get_mut(node) {
            node.outputs.push(NodeOutput { ty, link: Some(link_id), is_zone_io: false });
        }
        link_id
    }

    pub fn shading_data(&mut self) -> usize {
        self.link_create(NodeLink::new(LinkType::ShadingData))
    }
    pub fn kernel_globals(&mut self) -> usize {
        self.link_create(NodeLink::new(LinkType::KernelGlobals))
    }
    pub fn constant(&mut self, data: ConstantData) -> usize {
        let mut link = NodeLink::new(LinkType::Constant);
        link.data = Some(data);
        self.link_create(link)
    }
    pub fn uniform(&mut self, data: ConstantData) -> usize {
        let mut link = NodeLink::new(LinkType::Uniform);
        link.data = Some(data);
        self.link_create(link)
    }
    pub fn uniform_set_function(ty: GpuType) -> &'static str {
        match ty { GpuType::Float => "set_value", GpuType::Vec3 => "set_rgb",
            GpuType::Vec4 => "set_rgba", _ => "set_value" }
    }
    pub fn differentiate_float_function(&mut self, name: &str, filter_width: f32) -> usize {
        let mut link = NodeLink::new(LinkType::DifferentiateFloatFn);
        link.name = name.into();
        link.filter_width = filter_width;
        self.link_create(link)
    }

    fn attr_prefix(ty: GpuType) -> char {
        match ty { GpuType::Float => 'f', GpuType::Vec2 => 'v',
            GpuType::Vec3 | GpuType::Vec4 => 'c', _ => 'a' }
    }
    pub fn add_attribute(&mut self, name: &str, ty: GpuType) -> usize {
        if let Some(pos) = self.attributes.iter().position(|a| a.name == name) {
            return pos;
        }
        let input_name = format!("{}{}", Self::attr_prefix(ty), name);
        self.attributes.push(MaterialAttribute {
            name: name.into(), input_name, ty });
        self.attributes.len() - 1
    }
    pub fn attribute(&mut self, name: &str, ty: GpuType) -> usize {
        self.add_attribute(name, ty);
        let mut link = NodeLink::new(LinkType::Attr);
        link.name = name.into();
        self.link_create(link)
    }
    pub fn attribute_default_color(&mut self) -> usize {
        self.attribute("color", GpuType::Vec4)
    }
    pub fn attribute_hair_length(&mut self) -> usize {
        self.attribute("hair_length", GpuType::Float)
    }
    pub fn attribute_hair_intercept(&mut self) -> usize {
        self.attribute("hair_intercept", GpuType::Float)
    }
    pub fn attribute_with_default(&mut self, name: &str, ty: GpuType,
                                  _default: ConstantData) -> usize {
        self.attribute(name, ty)
    }
    pub fn add_uniform_attribute(&mut self, name: &str, use_dupli: bool) -> usize {
        self.uniform_attrs.add(name, use_dupli)
    }
    pub fn uniform_attribute(&mut self, name: &str, use_dupli: bool) -> usize {
        self.add_uniform_attribute(name, use_dupli);
        let mut link = NodeLink::new(LinkType::UniformAttr);
        link.name = name.into();
        self.link_create(link)
    }
    pub fn add_layer_attribute(&mut self, name: &str) -> usize {
        if let Some(pos) = self.layer_attrs.iter().position(|n| n == name) {
            return pos;
        }
        self.layer_attrs.push(name.into());
        self.layer_attrs.len() - 1
    }
    pub fn layer_attribute(&mut self, name: &str) -> usize {
        self.add_layer_attribute(name);
        let mut link = NodeLink::new(LinkType::LayerAttr);
        link.name = name.into();
        self.link_create(link)
    }
    pub fn finalize_uniform_attrs(&mut self) { self.uniform_attrs.sort(); }

    fn add_texture(&mut self, name: &str, image_user: i32, is_sky: bool) -> usize {
        if let Some(pos) = self.textures.iter()
            .position(|t| t.name == name && t.image_user == image_user) {
            return pos;
        }
        self.textures.push(MaterialTexture {
            name: name.into(), sampler_name: format!("tex_{}", self.textures.len()),
            image_user, is_sky });
        self.textures.len() - 1
    }
    pub fn image(&mut self, name: &str, image_user: i32) -> usize {
        self.add_texture(name, image_user, false);
        let mut link = NodeLink::new(LinkType::Image);
        link.name = name.into();
        self.link_create(link)
    }
    pub fn image_sky(&mut self, name: &str) -> usize {
        self.add_texture(name, 0, true);
        let mut link = NodeLink::new(LinkType::ImageSky);
        link.name = name.into();
        self.link_create(link)
    }
    pub fn image_tiled(&mut self, name: &str, image_user: i32) -> (usize, usize) {
        self.add_texture(name, image_user, false);
        let mut color = NodeLink::new(LinkType::ImageTiled);
        color.name = name.into();
        let color = self.link_create(color);
        let mut mapping = NodeLink::new(LinkType::ImageTiledMapping);
        mapping.name = name.into();
        let mapping = self.link_create(mapping);
        (color, mapping)
    }
    pub fn color_band(&mut self, _size: usize) -> usize {
        self.link_create(NodeLink::new(LinkType::ColorBand))
    }

    /// Link a library function: inputs come from the socket stack in
    /// reverse, outputs are pushed back onto it.
    pub fn link_function(&mut self, name: &str, input_types: &[GpuType],
                         output_types: &[GpuType], stack: &mut Vec<Option<usize>>)
                         -> bool {
        if stack.len() < input_types.len() { return false; }
        let node = self.node_create(name);
        let inputs: Vec<Option<usize>> =
            stack.split_off(stack.len() - input_types.len());
        for (link, ty) in inputs.into_iter().zip(input_types.iter()) {
            if let Some(link) = link {
                self.node_input_link(node, link, *ty);
            } else if let Some(node) = self.nodes.get_mut(node) {
                node.inputs.push(NodeInput { ty: *ty, link: None, is_zone_io: false });
            }
        }
        for ty in output_types {
            let link = self.node_output(node, *ty);
            stack.push(Some(link));
        }
        true
    }
    pub fn stack_link(&mut self, name: &str, inputs: &[GpuType], outputs: &[GpuType],
                      stack: &mut Vec<Option<usize>>) -> bool {
        self.link_function(name, inputs, outputs, stack)
    }

    pub fn nodes_tag(&mut self, start_link: Option<usize>, tag: u32) {
        let mut pending: Vec<usize> = start_link.into_iter().collect();
        let mut seen_links = HashSet::new();
        while let Some(link_id) = pending.pop() {
            if !seen_links.insert(link_id) { continue; }
            let Some(link) = self.links.get(link_id) else { continue };
            if let Some(node_id) = link.output_node {
                if let Some(node) = self.nodes.get_mut(node_id) {
                    if node.tag & tag != tag {
                        node.tag |= tag;
                        for input in &node.inputs {
                            if let Some(input_link) = input.link {
                                pending.push(input_link);
                            }
                        }
                    }
                }
            }
        }
    }
    fn tag_all_outputs(&mut self, tag: u32) {
        for link in [self.outlink_surface, self.outlink_volume,
                     self.outlink_displacement, self.outlink_thickness] {
            self.nodes_tag(link, tag);
        }
        for (_, link) in self.outlink_aovs.clone() {
            self.nodes_tag(Some(link), tag);
        }
        for (_, link) in self.material_functions.clone() {
            self.nodes_tag(Some(link), tag);
        }
    }
    pub fn prune_unused(&mut self) {
        for node in &mut self.nodes { node.tag = 0; }
        self.tag_all_outputs(1);
        self.nodes.retain(|node| node.tag & 1 != 0);
    }
    /// Bake uniform links into constants so the compiler can fold them.
    pub fn optimize(&mut self) {
        for link in &mut self.links {
            if link.link_type == LinkType::Uniform {
                link.link_type = LinkType::Constant;
            }
        }
    }
    pub fn free_nodes(&mut self) {
        self.nodes.clear();
        self.links.clear();
        self.outlink_surface = None;
        self.outlink_volume = None;
        self.outlink_displacement = None;
        self.outlink_thickness = None;
        self.outlink_aovs.clear();
        self.material_functions.clear();
    }
    pub fn free(&mut self) {
        self.free_nodes();
        self.attributes.clear();
        self.textures.clear();
        self.uniform_attrs.free();
        self.layer_attrs.clear();
    }
}

/// Socket stack lookup by identifier, mirroring node input/output access.
#[derive(Debug, Default)]
pub struct NodeStack {
    pub inputs: HashMap<String, Option<usize>>,
    pub outputs: HashMap<String, Option<usize>>,
}
impl NodeStack {
    pub fn get_input(&mut self, identifier: &str) -> &mut Option<usize> {
        self.inputs.entry(identifier.into()).or_insert(None)
    }
    pub fn get_output(&mut self, identifier: &str) -> &mut Option<usize> {
        self.outputs.entry(identifier.into()).or_insert(None)
    }
    pub fn get_input_link(&self, identifier: &str) -> Option<usize> {
        self.inputs.get(identifier).copied().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_prune_and_optimize() {
        let mut graph = NodeGraph::new();
        let constant = graph.uniform(ConstantData::Float(2.0));
        let mut stack = vec![Some(constant)];
        assert!(graph.link_function("add", &[GpuType::Float], &[GpuType::Closure],
                                    &mut stack));
        graph.outlink_surface = stack.pop().flatten();
        let orphan = graph.node_create("orphan");
        let _ = graph.node_output(orphan, GpuType::Float);
        graph.prune_unused();
        assert_eq!(graph.nodes.len(), 1);
        graph.optimize();
        assert_eq!(graph.links[constant].link_type, LinkType::Constant);
    }
    #[test]
    fn uniform_attr_set() {
        let mut list = UniformAttrList::default();
        list.add("b", false);
        list.add("a", false);
        list.add("a", false);
        assert_eq!(list.attrs.len(), 2);
        list.sort();
        assert_eq!(list.attrs[0].name, "a");
        let mut copy = UniformAttrList::default();
        copy.copy_from(&list);
        assert!(copy.equals(&list));
        assert_eq!(copy.hash(), list.hash());
    }
    #[test]
    fn attributes_dedupe() {
        let mut graph = NodeGraph::new();
        graph.attribute("uv", GpuType::Vec2);
        graph.attribute("uv", GpuType::Vec2);
        assert_eq!(graph.attributes.len(), 1);
        assert_eq!(graph.attributes[0].input_name, "vuv");
    }
}
