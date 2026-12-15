//! Rust mirror of upstream `intern/cycles/scene/shader_graph.h`.
//!
//! Shader graph declaration surface: bump modes, special node types,
//! socket records, node record with capability flags, graph record and
//! id comparators. Links are indices (node id + socket index) instead
//! of pointers.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader_graph.h";
pub const ORIGINAL_LINES: u32 = 429;
pub const STATUS: &str = "written";

pub const SVM_STACK_INVALID: i32 = 255;
pub const KERNEL_FEATURE_NODE_BUMP: u64 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderBump { None = 0, Center = 1, Dx = 2, Dy = 3 }
impl Default for ShaderBump { fn default() -> Self { Self::None } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderNodeSpecialType {
    None = 0, Proxy = 1, Autoconvert = 2, Geometry = 3, Osl = 4,
    ImageSlot = 5, Closure = 6, CombineClosure = 7, Output = 8,
    Bump = 9, OutputAov = 10, LightPath = 11, SceneTime = 12,
}
impl Default for ShaderNodeSpecialType {
    fn default() -> Self { Self::None }
}

/// Socket value kinds (graph/node_type.h SocketType::Type subset used
/// by shader graphs; names match upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Undefined, Boolean, Float, Int, Uint, Uint64, Color, Vector, Point,
    Normal, Point2, String, Enum, Transform, Closure, Node,
    FloatArray, IntArray, ColorArray, VectorArray, PointArray,
    NormalArray, Point2Array, StringArray, TransformArray, BooleanArray,
    NodeArray,
}

/// Socket flags (graph/node_type.h values).
pub mod socket_flags {
    pub const LINKABLE: i32 = 1 << 0;
    pub const SVM_INTERNAL: i32 = 1 << 2;
    pub const OSL_INTERNAL: i32 = 1 << 3;
    pub const LINK_TEXTURE_GENERATED: i32 = 1 << 4;
    pub const LINK_TEXTURE_NORMAL: i32 = 1 << 5;
    pub const LINK_TEXTURE_UV: i32 = 1 << 6;
    pub const LINK_TEXTURE_INCOMING: i32 = 1 << 7;
    pub const LINK_INCOMING: i32 = 1 << 8;
    pub const LINK_NORMAL: i32 = 1 << 9;
    pub const LINK_POSITION: i32 = 1 << 10;
    pub const LINK_TANGENT: i32 = 1 << 11;
    pub const LINK_OSL_INITIALIZER: i32 = 1 << 12;
    pub const DEFAULT_LINK_MASK: i32 = (1 << 4) | (1 << 5) | (1 << 6)
        | (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 11);
}

/// One socket definition from a node type.
#[derive(Clone, Debug, PartialEq)]
pub struct SocketDef {
    pub name: String,
    pub ui_name: String,
    pub kind: SocketKind,
    pub flags: i32,
    pub default_float: f32,
    pub default_float3: [f32; 3],
    pub default_int: i32,
    pub default_string: String,
}
impl SocketDef {
    pub fn new(ui_name: &str, kind: SocketKind) -> Self {
        Self {
            name: ui_name.to_string(), ui_name: ui_name.to_string(), kind,
            flags: socket_flags::LINKABLE, default_float: 0.0,
            default_float3: [0.0; 3], default_int: 0,
            default_string: String::new(),
        }
    }
}

/// Link target: (node id, output socket index).
pub type OutputRef = (i32, usize);
/// Link source list entry: (node id, input socket index).
pub type InputRef = (i32, usize);

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderInput {
    pub socket: SocketDef,
    pub parent: i32,
    pub link: Option<OutputRef>,
    pub constant_folded_in: bool,
    pub stack_offset: i32,
    pub value_float: f32,
    pub value_float3: [f32; 3],
    pub value_int: i32,
}
impl ShaderInput {
    pub fn new(socket: SocketDef, parent: i32) -> Self {
        Self {
            value_float: socket.default_float,
            value_float3: socket.default_float3,
            value_int: socket.default_int,
            socket, parent, link: None, constant_folded_in: false,
            stack_offset: SVM_STACK_INVALID,
        }
    }
    pub fn name(&self) -> &str { &self.socket.ui_name }
    pub fn kind(&self) -> SocketKind { self.socket.kind }
    pub fn flags(&self) -> i32 { self.socket.flags }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderOutput {
    pub socket: SocketDef,
    pub parent: i32,
    pub links: Vec<InputRef>,
    pub stack_offset: i32,
}
impl ShaderOutput {
    pub fn new(socket: SocketDef, parent: i32) -> Self {
        Self { socket, parent, links: Vec::new(),
               stack_offset: SVM_STACK_INVALID }
    }
    pub fn name(&self) -> &str { &self.socket.ui_name }
    pub fn kind(&self) -> SocketKind { self.socket.kind }
}

/// Node capability answers (virtuals upstream, all default false).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeCapabilities {
    pub has_surface_emission: bool,
    pub has_surface_transparent: bool,
    pub has_surface_bssrdf: bool,
    pub has_dispersion: bool,
    pub has_bump: bool,
    pub has_bssrdf_bump: bool,
    pub has_spatial_varying: bool,
    pub has_attribute_dependency: bool,
    pub has_volume_support: bool,
    pub has_implicit_volume: bool,
    pub is_linear_operation: bool,
    pub is_texture_needing_derivatives: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderNode {
    pub id: i32,
    pub type_name: String,
    pub name: String,
    pub inputs: Vec<ShaderInput>,
    pub outputs: Vec<ShaderOutput>,
    /// Non-linkable socket values by socket name (settings).
    pub settings: Vec<(String, String)>,
    pub bump: ShaderBump,
    pub bump_filter_width: f32,
    pub special_type: ShaderNodeSpecialType,
    pub added_to_svm: bool,
    pub need_derivatives: bool,
    pub capabilities: NodeCapabilities,
    pub feature: u64,
    pub closure_type: i32,
    pub shader_node_type: i32,
    pub bytecode_hash: String,
}
impl Default for ShaderNode {
    fn default() -> Self {
        Self {
            id: -1, type_name: String::new(), name: String::new(),
            inputs: Vec::new(), outputs: Vec::new(), settings: Vec::new(),
            bump: ShaderBump::None, bump_filter_width: 0.0,
            special_type: ShaderNodeSpecialType::None, added_to_svm: false,
            need_derivatives: false, capabilities: NodeCapabilities::default(),
            feature: 0, closure_type: 0, shader_node_type: 0,
            bytecode_hash: String::new(),
        }
    }
}
impl ShaderNode {
    pub fn new(type_name: &str) -> Self {
        Self { type_name: type_name.to_string(),
               name: type_name.to_string(), ..Default::default() }
    }
    /// Create linkable inputs and all outputs from socket definitions.
    pub fn create_inputs_outputs(&mut self, inputs: &[SocketDef],
                                 outputs: &[SocketDef]) {
        self.inputs = inputs.iter()
            .filter(|s| s.flags & socket_flags::LINKABLE != 0)
            .map(|s| ShaderInput::new(s.clone(), self.id)).collect();
        self.outputs = outputs.iter()
            .map(|s| ShaderOutput::new(s.clone(), self.id)).collect();
    }
    pub fn input_index(&self, name: &str) -> Option<usize> {
        self.inputs.iter().position(|s| s.name() == name)
    }
    pub fn output_index(&self, name: &str) -> Option<usize> {
        self.outputs.iter().position(|s| s.name() == name)
    }
    pub fn get_feature(&self) -> u64 {
        if self.bump == ShaderBump::None {
            self.feature
        } else {
            self.feature | KERNEL_FEATURE_NODE_BUMP
        }
    }
}

/// Id ordering comparators (ShaderNodeSet/Map ordering upstream).
pub fn node_id_less(a: &ShaderNode, b: &ShaderNode) -> bool { a.id < b.id }
pub fn node_id_bool_less(a: (i32, bool), b: (i32, bool)) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderGraph {
    pub nodes: Vec<ShaderNode>,
    pub num_node_ids: usize,
    pub finalized: bool,
    pub simplified: bool,
    pub interior_medium_connected: bool,
    pub displacement_hash: String,
}
impl ShaderGraph {
    pub fn node_by_id(&self, id: i32) -> Option<&ShaderNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn output_node(&self) -> Option<&ShaderNode> { self.nodes.first() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_values() {
        assert_eq!(ShaderBump::Dy as i32, 3);
        assert_eq!(ShaderNodeSpecialType::SceneTime as i32, 12);
        assert_eq!(SVM_STACK_INVALID, 255);
        assert_eq!(socket_flags::LINKABLE, 1);
        assert_eq!(socket_flags::LINK_OSL_INITIALIZER, 1 << 12);
    }
    #[test]
    fn create_inputs_outputs_filters_unlinkable() {
        let mut node = ShaderNode::new("test");
        node.id = 3;
        let mut hidden = SocketDef::new("Hidden", SocketKind::Float);
        hidden.flags = 0;
        node.create_inputs_outputs(
            &[SocketDef::new("Color", SocketKind::Color), hidden],
            &[SocketDef::new("BSDF", SocketKind::Closure)]);
        assert_eq!(node.inputs.len(), 1);
        assert_eq!(node.outputs.len(), 1);
        assert_eq!(node.input_index("Color"), Some(0));
        assert_eq!(node.output_index("BSDF"), Some(0));
        assert_eq!(node.inputs[0].stack_offset, SVM_STACK_INVALID);
    }
    #[test]
    fn bump_feature_and_comparators() {
        let mut node = ShaderNode::new("x");
        assert_eq!(node.get_feature(), 0);
        node.bump = ShaderBump::Center;
        assert_eq!(node.get_feature(), KERNEL_FEATURE_NODE_BUMP);
        assert!(node_id_bool_less((1, false), (1, true)));
        assert!(!node_id_bool_less((2, false), (1, true)));
    }
}
