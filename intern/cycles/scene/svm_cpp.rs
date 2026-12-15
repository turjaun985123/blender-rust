//! Rust equivalent of upstream `intern/cycles/scene/svm.cpp`.
//! Shader-graph to SVM bytecode compiler: stack allocation, Sethi-Ullman
//! scheduling, closure-tree jumps, AOV handling, bump state, jump table.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/svm.cpp";
pub const ORIGINAL_LINES: u32 = 1311;
pub const STATUS: &str = "written-partial: per-node compile() bodies replaced by generic opcode+payload emission over graph stand-ins; derivative opcode mapping approximated; parallel shader compilation sequential";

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

#[derive(Debug)]
pub struct SvmCompiler {
    pub background: bool, pub current_svm_nodes: Vec<i32>,
    pub current_type: ShaderType, pub active_stack: Stack,
    pub max_stack_use: i32, pub mix_weight_offset: SvmStackOffset,
    pub bump_state_offset: SvmStackOffset, pub compile_failed: bool,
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
    pub fn new() -> Self { Self::default() }
    pub fn stack_size_type(t: SocketType) -> i32 { t.stack_size() }
    pub fn stack_size_input(&self, graph: &ShaderGraph, node: usize, input: usize) -> i32 {
        let base = graph.nodes[node].inputs[input].socket_type.stack_size();
        if graph.nodes[node].need_derivatives { base * 3 } else { base }
    }
    pub fn stack_size_output(&self, graph: &ShaderGraph, node: usize, output: usize) -> i32 {
        let base = graph.nodes[node].outputs[output].socket_type.stack_size();
        if graph.nodes[node].need_derivatives { base * 3 } else { base }
    }
    /// First-fit contiguous allocation; on exhaustion flags failure, returns 0.
    pub fn stack_find_offset(&mut self, size: i32) -> SvmStackOffset {
        if size == 0 { return SVM_STACK_INVALID; }
        let mut num_unused = 0i32;
        for i in 0..SVM_STACK_SIZE {
            if self.active_stack.users[i] != 0 { num_unused = 0; } else { num_unused += 1; }
            if num_unused == size {
                let offset = i as i32 + 1 - size;
                self.max_stack_use = self.max_stack_use.max(i as i32 + 1);
                for j in offset..=i as i32 { self.active_stack.users[j as usize] = 1; }
                return offset;
            }
        }
        self.compile_failed = true;
        0
    }
    pub fn stack_clear_offset(&mut self, size: i32, offset: SvmStackOffset) {
        for i in 0..size {
            let idx = (offset + i) as usize;
            if idx < SVM_STACK_SIZE { self.active_stack.users[idx] -= 1; }
        }
    }
    pub fn add_node(&mut self, t: i32) {
        self.node_types_used.insert(t, true);
        self.current_svm_nodes.push(t);
    }
    pub fn node_type(&self, node: Option<&ShaderNode>, t: i32, use_derivatives: bool) -> i32 {
        if (use_derivatives || node.map(|n| n.need_derivatives).unwrap_or(false))
            && self.current_type != ShaderType::Volume {
            node_type::with_derivatives(t)
        } else { t }
    }
    pub fn add_node_with_payload(&mut self, node: Option<&ShaderNode>, t: i32,
                                 payload: &[i32], use_derivatives: bool) {
        let resolved = self.node_type(node, t, use_derivatives);
        self.add_node(resolved);
        self.current_svm_nodes.extend_from_slice(payload);
    }
    pub fn add_node_data(&mut self, data: &[i32]) { self.current_svm_nodes.extend_from_slice(data); }
    pub fn add_node_data_float(&mut self, f: f32) { self.current_svm_nodes.push(f.to_bits() as i32); }
    pub fn add_node_data_float4(&mut self, f: [f32; 4]) {
        for v in f { self.add_node_data_float(v); }
    }
    pub fn add_value_node_float(&mut self, value: f32, offset: SvmStackOffset) {
        self.add_node(node_type::VALUE_F);
        self.add_node_data_float(value);
        self.current_svm_nodes.push(offset);
    }
    pub fn add_value_node_float3(&mut self, value: [f32; 3], offset: SvmStackOffset) {
        self.add_node(node_type::VALUE_V);
        self.current_svm_nodes.push(offset);
        for v in value { self.add_node_data_float(v); }
    }
    /// Assign (or reuse) a stack slot for an input; unlinked inputs get a
    /// value node loading their default.
    pub fn stack_assign_input(&mut self, graph: &mut ShaderGraph, node: usize, input: usize)
        -> SvmStackOffset
    {
        if graph.nodes[node].inputs[input].stack_offset != SVM_STACK_INVALID {
            return graph.nodes[node].inputs[input].stack_offset;
        }
        if let Some((pn, po)) = graph.nodes[node].inputs[input].link {
            let off = graph.nodes[pn].outputs[po].stack_offset;
            graph.nodes[node].inputs[input].stack_offset = off;
            return off;
        }
        let size = self.stack_size_input(graph, node, input);
        let offset = self.stack_find_offset(size);
        graph.nodes[node].inputs[input].stack_offset = offset;
        let inp = &graph.nodes[node].inputs[input];
        match inp.socket_type {
            SocketType::Float => { let v = inp.default_float; self.add_value_node_float(v, offset); }
            SocketType::Int => { let v = f32::from_bits(inp.default_int as u32);
                self.add_value_node_float(v, offset); }
            SocketType::Closure => {}
            _ => { let v = inp.default_float3; self.add_value_node_float3(v, offset); }
        }
        offset
    }
    pub fn stack_assign_output(&mut self, graph: &mut ShaderGraph, node: usize, output: usize)
        -> SvmStackOffset
    {
        if graph.nodes[node].outputs[output].stack_offset == SVM_STACK_INVALID {
            let size = self.stack_size_output(graph, node, output);
            let off = self.stack_find_offset(size);
            graph.nodes[node].outputs[output].stack_offset = off;
        }
        graph.nodes[node].outputs[output].stack_offset
    }
    pub fn input_int(&mut self, graph: &mut ShaderGraph, node: usize, name: &str) -> SvmInputInt {
        let idx = graph.nodes[node].input_index(name).expect("input_int: no such input");
        let value = graph.nodes[node].inputs[idx].default_int;
        let offset = if graph.nodes[node].inputs[idx].link.is_some() {
            self.stack_assign_input(graph, node, idx)
        } else { SVM_STACK_INVALID };
        SvmInputInt { value, offset }
    }
    pub fn input_float(&mut self, graph: &mut ShaderGraph, node: usize, name: &str) -> SvmInputFloat {
        let idx = graph.nodes[node].input_index(name).expect("input_float: no such input");
        if graph.nodes[node].inputs[idx].link.is_some() {
            let off = self.stack_assign_input(graph, node, idx);
            return SvmInputFloat(SVM_INPUT_STACK_OFFSET_MASK | off as u32);
        }
        let mut v = graph.nodes[node].inputs[idx].default_float;
        if !v.is_finite() { v = 0.0; }
        SvmInputFloat(v.to_bits())
    }
    pub fn input_float3(&mut self, graph: &mut ShaderGraph, node: usize, name: &str) -> SvmInputFloat3 {
        let idx = graph.nodes[node].input_index(name).expect("input_float3: no such input");
        if graph.nodes[node].inputs[idx].link.is_some() {
            let off = self.stack_assign_input(graph, node, idx);
            return SvmInputFloat3([SvmInputFloat(SVM_INPUT_STACK_OFFSET_MASK | off as u32),
                                   SvmInputFloat(0), SvmInputFloat(0)]);
        }
        let mut v = graph.nodes[node].inputs[idx].default_float3;
        if !v.iter().all(|x| x.is_finite()) { v = [0.0; 3]; }
        SvmInputFloat3([SvmInputFloat(v[0].to_bits()), SvmInputFloat(v[1].to_bits()),
                        SvmInputFloat(v[2].to_bits())])
    }
    pub fn input_float3_from_offset(&self, offset: SvmStackOffset) -> SvmInputFloat3 {
        SvmInputFloat3([SvmInputFloat(SVM_INPUT_STACK_OFFSET_MASK | offset as u32),
                        SvmInputFloat(0), SvmInputFloat(0)])
    }
    pub fn input_link(&mut self, graph: &mut ShaderGraph, node: usize, name: &str) -> SvmStackOffset {
        let idx = graph.nodes[node].input_index(name).expect("input_link: no such input");
        if graph.nodes[node].inputs[idx].link.is_some()
            || graph.nodes[node].inputs[idx].constant_folded_in {
            self.stack_assign_input(graph, node, idx)
        } else { SVM_STACK_INVALID }
    }
    pub fn output_by_name(&mut self, graph: &mut ShaderGraph, node: usize, name: &str) -> SvmStackOffset {
        let idx = graph.nodes[node].output_index(name).expect("output: no such output");
        self.output(graph, node, idx)
    }
    pub fn output(&mut self, graph: &mut ShaderGraph, node: usize, output: usize) -> SvmStackOffset {
        if graph.nodes[node].outputs[output].links.is_empty() { SVM_STACK_INVALID }
        else { self.stack_assign_output(graph, node, output) }
    }
    /// Alias an output onto the slot of the input feeding it (pass-through).
    pub fn stack_link(&mut self, graph: &mut ShaderGraph,
                      input: (usize, usize), output: (usize, usize)) {
        if graph.nodes[output.0].outputs[output.1].stack_offset != SVM_STACK_INVALID { return; }
        let (pn, po) = graph.nodes[input.0].inputs[input.1].link.expect("stack_link needs link");
        let off = graph.nodes[pn].outputs[po].stack_offset;
        graph.nodes[output.0].outputs[output.1].stack_offset = off;
        let size = self.stack_size_output(graph, output.0, output.1);
        for i in 0..size { self.active_stack.users[(off + i) as usize] += 1; }
    }
    pub fn is_sole_user(&self, graph: &ShaderGraph, node: usize,
                        producer: (usize, usize), done: &HashSet<usize>) -> bool {
        graph.nodes[producer.0].outputs[producer.1].links.iter()
            .all(|&(cn, _)| cn == node || done.contains(&cn))
    }
    pub fn stack_clear_users(&mut self, graph: &mut ShaderGraph, node: usize, done: &HashSet<usize>) {
        let links: Vec<Option<(usize, usize)>> =
            graph.nodes[node].inputs.iter().map(|i| i.link).collect();
        for link in links.into_iter().flatten() {
            let off = graph.nodes[link.0].outputs[link.1].stack_offset;
            if off != SVM_STACK_INVALID && self.is_sole_user(graph, node, link, done) {
                let size = self.stack_size_output(graph, link.0, link.1);
                self.stack_clear_offset(size, off);
                graph.nodes[link.0].outputs[link.1].stack_offset = SVM_STACK_INVALID;
                let consumers = graph.nodes[link.0].outputs[link.1].links.clone();
                for (cn, ci) in consumers {
                    graph.nodes[cn].inputs[ci].stack_offset = SVM_STACK_INVALID;
                }
            }
        }
    }
    pub fn stack_clear_temporary(&mut self, graph: &mut ShaderGraph, node: usize) {
        for idx in 0..graph.nodes[node].inputs.len() {
            let inp = &graph.nodes[node].inputs[idx];
            if inp.link.is_none() && inp.stack_offset != SVM_STACK_INVALID {
                let (size, off) = (self.stack_size_input(graph, node, idx), inp.stack_offset);
                self.stack_clear_offset(size, off);
                graph.nodes[node].inputs[idx].stack_offset = SVM_STACK_INVALID;
            }
        }
    }
    pub fn stack_zero_incomplete_derivatives(&mut self, graph: &ShaderGraph, node: usize) {
        if self.current_type == ShaderType::Volume { return; }
        let n = &graph.nodes[node];
        let incomplete = n.need_derivatives
            && node_type::with_derivatives(n.svm_type) == n.svm_type;
        if !incomplete { return; }
        for out in &n.outputs {
            if out.stack_offset == SVM_STACK_INVALID { continue; }
            match out.socket_type.stack_size() {
                3 => { self.add_value_node_float3([0.0; 3], out.stack_offset + 3);
                       self.add_value_node_float3([0.0; 3], out.stack_offset + 6); }
                1 => { self.add_value_node_float(0.0, out.stack_offset + 1);
                       self.add_value_node_float(0.0, out.stack_offset + 2); }
                _ => {}
            }
        }
    }
    pub fn attribute(&mut self, name: &str) -> u32 {
        let next = self.attribute_ids.len() as u32 + 1;
        *self.attribute_ids.entry(name.to_string()).or_insert(next)
    }
    pub fn attribute_standard(&mut self, name: &str) -> u32 {
        // Standard attributes share the id space in this stand-in.
        self.attribute(name)
    }
    pub fn find_dependencies(&self, graph: &ShaderGraph, deps: &mut HashSet<usize>,
                             done: &HashSet<usize>, input: (usize, usize), skip: Option<usize>) {
        if let Some((pn, _)) = graph.nodes[input.0].inputs[input.1].link {
            if !done.contains(&pn) && Some(pn) != skip && !deps.contains(&pn) {
                for idx in 0..graph.nodes[pn].inputs.len() {
                    self.find_dependencies(graph, deps, done, (pn, idx), skip);
                }
                deps.insert(pn);
            }
        }
    }
    pub fn stack_node_output_size(&self, graph: &ShaderGraph, node: usize) -> i32 {
        graph.nodes[node].outputs.iter().enumerate()
            .filter(|(_, o)| !o.links.is_empty() && o.stack_offset == SVM_STACK_INVALID)
            .map(|(i, _)| self.stack_size_output(graph, node, i)).sum()
    }
    /// Emit one node: opcode, payload, input offsets, output offsets.
    pub fn generate_node(&mut self, graph: &mut ShaderGraph, shader: &mut Shader,
                         node: usize, done: &HashSet<usize>) {
        // Resolve inputs first (defaults become value nodes).
        let mut words = Vec::new();
        for idx in 0..graph.nodes[node].inputs.len() {
            if graph.nodes[node].inputs[idx].socket_type != SocketType::Closure {
                words.push(self.stack_assign_input(graph, node, idx));
            }
        }
        let mut out_words = Vec::new();
        for idx in 0..graph.nodes[node].outputs.len() {
            out_words.push(self.output(graph, node, idx));
        }
        let (t, payload, deriv) = {
            let n = &graph.nodes[node];
            (n.svm_type, n.payload.clone(), n.need_derivatives)
        };
        let resolved = self.node_type(Some(&graph.nodes[node]), t, deriv);
        self.add_node(resolved);
        self.add_node_data(&payload);
        self.add_node_data(&words);
        self.add_node_data(&out_words);
        graph.nodes[node].added_to_svm = true;
        self.stack_zero_incomplete_derivatives(graph, node);
        self.stack_clear_users(graph, node, done);
        self.stack_clear_temporary(graph, node);
        let n = &graph.nodes[node];
        match self.current_type {
            ShaderType::Surface => {
                if n.has_spatial_varying { shader.has_surface_spatial_varying = true; }
                if n.feature_raytrace { shader.has_surface_raytrace = true; }
            }
            ShaderType::Volume => {
                if n.has_spatial_varying { shader.has_volume_spatial_varying = true; }
                if n.has_attribute_dependency { shader.has_volume_attribute_dependency = true; }
            }
            _ => {}
        }
    }
    /// Sethi-Ullman-scheduled generation of a node set.
    pub fn generate_svm_nodes(&mut self, graph: &mut ShaderGraph, shader: &mut Shader,
                              nodes: &HashSet<usize>, state: &mut CompilerState) {
        // Consumer counts within the set.
        let mut num_consumers: HashMap<usize, usize> = HashMap::new();
        for &node in nodes {
            if state.nodes_done_flag[node] { continue; }
            let mut consumers = HashSet::new();
            for out in &graph.nodes[node].outputs {
                for &(cn, _) in &out.links {
                    if !state.nodes_done_flag[cn] && nodes.contains(&cn) { consumers.insert(cn); }
                }
            }
            num_consumers.insert(node, consumers.len());
        }
        let producers_of = |graph: &ShaderGraph, state: &CompilerState, node: usize| -> Vec<usize> {
            let mut v: Vec<usize> = Vec::new();
            for inp in &graph.nodes[node].inputs {
                if let Some((pn, _)) = inp.link {
                    if !state.nodes_done_flag[pn] && !v.contains(&pn) { v.push(pn); }
                }
            }
            v
        };
        // Sethi-Ullman numbers, memoized recursion via explicit stack order:
        // compute in dependency order with a recursive helper closure is not
        // possible in safe Rust, so iterate to a fixed point.
        let mut su: HashMap<usize, i32> = HashMap::new();
        let current_su = |su: &HashMap<usize, i32>, graph: &ShaderGraph,
                          num_consumers: &HashMap<usize, usize>, node: usize,
                          this: &SvmCompiler| -> i32 {
            if num_consumers.get(&node).copied().unwrap_or(0) > 1 {
                this.stack_node_output_size(graph, node)
            } else { su.get(&node).copied().unwrap_or(0) }
        };
        fn compute(this: &SvmCompiler, graph: &ShaderGraph, state: &CompilerState,
                   num_consumers: &HashMap<usize, usize>, su: &mut HashMap<usize, i32>,
                   node: usize, depth: usize) -> i32 {
            if let Some(&v) = su.get(&node) { return v; }
            if depth > graph.nodes.len() + 1 { return 0; }
            let mut producers: Vec<usize> = Vec::new();
            for inp in &graph.nodes[node].inputs {
                if let Some((pn, _)) = inp.link {
                    if !state.nodes_done_flag[pn] && !producers.contains(&pn) { producers.push(pn); }
                }
            }
            for &p in &producers { compute(this, graph, state, num_consumers, su, p, depth + 1); }
            let key = |su: &HashMap<usize, i32>, n: usize| -> i32 {
                let cur = if num_consumers.get(&n).copied().unwrap_or(0) > 1 {
                    this.stack_node_output_size(graph, n)
                } else { su.get(&n).copied().unwrap_or(0) };
                cur - this.stack_node_output_size(graph, n)
            };
            producers.sort_by(|&a, &b| key(su, b).cmp(&key(su, a)).then(a.cmp(&b)));
            let (mut output_size, mut peak) = (0i32, 0i32);
            for &p in &producers {
                let cur = if num_consumers.get(&p).copied().unwrap_or(0) > 1 {
                    this.stack_node_output_size(graph, p)
                } else { su.get(&p).copied().unwrap_or(0) };
                peak = peak.max(output_size + cur);
                output_size += this.stack_node_output_size(graph, p);
            }
            peak = peak.max(output_size + this.stack_node_output_size(graph, node));
            su.insert(node, peak);
            peak
        }
        let mut sinks: Vec<usize> = Vec::new();
        for &node in nodes {
            if state.nodes_done_flag[node] { continue; }
            compute(self, graph, state, &num_consumers, &mut su, node, 0);
            let is_sink = graph.nodes[node].outputs.iter().all(|out| {
                out.links.iter().all(|&(cn, _)| state.nodes_done_flag[cn] || !nodes.contains(&cn))
            });
            if is_sink { sinks.push(node); }
        }
        let order_key = |this: &SvmCompiler, n: usize| -> i32 {
            current_su(&su, graph, &num_consumers, n, this) - this.stack_node_output_size(graph, n)
        };
        sinks.sort_by(|&a, &b| order_key(self, b).cmp(&order_key(self, a)).then(a.cmp(&b)));
        // Recursive generation from sinks.
        fn generate(this: &mut SvmCompiler, graph: &mut ShaderGraph, shader: &mut Shader,
                    state: &mut CompilerState, su: &HashMap<usize, i32>,
                    num_consumers: &HashMap<usize, usize>, node: usize, depth: usize) {
            if state.nodes_done_flag[node] || depth > graph.nodes.len() + 1 { return; }
            let mut producers: Vec<usize> = Vec::new();
            for inp in &graph.nodes[node].inputs {
                if let Some((pn, _)) = inp.link {
                    if !state.nodes_done_flag[pn] && !producers.contains(&pn) { producers.push(pn); }
                }
            }
            let key = |this: &SvmCompiler, graph: &ShaderGraph, n: usize| -> i32 {
                let cur = if num_consumers.get(&n).copied().unwrap_or(0) > 1 {
                    this.stack_node_output_size(graph, n)
                } else { su.get(&n).copied().unwrap_or(0) };
                cur - this.stack_node_output_size(graph, n)
            };
            producers.sort_by(|&a, &b| key(this, graph, b).cmp(&key(this, graph, a)).then(a.cmp(&b)));
            for p in producers {
                generate(this, graph, shader, state, su, num_consumers, p, depth + 1);
            }
            let done = state.nodes_done.clone();
            this.generate_node(graph, shader, node, &done);
            state.nodes_done.insert(node);
            state.nodes_done_flag[node] = true;
        }
        let _ = producers_of;
        for sink in sinks {
            generate(self, graph, shader, state, &su, &num_consumers, sink, 0);
        }
    }
    pub fn find_aov_nodes_and_dependencies(&self, graph: &ShaderGraph,
                                           state: &CompilerState) -> HashSet<usize> {
        let mut aov = HashSet::new();
        for n in &graph.nodes {
            if n.closure == ClosureKind::Aov && n.aov_offset >= 0 {
                for idx in 0..n.inputs.len() {
                    self.find_dependencies(graph, &mut aov, &state.nodes_done, (n.id, idx), None);
                }
                aov.insert(n.id);
            }
        }
        aov
    }
    /// Generate a closure leaf: dependencies, mix-weight slot, closure node.
    pub fn generate_closure_node(&mut self, graph: &mut ShaderGraph, shader: &mut Shader,
                                 node: usize, state: &mut CompilerState) {
        let weight_name = if self.current_type == ShaderType::Volume {
            "VolumeMixWeight" } else { "MixWeight" };
        if let Some(idx) = graph.nodes[node].input_index(weight_name) {
            if graph.nodes[node].inputs[idx].link.is_some() {
                let mut deps = HashSet::new();
                self.find_dependencies(graph, &mut deps, &state.nodes_done, (node, idx), None);
                self.generate_svm_nodes(graph, shader, &deps, state);
                self.mix_weight_offset = self.stack_assign_input(graph, node, idx);
            }
        }
        let mut deps = HashSet::new();
        for idx in 0..graph.nodes[node].inputs.len() {
            if graph.nodes[node].inputs[idx].name != weight_name {
                self.find_dependencies(graph, &mut deps, &state.nodes_done, (node, idx), None);
            }
        }
        self.generate_svm_nodes(graph, shader, &deps, state);
        let done = state.nodes_done.clone();
        self.generate_node(graph, shader, node, &done);
        state.nodes_done.insert(node);
        state.nodes_done_flag[node] = true;
        self.mix_weight_offset = SVM_STACK_INVALID;
    }
    /// Multi-closure tree: mix nodes emit conditional jumps over branches.
    pub fn generate_multi_closure(&mut self, graph: &mut ShaderGraph, shader: &mut Shader,
                                  node: usize, state: &mut CompilerState) {
        if state.closure_done.contains(&node) { return; }
        state.closure_done.insert(node);
        match graph.nodes[node].closure {
            ClosureKind::Mix | ClosureKind::Add => {
                // Closure inputs are the last two closure-typed inputs;
                // factor input named "Fac" for mix.
                let closure_inputs: Vec<usize> = graph.nodes[node].inputs.iter().enumerate()
                    .filter(|(_, i)| i.socket_type == SocketType::Closure && i.link.is_some())
                    .map(|(i, _)| i).collect();
                if closure_inputs.is_empty() { return; }
                if closure_inputs.len() == 1 {
                    let pn = graph.nodes[node].inputs[closure_inputs[0]].link.unwrap().0;
                    self.generate_multi_closure(graph, shader, pn, state);
                    return;
                }
                let (c1, c2) = (closure_inputs[0], closure_inputs[1]);
                let fac = graph.nodes[node].input_index("Fac");
                if graph.nodes[node].closure == ClosureKind::Mix {
                    if let Some(f) = fac {
                        let mut deps = HashSet::new();
                        self.find_dependencies(graph, &mut deps, &state.nodes_done, (node, f), None);
                        self.generate_svm_nodes(graph, shader, &deps, state);
                        let fac_off = self.stack_assign_input(graph, node, f);
                        // Jump over first closure if weight == 1.
                        self.add_node(node_type::JUMP_IF_ONE);
                        let jump1 = self.current_svm_nodes.len();
                        self.current_svm_nodes.push(0);
                        self.current_svm_nodes.push(fac_off);
                        let pn = graph.nodes[node].inputs[c1].link.unwrap().0;
                        self.generate_multi_closure(graph, shader, pn, state);
                        self.current_svm_nodes[jump1] = self.current_svm_nodes.len() as i32;
                        // Jump over second closure if weight == 0.
                        self.add_node(node_type::JUMP_IF_ZERO);
                        let jump2 = self.current_svm_nodes.len();
                        self.current_svm_nodes.push(0);
                        self.current_svm_nodes.push(fac_off);
                        let pn = graph.nodes[node].inputs[c2].link.unwrap().0;
                        self.generate_multi_closure(graph, shader, pn, state);
                        self.current_svm_nodes[jump2] = self.current_svm_nodes.len() as i32;
                        return;
                    }
                }
                for &c in &[c1, c2] {
                    let pn = graph.nodes[node].inputs[c].link.unwrap().0;
                    self.generate_multi_closure(graph, shader, pn, state);
                }
            }
            _ => self.generate_closure_node(graph, shader, node, state),
        }
    }
    pub fn compile_type(&mut self, shader: &mut Shader, kind: ShaderType) {
        self.current_type = kind;
        self.active_stack = Stack::default();
        self.current_svm_nodes.clear();
        // Take the graph out to satisfy the borrow checker.
        let mut graph = std::mem::take(&mut shader.graph);
        graph.reset_stack_offsets();
        let output_node = graph.output_node;
        let clin_name = kind.output_input_name();
        let clin = graph.nodes[output_node].input_index(clin_name)
            .and_then(|idx| graph.nodes[output_node].inputs[idx].link);
        let need_bump_state = kind == ShaderType::Bump && shader.has_bump_from_displacement;
        if need_bump_state {
            self.bump_state_offset = self.stack_find_offset(SVM_BUMP_EVAL_STATE_SIZE);
            self.add_node(node_type::ENTER_BUMP_EVAL);
            self.current_svm_nodes.push(self.bump_state_offset);
        }
        if shader.reference_count > 0 {
            let mut state = CompilerState::new(&graph);
            if kind == ShaderType::Surface {
                state.aov_nodes = self.find_aov_nodes_and_dependencies(&graph, &state);
            }
            if let Some((pn, _)) = clin {
                self.generate_multi_closure(&mut graph, shader, pn, &mut state);
            }
            // Output node itself.
            let done = state.nodes_done.clone();
            self.generate_node(&mut graph, shader, output_node, &done);
            if !state.aov_nodes.is_empty() {
                self.add_node(node_type::AOV_START);
                let mut image_deps = HashSet::new();
                for &n in &state.aov_nodes {
                    if graph.nodes[n].may_cache_miss {
                        for idx in 0..graph.nodes[n].inputs.len() {
                            self.find_dependencies(&graph, &mut image_deps,
                                                   &state.nodes_done, (n, idx), None);
                        }
                        image_deps.insert(n);
                    }
                }
                if !image_deps.is_empty() {
                    self.generate_svm_nodes(&mut graph, shader, &image_deps, &mut state);
                }
                let aov = state.aov_nodes.clone();
                self.generate_svm_nodes(&mut graph, shader, &aov, &mut state);
            }
        }
        if need_bump_state {
            self.add_node(node_type::LEAVE_BUMP_EVAL);
            self.current_svm_nodes.push(self.bump_state_offset);
            self.bump_state_offset = SVM_STACK_INVALID;
        }
        if self.compile_failed {
            self.current_svm_nodes.clear();
            self.compile_failed = false;
        }
        if kind != ShaderType::Bump { self.add_node(node_type::END); }
        shader.graph = graph;
    }
    /// Compile all shader types behind a jump node; returns summary.
    pub fn compile(&mut self, shader: &mut Shader, svm_nodes: &mut Vec<i32>, index: usize)
        -> Summary
    {
        let start = std::time::Instant::now();
        self.add_node(node_type::SHADER_JUMP);
        self.current_svm_nodes.extend_from_slice(&[0, 0, 0]);
        svm_nodes.extend_from_slice(&self.current_svm_nodes);
        self.current_svm_nodes.clear();
        let start_num = svm_nodes.len();
        let mut summary = Summary::new();
        if shader.has_bump_from_displacement {
            let t = std::time::Instant::now();
            self.compile_type(shader, ShaderType::Bump);
            summary.time_generate_bump = t.elapsed().as_secs_f64();
            svm_nodes[index + 1] = svm_nodes.len() as i32;
            svm_nodes.extend_from_slice(&self.current_svm_nodes);
        }
        let t = std::time::Instant::now();
        self.compile_type(shader, ShaderType::Surface);
        summary.time_generate_surface = t.elapsed().as_secs_f64();
        if !shader.has_bump_from_displacement {
            svm_nodes[index + 1] = svm_nodes.len() as i32;
        }
        svm_nodes.extend_from_slice(&self.current_svm_nodes);
        let t = std::time::Instant::now();
        self.compile_type(shader, ShaderType::Volume);
        summary.time_generate_volume = t.elapsed().as_secs_f64();
        svm_nodes[index + 2] = svm_nodes.len() as i32;
        svm_nodes.extend_from_slice(&self.current_svm_nodes);
        let t = std::time::Instant::now();
        self.compile_type(shader, ShaderType::Displacement);
        summary.time_generate_displacement = t.elapsed().as_secs_f64();
        svm_nodes[index + 3] = svm_nodes.len() as i32;
        svm_nodes.extend_from_slice(&self.current_svm_nodes);
        summary.time_total = start.elapsed().as_secs_f64();
        summary.peak_stack_usage = self.max_stack_use;
        summary.num_svm_nodes = (svm_nodes.len() - start_num) as i32;
        summary
    }
}
/// Manager: compile every shader, build the global jump table.
#[derive(Debug, Default)]
pub struct SvmShaderManager {
    pub svm_nodes: Vec<i32>, pub need_update: bool,
    pub node_types_used: HashMap<i32, bool>,
}
impl SvmShaderManager {
    pub const JUMP_NODE_SIZE: usize = 4; // opcode + 3 offsets
    pub fn new() -> Self { Self { need_update: true, ..Default::default() } }
    pub fn device_free(&mut self) { self.svm_nodes.clear(); }
    pub fn device_update_shader(&mut self, shader: &mut Shader, background: bool)
        -> (Vec<i32>, Summary)
    {
        let mut compiler = SvmCompiler::new();
        compiler.background = background;
        let mut nodes = Vec::new();
        let summary = compiler.compile(shader, &mut nodes, 0);
        for (k, v) in compiler.node_types_used { self.node_types_used.insert(k, v); }
        (nodes, summary)
    }
    pub fn device_update_specific(&mut self, shaders: &mut [Shader], background_id: Option<usize>) {
        if !self.need_update { return; }
        self.device_free();
        let mut per_shader: Vec<Vec<i32>> = Vec::new();
        for shader in shaders.iter_mut() {
            let bg = background_id == Some(shader.id);
            let (nodes, _) = self.device_update_shader(shader, bg);
            per_shader.push(nodes);
        }
        let num = shaders.len();
        let jump = Self::JUMP_NODE_SIZE;
        let total = num * jump + per_shader.iter().map(|n| n.len() - jump).sum::<usize>();
        let mut global = vec![0i32; total];
        let mut node_offset = num * jump;
        for (i, shader) in shaders.iter_mut().enumerate() {
            shader.modified = false;
            let base = shader.id * jump;
            global[base] = node_type::SHADER_JUMP;
            for k in 1..4 {
                global[base + k] = per_shader[i][k] - jump as i32 + node_offset as i32;
            }
            node_offset += per_shader[i].len() - jump;
        }
        let mut dst = num * jump;
        for nodes in &per_shader {
            let size = nodes.len() - jump;
            global[dst..dst + size].copy_from_slice(&nodes[jump..]);
            dst += size;
        }
        self.svm_nodes = global;
        self.need_update = false;
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn simple_shader() -> Shader {
        let mut g = ShaderGraph::default();
        let mut value = ShaderNode::new(0, "value", node_type::GENERIC);
        value.outputs.push(ShaderOutput::new("Value", SocketType::Float));
        let mut bsdf = ShaderNode::new(0, "bsdf", node_type::CLOSURE_BSDF);
        bsdf.closure = ClosureKind::Bsdf;
        bsdf.inputs.push(ShaderInput::new("Roughness", SocketType::Float));
        bsdf.outputs.push(ShaderOutput::new("Closure", SocketType::Closure));
        let mut out = ShaderNode::new(0, "output", node_type::GENERIC);
        out.closure = ClosureKind::Output;
        out.inputs.push(ShaderInput::new("Surface", SocketType::Closure));
        out.inputs.push(ShaderInput::new("Volume", SocketType::Closure));
        out.inputs.push(ShaderInput::new("Displacement", SocketType::Closure));
        out.inputs.push(ShaderInput::new("Normal", SocketType::Vector));
        let (v, b, o) = (g.add_node(value), g.add_node(bsdf), g.add_node(out));
        g.link((v, 0), (b, 0));
        g.link((b, 0), (o, 0));
        g.output_node = o;
        Shader { name: "test".into(), graph: g, has_surface: true,
                 reference_count: 1, ..Default::default() }
    }
    #[test] fn compile_produces_jump_and_end() {
        let mut shader = simple_shader();
        let mut compiler = SvmCompiler::new();
        let mut nodes = Vec::new();
        let summary = compiler.compile(&mut shader, &mut nodes, 0);
        assert_eq!(nodes[0], node_type::SHADER_JUMP);
        assert!(nodes[1] >= 4);
        assert!(summary.num_svm_nodes > 0);
        assert!(nodes.contains(&node_type::END));
        assert!(summary.full_report().contains("Peak stack usage"));
    }
    #[test] fn stack_first_fit_and_clear() {
        let mut c = SvmCompiler::new();
        assert_eq!(c.stack_find_offset(3), 0);
        assert_eq!(c.stack_find_offset(1), 3);
        c.stack_clear_offset(3, 0);
        assert_eq!(c.stack_find_offset(2), 0);
        assert_eq!(c.max_stack_use, 4);
    }
    #[test] fn manager_jump_table() {
        let mut shaders = vec![simple_shader(), simple_shader()];
        shaders[1].id = 1;
        let mut mgr = SvmShaderManager::new();
        mgr.device_update_specific(&mut shaders, None);
        assert_eq!(mgr.svm_nodes[0], node_type::SHADER_JUMP);
        assert_eq!(mgr.svm_nodes[4], node_type::SHADER_JUMP);
        assert!(!mgr.need_update);
    }
    #[test] fn input_float_encoding() {
        let mut shader = simple_shader();
        let mut c = SvmCompiler::new();
        let mut g = std::mem::take(&mut shader.graph);
        // Unlinked default on output Normal is vector; use bsdf Roughness
        // after unlinking by constructing a fresh input.
        g.nodes[1].inputs[0].link = None;
        g.nodes[1].inputs[0].default_float = 0.5;
        let v = c.input_float(&mut g, 1, "Roughness");
        assert!(!v.is_stack_offset());
        assert_eq!(v.value(), 0.5);
    }
}
