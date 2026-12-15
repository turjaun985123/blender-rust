//! Rust equivalent of upstream `intern/cycles/scene/svm.h`.
//! SVM shader-manager/compiler declarations over self-contained graph
//! stand-ins (implementation in svm_cpp).
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/svm.h";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial: graph/scene types are stand-ins; opcode ids are a subset";

use std::collections::{HashMap, HashSet};
pub const SVM_STACK_SIZE: usize = 255;
pub const SVM_STACK_INVALID: i32 = 255;
pub const SVM_INPUT_STACK_OFFSET_MASK: u32 = 0x7fc0_0000;
pub const SVM_BUMP_EVAL_STATE_SIZE: i32 = 16;
pub type SvmStackOffset = i32;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Color, Vector, Normal, Point, Closure }
impl SocketType {
    pub fn stack_size(self) -> i32 {
        match self { SocketType::Float | SocketType::Int => 1,
            SocketType::Color | SocketType::Vector | SocketType::Normal | SocketType::Point => 3,
            SocketType::Closure => 0 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShaderType { Surface, Volume, Displacement, Bump }
impl ShaderType {
    pub fn output_input_name(self) -> &'static str {
        match self { ShaderType::Surface => "Surface", ShaderType::Volume => "Volume",
            ShaderType::Displacement => "Displacement", ShaderType::Bump => "Normal" }
    }
}
/// SVM opcode ids (subset; values are stand-ins for kernel node_types).
pub mod node_type {
    pub const END: i32 = 0;
    pub const VALUE_F: i32 = 1;
    pub const VALUE_V: i32 = 2;
    pub const JUMP_IF_ZERO: i32 = 3;
    pub const JUMP_IF_ONE: i32 = 4;
    pub const CLOSURE_BSDF: i32 = 5;
    pub const AOV_START: i32 = 6;
    pub const ENTER_BUMP_EVAL: i32 = 7;
    pub const LEAVE_BUMP_EVAL: i32 = 8;
    pub const SHADER_JUMP: i32 = 9;
    pub const GENERIC: i32 = 100;
    /// Derivative variant opcode: upstream maps via node_types_template;
    /// stand-in sets a high bit for types that have a derivative form.
    pub fn with_derivatives(t: i32) -> i32 {
        if t >= GENERIC { t | 0x4000 } else { t }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderInput {
    pub name: String, pub socket_type: SocketType,
    pub link: Option<(usize, usize)>, // (node id, output index)
    pub stack_offset: SvmStackOffset,
    pub default_float: f32, pub default_int: i32, pub default_float3: [f32; 3],
    pub constant_folded_in: bool,
}
impl ShaderInput {
    pub fn new(name: &str, t: SocketType) -> Self {
        Self { name: name.into(), socket_type: t, link: None,
            stack_offset: SVM_STACK_INVALID, default_float: 0.0, default_int: 0,
            default_float3: [0.0; 3], constant_folded_in: false }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderOutput {
    pub name: String, pub socket_type: SocketType,
    pub links: Vec<(usize, usize)>, // (node id, input index)
    pub stack_offset: SvmStackOffset,
}
impl ShaderOutput {
    pub fn new(name: &str, t: SocketType) -> Self {
        Self { name: name.into(), socket_type: t, links: Vec::new(), stack_offset: SVM_STACK_INVALID }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureKind { None, Bsdf, Mix, Add, Output, Aov }
#[derive(Clone, Debug)]
pub struct ShaderNode {
    pub id: usize, pub name: String, pub svm_type: i32,
    pub inputs: Vec<ShaderInput>, pub outputs: Vec<ShaderOutput>,
    pub need_derivatives: bool, pub has_spatial_varying: bool,
    pub has_attribute_dependency: bool, pub feature_raytrace: bool,
    pub closure: ClosureKind, pub added_to_svm: bool,
    pub aov_offset: i32, pub may_cache_miss: bool,
    /// Extra payload words emitted after the opcode (node parameters).
    pub payload: Vec<i32>,
}
impl ShaderNode {
    pub fn new(id: usize, name: &str, svm_type: i32) -> Self {
        Self { id, name: name.into(), svm_type, inputs: Vec::new(), outputs: Vec::new(),
            need_derivatives: false, has_spatial_varying: false,
            has_attribute_dependency: false, feature_raytrace: false,
            closure: ClosureKind::None, added_to_svm: false, aov_offset: -1,
            may_cache_miss: false, payload: Vec::new() }
    }
    pub fn input_index(&self, name: &str) -> Option<usize> {
        self.inputs.iter().position(|i| i.name == name)
    }
    pub fn output_index(&self, name: &str) -> Option<usize> {
        self.outputs.iter().position(|o| o.name == name)
    }
}
#[derive(Clone, Debug, Default)]
pub struct ShaderGraph { pub nodes: Vec<ShaderNode>, pub output_node: usize }
impl ShaderGraph {
    pub fn add_node(&mut self, mut node: ShaderNode) -> usize {
        node.id = self.nodes.len(); let id = node.id; self.nodes.push(node); id
    }
    /// Link producer output to consumer input, updating both sides.
    pub fn link(&mut self, from: (usize, usize), to: (usize, usize)) {
        self.nodes[to.0].inputs[to.1].link = Some(from);
        self.nodes[from.0].outputs[from.1].links.push(to);
    }
    pub fn reset_stack_offsets(&mut self) {
        for n in &mut self.nodes {
            n.added_to_svm = false;
            for i in &mut n.inputs { i.stack_offset = SVM_STACK_INVALID; }
            for o in &mut n.outputs { o.stack_offset = SVM_STACK_INVALID; }
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Shader {
    pub name: String, pub id: usize, pub graph: ShaderGraph,
    pub has_surface: bool, pub has_volume: bool, pub has_displacement: bool,
    pub has_bump_from_displacement: bool, pub reference_count: i32,
    pub has_surface_spatial_varying: bool, pub has_surface_raytrace: bool,
    pub has_volume_spatial_varying: bool, pub has_volume_attribute_dependency: bool,
    pub emission_sampling: bool, pub modified: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub num_svm_nodes: i32, pub peak_stack_usage: i32,
    pub time_generate_surface: f64, pub time_generate_bump: f64,
    pub time_generate_volume: f64, pub time_generate_displacement: f64,
    pub time_total: f64,
}
impl Summary {
    pub fn new() -> Self { Self::default() }
    pub fn full_report(&self) -> String {
        format!("Number of SVM nodes: {}\nPeak stack usage:    {}\nTime (in seconds):\nGenerate:            {}\n  Surface:           {}\n  Bump:              {}\n  Volume:            {}\n  Displacement:      {}\n",
            self.num_svm_nodes, self.peak_stack_usage,
            self.time_generate_surface + self.time_generate_bump
                + self.time_generate_volume + self.time_generate_displacement,
            self.time_generate_surface, self.time_generate_bump,
            self.time_generate_volume, self.time_generate_displacement)
    }
}
/// Stack-slot user counts.
#[derive(Clone, Debug)]
pub struct Stack { pub users: [i32; SVM_STACK_SIZE] }
impl Default for Stack { fn default() -> Self { Self { users: [0; SVM_STACK_SIZE] } } }
impl Stack {
    pub fn empty(&self) -> bool { self.users.iter().all(|&u| u == 0) }
    pub fn print(&self) -> String {
        let mut s = String::from("stack <");
        for u in self.users { s.push(if u != 0 { '*' } else { ' ' }); }
        s.push_str(">\n"); s
    }
}
#[derive(Debug, Default)]
pub struct CompilerState {
    pub nodes_done: HashSet<usize>, pub closure_done: HashSet<usize>,
    pub aov_nodes: HashSet<usize>, pub nodes_done_flag: Vec<bool>,
    pub node_feature_mask: u64,
}
impl CompilerState {
    pub fn new(graph: &ShaderGraph) -> Self {
        let max_id = graph.nodes.iter().map(|n| n.id).max().unwrap_or(0);
        Self { nodes_done_flag: vec![false; max_id + 1], ..Default::default() }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SvmInputInt { pub value: i32, pub offset: SvmStackOffset }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SvmInputFloat(pub u32);
impl SvmInputFloat {
    pub fn is_stack_offset(&self) -> bool { self.0 & SVM_INPUT_STACK_OFFSET_MASK == SVM_INPUT_STACK_OFFSET_MASK }
    pub fn stack_offset(&self) -> SvmStackOffset { (self.0 & !SVM_INPUT_STACK_OFFSET_MASK) as i32 }
    pub fn value(&self) -> f32 { f32::from_bits(self.0) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SvmInputFloat3(pub [SvmInputFloat; 3]);

/// Manager state: compiled node words for all shaders plus usage flags.
#[derive(Debug, Default)]
pub struct SvmShaderManager {
    pub svm_nodes: Vec<i32>,
    pub node_types_used: HashMap<i32, bool>,
    pub need_update: bool,
}
impl SvmShaderManager {
    pub fn new() -> Self { Self { need_update: true, ..Default::default() } }
    pub fn device_free(&mut self) { self.svm_nodes.clear(); }
}
/// Compiler fields mirroring upstream SVMCompiler.
#[derive(Debug)]
pub struct SvmCompiler {
    pub background: bool,
    pub current_svm_nodes: Vec<i32>,
    pub current_type: ShaderType,
    pub active_stack: Stack,
    pub max_stack_use: i32,
    pub mix_weight_offset: SvmStackOffset,
    pub bump_state_offset: SvmStackOffset,
    pub compile_failed: bool,
    pub attribute_ids: HashMap<String, u32>,
    pub node_types_used: HashMap<i32, bool>,
}
impl Default for SvmCompiler {
    fn default() -> Self { Self { background: false, current_svm_nodes: Vec::new(),
        current_type: ShaderType::Surface, active_stack: Stack::default(),
        max_stack_use: 0, mix_weight_offset: SVM_STACK_INVALID,
        bump_state_offset: SVM_STACK_INVALID, compile_failed: false,
        attribute_ids: HashMap::new(), node_types_used: HashMap::new() } }
}
impl SvmCompiler {
    pub fn closure_mix_weight_offset(&self) -> SvmStackOffset { self.mix_weight_offset }
    pub fn get_bump_state_offset(&self) -> SvmStackOffset { self.bump_state_offset }
    pub fn output_type(&self) -> ShaderType { self.current_type }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn summary_and_stack() {
        let s = Summary::new();
        assert!(s.full_report().contains("Peak stack usage:    0"));
        assert!(Stack::default().empty());
        assert_eq!(SocketType::Color.stack_size(), 3);
        assert_eq!(ShaderType::Bump.output_input_name(), "Normal");
    }
    #[test] fn graph_link() {
        let mut g = ShaderGraph::default();
        let mut a = ShaderNode::new(0, "value", node_type::GENERIC);
        a.outputs.push(ShaderOutput::new("Value", SocketType::Float));
        let mut b = ShaderNode::new(0, "out", node_type::GENERIC);
        b.inputs.push(ShaderInput::new("Surface", SocketType::Closure));
        let (a, b) = (g.add_node(a), g.add_node(b));
        g.link((a, 0), (b, 0));
        assert_eq!(g.nodes[b].inputs[0].link, Some((a, 0)));
    }
}
