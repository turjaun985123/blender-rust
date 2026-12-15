// Intermediate node-graph types for shader generation: nodes, links,
// inputs/outputs, data sources, tags, and the graph's requested
// attributes, textures and output links.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_node_graph.hh";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: graph mutation bodies live with the node-graph unit";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataSource {
    Output, Constant, Uniform, Attr, UniformAttr, LayerAttr, Struct, Tex,
    TexTiledMapping, FunctionCall, Cryptomatte, ThicknessMode, ShadingData,
    KernelGlobals,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeLinkType {
    None, Attr, UniformAttr, LayerAttr, ColorBand, Constant, Image, ImageTiled,
    ImageTiledMapping, ImageSky, Output, Uniform, DifferentiateFloatFn,
    ShadingData, KernelGlobals,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeTag(pub u32);
impl NodeTag {
    pub const NONE: Self = Self(0);
    pub const SURFACE: Self = Self(1 << 0);
    pub const VOLUME: Self = Self(1 << 1);
    pub const DISPLACEMENT: Self = Self(1 << 2);
    pub const THICKNESS: Self = Self(1 << 3);
    pub const AOV: Self = Self(1 << 4);
    pub const FUNCTION: Self = Self(1 << 5);
    pub const COMPOSITOR: Self = Self(1 << 6);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuType { #[default] None, Float, Vec2, Vec3, Vec4, Mat3, Mat4, Int, IVec2, IVec3, IVec4, Bool, Closure }
impl GpuType {
    pub fn components(self) -> usize {
        match self { Self::None => 0, Self::Float | Self::Int | Self::Bool => 1,
            Self::Vec2 | Self::IVec2 => 2, Self::Vec3 | Self::IVec3 => 3,
            Self::Vec4 | Self::IVec4 | Self::Closure => 4,
            Self::Mat3 => 9, Self::Mat4 => 16 }
    }
    pub fn is_float(self) -> bool {
        matches!(self, Self::Float | Self::Vec2 | Self::Vec3 | Self::Vec4
            | Self::Mat3 | Self::Mat4)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConstantData {
    Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Mat3([f32; 9]), Mat4([f32; 16]),
    Int(i32), IVec2([i32; 2]), IVec3([i32; 3]), IVec4([i32; 4]), Bool(bool),
}
impl ConstantData {
    pub fn float_span(&self) -> Vec<f32> {
        match self {
            Self::Float(v) => vec![*v],
            Self::Vec2(v) => v.to_vec(),
            Self::Vec3(v) => v.to_vec(),
            Self::Vec4(v) => v.to_vec(),
            Self::Mat3(v) => v.to_vec(),
            Self::Mat4(v) => v.to_vec(),
            Self::Int(v) => vec![*v as f32],
            Self::IVec2(v) => v.iter().map(|x| *x as f32).collect(),
            Self::IVec3(v) => v.iter().map(|x| *x as f32).collect(),
            Self::IVec4(v) => v.iter().map(|x| *x as f32).collect(),
            Self::Bool(v) => vec![if *v { 1.0 } else { 0.0 }],
        }
    }
    pub fn int_span(&self) -> Vec<i32> {
        match self {
            Self::Int(v) => vec![*v],
            Self::IVec2(v) => v.to_vec(),
            Self::IVec3(v) => v.to_vec(),
            Self::IVec4(v) => v.to_vec(),
            Self::Bool(v) => vec![*v as i32],
            other => other.float_span().iter().map(|v| *v as i32).collect(),
        }
    }
    pub fn to_bool(&self) -> bool {
        match self {
            Self::Bool(v) => *v,
            Self::Int(v) => *v != 0,
            other => other.float_span().first().map(|v| *v != 0.0).unwrap_or(false),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LinkId(pub usize);

#[derive(Clone, Debug)]
pub struct NodeLink {
    pub link_type: NodeLinkType,
    pub users: i32,
    pub data: Option<ConstantData>,
    pub output_node: Option<NodeId>,
    pub output_index: usize,
    pub name: String,
    pub filter_width: f32,
}
impl Default for NodeLink {
    fn default() -> Self {
        Self { link_type: NodeLinkType::None, users: 0, data: None,
            output_node: None, output_index: 0, name: String::new(), filter_width: 0.0 }
    }
}

#[derive(Clone, Debug)]
pub struct NodeOutput {
    pub node: NodeId,
    pub ty: GpuType,
    pub link: Option<LinkId>,
    pub id: i32,
    pub is_zone_io: bool,
    pub is_duplicate: bool,
}
#[derive(Clone, Debug)]
pub struct NodeInput {
    pub node: Option<NodeId>,
    pub ty: GpuType,
    pub link: Option<LinkId>,
    pub id: i32,
    pub source: DataSource,
    pub constant_data: Option<ConstantData>,
    pub name: String,
    pub is_zone_io: bool,
    pub is_duplicate: bool,
}
impl Default for NodeInput {
    fn default() -> Self {
        Self { node: None, ty: GpuType::None, link: None, id: 0,
            source: DataSource::Output, constant_data: None, name: String::new(),
            is_zone_io: false, is_duplicate: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: String,
    pub tag: NodeTag,
    pub inputs: Vec<NodeInput>,
    pub outputs: Vec<NodeOutput>,
    pub zone_index: i32,
    pub is_zone_end: bool,
}

#[derive(Clone, Debug)]
pub struct GraphOutputLink { pub hash: i32, pub outlink: Option<LinkId> }
#[derive(Clone, Debug)]
pub struct GraphFunctionLink { pub name: String, pub outlink: Option<LinkId> }

#[derive(Clone, Debug, Default)]
pub struct MaterialAttribute {
    pub name: String,
    pub ty: GpuType,
    pub is_default_color: bool,
}
#[derive(Clone, Debug, Default)]
pub struct MaterialTexture {
    pub name: String,
    pub sampler_name: String,
    pub tiled_mapping_name: String,
    pub is_sky: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniformAttr {
    pub name: String,
    pub use_dupli: bool,
}
#[derive(Clone, Debug, Default)]
pub struct LayerAttr { pub name: String }

#[derive(Debug, Default)]
pub struct NodeGraph {
    pub nodes: Vec<Node>,
    pub links: Vec<NodeLink>,
    pub outlink_surface: Option<LinkId>,
    pub outlink_volume: Option<LinkId>,
    pub outlink_displacement: Option<LinkId>,
    pub outlink_thickness: Option<LinkId>,
    pub outlink_aovs: Vec<GraphOutputLink>,
    pub material_functions: Vec<GraphFunctionLink>,
    pub outlink_compositor: Vec<GraphOutputLink>,
    pub attributes: Vec<MaterialAttribute>,
    pub textures: Vec<MaterialTexture>,
    pub uniform_attrs: Vec<UniformAttr>,
    pub layer_attrs: Vec<LayerAttr>,
}
impl NodeGraph {
    pub fn new() -> Self { Self::default() }
    pub fn add_node(&mut self, name: &str) -> NodeId {
        self.nodes.push(Node { name: name.into(), ..Default::default() });
        NodeId(self.nodes.len() - 1)
    }
    pub fn add_link(&mut self, link: NodeLink) -> LinkId {
        self.links.push(link);
        LinkId(self.links.len() - 1)
    }
    pub fn has_output(&self, tag: NodeTag) -> bool {
        if tag.contains(NodeTag::SURFACE) { return self.outlink_surface.is_some(); }
        if tag.contains(NodeTag::VOLUME) { return self.outlink_volume.is_some(); }
        if tag.contains(NodeTag::DISPLACEMENT) {
            return self.outlink_displacement.is_some();
        }
        if tag.contains(NodeTag::THICKNESS) { return self.outlink_thickness.is_some(); }
        if tag.contains(NodeTag::AOV) { return !self.outlink_aovs.is_empty(); }
        if tag.contains(NodeTag::FUNCTION) { return !self.material_functions.is_empty(); }
        if tag.contains(NodeTag::COMPOSITOR) { return !self.outlink_compositor.is_empty(); }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_and_constants() {
        let tag = NodeTag::SURFACE.union(NodeTag::AOV);
        assert!(tag.contains(NodeTag::SURFACE));
        assert!(!tag.contains(NodeTag::VOLUME));
        assert_eq!(ConstantData::Vec3([1.0, 2.0, 3.0]).float_span().len(), 3);
        assert!(ConstantData::Int(2).to_bool());
        assert!(!ConstantData::Bool(false).to_bool());
    }
    #[test]
    fn graph_outputs() {
        let mut graph = NodeGraph::new();
        let node = graph.add_node("closure");
        assert_eq!(node, NodeId(0));
        assert!(!graph.has_output(NodeTag::SURFACE));
        graph.outlink_surface = Some(graph.add_link(NodeLink::default()));
        assert!(graph.has_output(NodeTag::SURFACE));
    }
}
