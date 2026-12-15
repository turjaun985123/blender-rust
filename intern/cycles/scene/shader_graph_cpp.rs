//! Rust mirror of upstream `intern/cycles/scene/shader_graph.cpp`.
//!
//! Shader graph manipulation over index-linked node records: connect
//! with auto-conversion, relink, proxy removal, dependency search,
//! constant-fold traversal, deduplication, volume-output optimisation,
//! cycle breaking, cleaning, default inputs, bump refinement and
//! bump-from-displacement, multi-closure weight transform, closure
//! counting and DOT dumping. Node-specific expand/constant-fold/
//! simplify-settings behaviour is supplied through node record fields.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader_graph.cpp";
pub const ORIGINAL_LINES: u32 = 1357;
pub const STATUS: &str = "written-partial";
// Omissions: MD5 displacement hash (FNV-1a hex stand-in, same inputs),
// per-node expand/constant_fold/simplify_settings implementations
// (record-driven hooks), SVM/OSL compilation, exact ConvertNode socket
// layouts (single in/out stand-in).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const SVM_STACK_INVALID: i32 = 255;
pub const MAX_CLOSURE: i32 = 64;
pub const MAX_VOLUME_STACK_SIZE: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderBump { None = 0, Center = 1, Dx = 2, Dy = 3 }
impl Default for ShaderBump { fn default() -> Self { Self::None } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SpecialType {
    None = 0, Proxy = 1, Autoconvert = 2, Geometry = 3, Osl = 4,
    ImageSlot = 5, Closure = 6, CombineClosure = 7, Output = 8,
    Bump = 9, OutputAov = 10, LightPath = 11, SceneTime = 12,
}
impl Default for SpecialType { fn default() -> Self { Self::None } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Undefined, Boolean, Float, Int, Color, Vector, Point, Normal,
    Point2, String, Enum, Transform, Closure,
}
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

#[derive(Clone, Debug, PartialEq)]
pub struct SocketDef {
    pub ui_name: String,
    pub kind: SocketKind,
    pub flags: i32,
    pub default_float: f32,
    pub default_float3: [f32; 3],
    pub default_int: i32,
}
impl SocketDef {
    pub fn new(ui_name: &str, kind: SocketKind) -> Self {
        Self { ui_name: ui_name.to_string(), kind,
               flags: socket_flags::LINKABLE, default_float: 0.0,
               default_float3: [0.0; 3], default_int: 0 }
    }
    pub fn with_flags(mut self, flags: i32) -> Self {
        self.flags |= flags;
        self
    }
}

pub type OutputRef = (i32, usize);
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
        Self { value_float: socket.default_float,
               value_float3: socket.default_float3,
               value_int: socket.default_int, socket, parent, link: None,
               constant_folded_in: false, stack_offset: SVM_STACK_INVALID }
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClosureCategory {
    #[default]
    None,
    Single,
    Bssrdf,
    BsdfMultiscatter,
    Principled,
    OpenPbr,
    Volume,
    /// Physical/F82 conductor, Beckmann/GGX glass, Chiang/Huang hair.
    TwoClosures,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderNode {
    pub id: i32,
    pub type_name: String,
    pub name: String,
    pub inputs: Vec<ShaderInput>,
    pub outputs: Vec<ShaderOutput>,
    pub settings: Vec<(String, String)>,
    pub bump: ShaderBump,
    pub bump_filter_width: f32,
    pub special_type: SpecialType,
    pub added_to_svm: bool,
    pub need_derivatives: bool,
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
    pub closure_category: ClosureCategory,
    pub bytecode_hash: String,
    pub from_auto_conversion: bool,
    pub stochastic_sample: bool,
    pub is_attribute_node: bool,
    /// Constant-fold hook: value piped to linked inputs when folded.
    pub constant_value: Option<f32>,
    /// Expand hook: node type names created on expand.
    pub expand_creates: Vec<String>,
    pub expanded: bool,
    pub simplify_settings_applied: bool,
    pub hash_seed: String,
}
impl Default for ShaderNode {
    fn default() -> Self {
        Self {
            id: -1, type_name: String::new(), name: String::new(),
            inputs: Vec::new(), outputs: Vec::new(), settings: Vec::new(),
            bump: ShaderBump::None, bump_filter_width: 0.0,
            special_type: SpecialType::None, added_to_svm: false,
            need_derivatives: false, has_surface_emission: false,
            has_surface_transparent: false, has_surface_bssrdf: false,
            has_dispersion: false, has_bump: false, has_bssrdf_bump: false,
            has_spatial_varying: false, has_attribute_dependency: false,
            has_volume_support: false, has_implicit_volume: false,
            is_linear_operation: false,
            closure_category: ClosureCategory::None,
            bytecode_hash: String::new(), from_auto_conversion: false,
            stochastic_sample: true, is_attribute_node: false,
            constant_value: None, expand_creates: Vec::new(),
            expanded: false, simplify_settings_applied: false,
            hash_seed: String::new(),
        }
    }
}
impl ShaderNode {
    pub fn new(type_name: &str, inputs: Vec<SocketDef>,
               outputs: Vec<SocketDef>) -> Self {
        let mut node = Self {
            type_name: type_name.to_string(), name: type_name.to_string(),
            ..Default::default()
        };
        node.create_inputs_outputs(&inputs, &outputs);
        node
    }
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
    pub fn setting(&self, name: &str) -> Option<&str> {
        self.settings.iter().find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn set_setting(&mut self, name: &str, value: &str) {
        if let Some(entry) = self.settings.iter_mut().find(|(n, _)| n == name) {
            entry.1 = value.to_string();
        } else {
            self.settings.push((name.to_string(), value.to_string()));
        }
    }
    /// Settings equality for deduplication: same type and bump, same
    /// non-linkable settings, linkable inputs either both unlinked with
    /// equal values or linked from the identical output socket.
    pub fn equals(&self, other: &ShaderNode) -> bool {
        if self.type_name != other.type_name || self.bump != other.bump {
            return false;
        }
        if self.settings != other.settings { return false; }
        if self.inputs.len() != other.inputs.len() { return false; }
        for (a, b) in self.inputs.iter().zip(other.inputs.iter()) {
            match (a.link, b.link) {
                (None, None) => {
                    if a.value_float != b.value_float
                        || a.value_float3 != b.value_float3
                        || a.value_int != b.value_int {
                        return false;
                    }
                }
                (Some(x), Some(y)) => if x != y { return false; },
                _ => return false,
            }
        }
        true
    }
    /// Attribute requests from unlinked default-link inputs.
    pub fn attribute_requests(&self, has_surface_link: bool,
                              has_volume_connected: bool) -> Vec<&'static str> {
        let mut out = Vec::new();
        for input in &self.inputs {
            if input.link.is_some() { continue; }
            if input.flags() & socket_flags::LINK_TEXTURE_GENERATED != 0 {
                if has_surface_link { out.push("generated"); }
                if has_volume_connected { out.push("generated_transform"); }
            } else if input.flags() & socket_flags::LINK_TEXTURE_UV != 0 {
                if has_surface_link { out.push("uv"); }
            }
        }
        out
    }
}

pub fn check_node_inputs_has_links(node: &ShaderNode) -> bool {
    node.inputs.iter().any(|i| i.link.is_some())
}
pub fn check_node_inputs_traversed(node: &ShaderNode,
                                   done: &BTreeSet<i32>) -> bool {
    node.inputs.iter().all(|i| match i.link {
        Some((parent, _)) => done.contains(&parent),
        None => true,
    })
}

pub fn output_node() -> ShaderNode {
    let mut node = ShaderNode::new("output", vec![
        SocketDef::new("Surface", SocketKind::Closure),
        SocketDef::new("Volume", SocketKind::Closure),
        SocketDef::new("Displacement", SocketKind::Vector),
        SocketDef::new("Normal", SocketKind::Normal),
    ], vec![]);
    node.special_type = SpecialType::Output;
    node
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderGraph {
    pub nodes: Vec<ShaderNode>,
    pub num_node_ids: usize,
    pub finalized: bool,
    pub simplified: bool,
    pub interior_medium_connected: bool,
    pub displacement_hash: String,
    pub warnings: Vec<String>,
}
impl Default for ShaderGraph {
    fn default() -> Self { Self::new() }
}

impl ShaderGraph {
    pub fn new() -> Self {
        let mut graph = Self {
            nodes: Vec::new(), num_node_ids: 0, finalized: false,
            simplified: false, interior_medium_connected: false,
            displacement_hash: String::new(), warnings: Vec::new(),
        };
        graph.add_node(output_node());
        graph
    }
    fn pos(&self, id: i32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }
    pub fn node(&self, id: i32) -> Option<&ShaderNode> {
        self.pos(id).map(|p| &self.nodes[p])
    }
    pub fn node_mut(&mut self, id: i32) -> Option<&mut ShaderNode> {
        match self.pos(id) {
            Some(p) => Some(&mut self.nodes[p]),
            None => None,
        }
    }
    pub fn output_id(&self) -> i32 { self.nodes[0].id }
    pub fn add_node(&mut self, mut node: ShaderNode) -> i32 {
        debug_assert!(!self.finalized);
        self.simplified = false;
        node.id = self.num_node_ids as i32;
        self.num_node_ids += 1;
        for input in &mut node.inputs { input.parent = node.id; }
        for output in &mut node.outputs { output.parent = node.id; }
        let id = node.id;
        self.nodes.push(node);
        id
    }
    pub fn create_node(&mut self, type_name: &str, inputs: Vec<SocketDef>,
                       outputs: Vec<SocketDef>) -> i32 {
        self.add_node(ShaderNode::new(type_name, inputs, outputs))
    }

    fn link_direct(&mut self, from: OutputRef, to: InputRef) {
        if let Some(p) = self.pos(to.0) {
            self.nodes[p].inputs[to.1].link = Some(from);
        }
        if let Some(p) = self.pos(from.0) {
            self.nodes[p].outputs[from.1].links.push(to);
        }
    }

    /// Connect with auto-conversion on type mismatch. Returns false when
    /// rejected (already connected, or closure to non-closure).
    pub fn connect(&mut self, from: OutputRef, to: InputRef) -> bool {
        debug_assert!(!self.finalized);
        let (from_kind, to_kind, already) = {
            let Some(from_node) = self.node(from.0) else { return false };
            let Some(to_node) = self.node(to.0) else { return false };
            (from_node.outputs[from.1].kind(),
             to_node.inputs[to.1].kind(),
             to_node.inputs[to.1].link.is_some())
        };
        if already {
            self.warnings.push("Graph connect: input already connected.".into());
            return false;
        }
        if from_kind != to_kind {
            if from_kind == SocketKind::Closure {
                self.warnings.push(
                    "Shader graph connect: can only connect closure to closure"
                        .into());
                return false;
            }
            if to_kind == SocketKind::Closure {
                // Auto-convert through an emission node.
                let mut emission = ShaderNode::new("emission", vec![
                    SocketDef::new("Color", SocketKind::Color),
                    SocketDef::new("Strength", SocketKind::Float),
                ], vec![SocketDef::new("Emission", SocketKind::Closure)]);
                emission.from_auto_conversion = true;
                emission.inputs[0].value_float3 = [1.0, 1.0, 1.0];
                emission.inputs[1].value_float = 1.0;
                let convert = self.add_node(emission);
                let convert_in = if from_kind == SocketKind::Float { 1 } else { 0 };
                self.connect(from, (convert, convert_in));
                self.connect((convert, 0), to);
            } else {
                let mut convert = ShaderNode::new("convert", vec![
                    SocketDef::new("Input", from_kind),
                ], vec![SocketDef::new("Output", to_kind)]);
                convert.special_type = SpecialType::Autoconvert;
                let convert_id = self.add_node(convert);
                self.connect(from, (convert_id, 0));
                self.connect((convert_id, 0), to);
            }
            return true;
        }
        self.link_direct(from, to);
        true
    }

    pub fn disconnect_input(&mut self, to: InputRef) {
        self.simplified = false;
        let link = self.node(to.0)
            .and_then(|n| n.inputs.get(to.1)).and_then(|i| i.link);
        if let Some(from) = link {
            if let Some(p) = self.pos(from.0) {
                self.nodes[p].outputs[from.1].links.retain(|l| *l != to);
            }
        }
        if let Some(p) = self.pos(to.0) {
            self.nodes[p].inputs[to.1].link = None;
        }
    }
    pub fn disconnect_output(&mut self, from: OutputRef) {
        self.simplified = false;
        let links = self.node(from.0)
            .map(|n| n.outputs[from.1].links.clone()).unwrap_or_default();
        for to in links {
            if let Some(p) = self.pos(to.0) {
                self.nodes[p].inputs[to.1].link = None;
            }
        }
        if let Some(p) = self.pos(from.0) {
            self.nodes[p].outputs[from.1].links.clear();
        }
    }
    pub fn disconnect_unused_input(&mut self, node_id: i32, name: &str) {
        if let Some(idx) = self.node(node_id)
            .and_then(|n| n.input_index(name)) {
            if self.node(node_id).unwrap().inputs[idx].link.is_some() {
                self.disconnect_input((node_id, idx));
            }
        }
    }
    pub fn remove_input(&mut self, node_id: i32, index: usize) {
        if let Some(p) = self.pos(node_id) {
            debug_assert!(self.nodes[p].inputs[index].link.is_none());
            self.nodes[p].inputs.remove(index);
        }
    }

    /// Move the link (and optionally the value) from one input to another.
    pub fn relink_input(&mut self, from: InputRef, to: InputRef, copy: bool) {
        let link = self.node(from.0)
            .and_then(|n| n.inputs.get(from.1)).and_then(|i| i.link);
        if let Some(out) = link {
            self.disconnect_input(from);
            self.connect(out, to);
        }
        let value = self.node(from.0).map(|n| {
            let i = &n.inputs[from.1];
            (i.value_float, i.value_float3, i.value_int)
        });
        if let (Some((f, f3, i)), Some(p)) = (value, self.pos(to.0)) {
            let input = &mut self.nodes[p].inputs[to.1];
            input.value_float = f;
            input.value_float3 = f3;
            input.value_int = i;
            let _ = copy;
        }
    }
    /// Move all links from one output to another (or disconnect).
    pub fn relink_output(&mut self, from: OutputRef, to: Option<OutputRef>) {
        let links = self.node(from.0)
            .map(|n| n.outputs[from.1].links.clone()).unwrap_or_default();
        for sock in links {
            self.disconnect_input(sock);
            if let Some(to) = to {
                self.connect(to, sock);
            }
        }
    }
    /// Bypass a node: disconnect its inputs, move output links onward.
    pub fn relink_bypass(&mut self, node_id: i32, from: OutputRef,
                         to: Option<OutputRef>) {
        self.simplified = false;
        let links = self.node(from.0)
            .map(|n| n.outputs[from.1].links.clone()).unwrap_or_default();
        let input_count = self.node(node_id).map(|n| n.inputs.len()).unwrap_or(0);
        for i in 0..input_count {
            if self.node(node_id).unwrap().inputs[i].link.is_some() {
                self.disconnect_input((node_id, i));
            }
        }
        for sock in links {
            self.disconnect_input(sock);
            if let Some(to) = to {
                self.connect(to, sock);
            }
        }
    }

    pub fn find_dependencies(&self, input: InputRef) -> BTreeSet<i32> {
        let mut deps = BTreeSet::new();
        self.find_dependencies_into(&mut deps, input);
        deps
    }
    fn find_dependencies_into(&self, deps: &mut BTreeSet<i32>, input: InputRef) {
        let link = self.node(input.0)
            .and_then(|n| n.inputs.get(input.1)).and_then(|i| i.link);
        if let Some((parent, _)) = link {
            if !deps.contains(&parent) {
                let count = self.node(parent).map(|n| n.inputs.len()).unwrap_or(0);
                for i in 0..count {
                    self.find_dependencies_into(deps, (parent, i));
                }
                deps.insert(parent);
            }
        }
    }
    pub fn clear_nodes(&mut self) { self.nodes.clear(); }

    /// Copy nodes (in id order) and links between them; returns old->new.
    pub fn copy_nodes(&mut self, ids: &BTreeSet<i32>) -> BTreeMap<i32, i32> {
        let mut map = BTreeMap::new();
        for id in ids {
            if let Some(node) = self.node(*id).cloned() {
                let mut clone = node;
                clone.added_to_svm = false;
                for input in &mut clone.inputs { input.link = None; }
                for output in &mut clone.outputs { output.links.clear(); }
                let new_id = self.add_node(clone);
                map.insert(*id, new_id);
            }
        }
        let mut links = Vec::new();
        for id in ids {
            if let Some(node) = self.node(*id) {
                for (i, input) in node.inputs.iter().enumerate() {
                    if let Some((parent, out_idx)) = input.link {
                        if let (Some(&new_from), Some(&new_to)) =
                            (map.get(&parent), map.get(id)) {
                            links.push(((new_from, out_idx), (new_to, i)));
                        }
                    }
                }
            }
        }
        for (from, to) in links {
            self.connect(from, to);
        }
        map
    }

    pub fn remove_proxy_nodes(&mut self) {
        let mut removed: BTreeSet<i32> = BTreeSet::new();
        let proxy_ids: Vec<i32> = self.nodes.iter()
            .filter(|n| n.special_type == SpecialType::Proxy)
            .map(|n| n.id).collect();
        for proxy_id in proxy_ids {
            let (input_link, output_links, input_value) = {
                let node = self.node(proxy_id).unwrap();
                (node.inputs[0].link,
                 node.outputs[0].links.clone(),
                 (node.inputs[0].value_float, node.inputs[0].value_float3))
            };
            if let Some(link) = input_link {
                self.relink_bypass(proxy_id, (proxy_id, 0), Some(link));
            } else {
                for to in output_links {
                    let to_node_id = to.0;
                    let is_autoconvert = self.node(to_node_id)
                        .map(|n| n.special_type == SpecialType::Autoconvert)
                        .unwrap_or(false);
                    if is_autoconvert {
                        let auto_links = self.node(to_node_id).unwrap()
                            .outputs[0].links.clone();
                        let mut all_removed = true;
                        for auto_in in auto_links {
                            let flags = self.node(auto_in.0).unwrap()
                                .inputs[auto_in.1].flags();
                            if flags & socket_flags::DEFAULT_LINK_MASK != 0 {
                                self.disconnect_input(auto_in);
                            } else {
                                all_removed = false;
                            }
                        }
                        if all_removed { removed.insert(to_node_id); }
                    }
                    self.disconnect_input(to);
                    if let Some(p) = self.pos(to.0) {
                        self.nodes[p].inputs[to.1].value_float = input_value.0;
                        self.nodes[p].inputs[to.1].value_float3 = input_value.1;
                    }
                }
            }
            removed.insert(proxy_id);
        }
        if !removed.is_empty() {
            self.nodes.retain(|n| !removed.contains(&n.id));
        }
    }

    /// Constant-fold traversal in dependency order. Nodes with a
    /// recorded constant value pipe it into linked inputs and unlink.
    pub fn constant_fold(&mut self) {
        let output_id = self.output_id();
        let displacement_idx = self.node(output_id).unwrap()
            .input_index("Displacement").unwrap();
        let has_displacement = self.node(output_id).unwrap()
            .inputs[displacement_idx].link.is_some();
        let mut done: BTreeSet<i32> = BTreeSet::new();
        let mut scheduled: BTreeSet<i32> = BTreeSet::new();
        let mut queue: VecDeque<i32> = VecDeque::new();
        for node in &self.nodes {
            if !check_node_inputs_has_links(node) {
                queue.push_back(node.id);
                scheduled.insert(node.id);
            }
        }
        while let Some(node_id) = queue.pop_front() {
            done.insert(node_id);
            let outputs: Vec<(usize, Vec<InputRef>)> = self.node(node_id)
                .map(|n| n.outputs.iter().enumerate()
                    .map(|(i, o)| (i, o.links.clone())).collect())
                .unwrap_or_default();
            for (_, links) in outputs {
                if links.is_empty() { continue; }
                for input in &links {
                    if scheduled.contains(&input.0) { continue; }
                    let traversed = self.node(input.0)
                        .map(|n| check_node_inputs_traversed(n, &done))
                        .unwrap_or(false);
                    if traversed {
                        queue.push_back(input.0);
                        scheduled.insert(input.0);
                    }
                }
                // Fold this node into its linked inputs when constant.
                let constant = self.node(node_id)
                    .and_then(|n| n.constant_value);
                if let Some(value) = constant {
                    for input in links {
                        if let Some(p) = self.pos(input.0) {
                            self.nodes[p].inputs[input.1].value_float = value;
                            self.nodes[p].inputs[input.1].value_float3 =
                                [value, value, value];
                            self.nodes[p].inputs[input.1].constant_folded_in = true;
                        }
                        self.disconnect_input(input);
                    }
                }
            }
        }
        if has_displacement
            && self.node(output_id).unwrap().inputs[displacement_idx]
                .link.is_none() {
            let value = self.node(output_id).unwrap()
                .inputs[displacement_idx].value_float3;
            let mut color = ShaderNode::new("color", vec![
                SocketDef::new("Value", SocketKind::Color),
            ], vec![SocketDef::new("Color", SocketKind::Color)]);
            color.inputs[0].value_float3 = value;
            let color_id = self.add_node(color);
            self.connect((color_id, 0), (output_id, displacement_idx));
        }
    }

    pub fn simplify_settings(&mut self) {
        for node in &mut self.nodes {
            node.simplify_settings_applied = true;
        }
    }

    pub fn deduplicate_nodes(&mut self) -> usize {
        let mut scheduled: BTreeSet<i32> = BTreeSet::new();
        let mut done: BTreeSet<i32> = BTreeSet::new();
        let mut candidates: BTreeMap<String, Vec<i32>> = BTreeMap::new();
        let mut queue: VecDeque<i32> = VecDeque::new();
        for node in &self.nodes {
            if !check_node_inputs_has_links(node) {
                queue.push_back(node.id);
                scheduled.insert(node.id);
            }
        }
        let mut num_deduplicated = 0usize;
        while let Some(node_id) = queue.pop_front() {
            done.insert(node_id);
            let mut has_output_links = false;
            let outputs: Vec<Vec<InputRef>> = self.node(node_id)
                .map(|n| n.outputs.iter().map(|o| o.links.clone()).collect())
                .unwrap_or_default();
            for links in &outputs {
                for input in links {
                    has_output_links = true;
                    if scheduled.contains(&input.0) { continue; }
                    let traversed = self.node(input.0)
                        .map(|n| check_node_inputs_traversed(n, &done))
                        .unwrap_or(false);
                    if traversed {
                        queue.push_back(input.0);
                        scheduled.insert(input.0);
                    }
                }
            }
            if !has_output_links { continue; }
            let node = self.node(node_id).unwrap().clone();
            let merge_with = candidates.get(&node.type_name)
                .and_then(|ids| ids.iter().copied().find(|other| {
                    *other != node_id
                        && self.node(*other).map(|o| node.equals(o))
                            .unwrap_or(false)
                }));
            if let Some(other) = merge_with {
                for i in 0..node.outputs.len() {
                    self.relink_bypass(node_id, (node_id, i), Some((other, i)));
                }
                num_deduplicated += 1;
            } else {
                candidates.entry(node.type_name.clone())
                    .or_default().push(node_id);
            }
        }
        num_deduplicated
    }

    /// Returns true when a meaningful volume output remains.
    pub fn optimize_volume_output(&mut self) -> bool {
        let output_id = self.output_id();
        let volume_idx = self.node(output_id).unwrap()
            .input_index("Volume").unwrap();
        let Some((root, _)) = self.node(output_id).unwrap()
            .inputs[volume_idx].link else { return false };
        let mut has_valid_volume = false;
        let mut scheduled: BTreeSet<(i32, bool)> = BTreeSet::new();
        let mut queue: VecDeque<(i32, bool)> = VecDeque::new();
        queue.push_back((root, false));
        scheduled.insert((root, false));
        while let Some((node_id, mut nonlinear)) = queue.pop_front() {
            let (is_attribute, is_linear, volume_support, inputs) = {
                let node = self.node(node_id).unwrap();
                (node.is_attribute_node, node.is_linear_operation,
                 node.has_volume_support,
                 node.inputs.iter().map(|i| i.link).collect::<Vec<_>>())
            };
            if nonlinear && is_attribute {
                if let Some(p) = self.pos(node_id) {
                    self.nodes[p].stochastic_sample = false;
                }
            }
            nonlinear = nonlinear || !is_linear;
            if volume_support { has_valid_volume = true; }
            for link in inputs.into_iter().flatten() {
                let key = (link.0, nonlinear);
                if scheduled.insert(key) {
                    queue.push_back(key);
                }
            }
        }
        if !has_valid_volume {
            self.disconnect_input((output_id, volume_idx));
        }
        has_valid_volume
    }

    pub fn break_cycles(&mut self, root: i32, visited: &mut BTreeSet<i32>,
                        on_stack: &mut BTreeSet<i32>) {
        visited.insert(root);
        on_stack.insert(root);
        let inputs: Vec<(usize, Option<OutputRef>)> = self.node(root)
            .map(|n| n.inputs.iter().enumerate()
                .map(|(i, input)| (i, input.link)).collect())
            .unwrap_or_default();
        for (i, link) in inputs {
            if let Some((dep, _)) = link {
                if on_stack.contains(&dep) {
                    self.disconnect_input((root, i));
                    self.warnings.push(
                        "Shader graph: detected cycle in graph, connection removed."
                            .into());
                } else if !visited.contains(&dep) {
                    self.break_cycles(dep, visited, on_stack);
                }
            }
        }
        on_stack.remove(&root);
    }

    pub fn compute_displacement_hash(&mut self) {
        let output_id = self.output_id();
        let idx = self.node(output_id).unwrap()
            .input_index("Displacement").unwrap();
        if self.node(output_id).unwrap().inputs[idx].link.is_none() {
            self.displacement_hash = String::new();
            return;
        }
        let deps = self.find_dependencies((output_id, idx));
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |bytes: &[u8]| {
            for byte in bytes {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for id in deps {
            let node = self.node(id).unwrap().clone();
            mix(node.type_name.as_bytes());
            mix(node.hash_seed.as_bytes());
            for input in &node.inputs {
                let link_id = input.link.map(|l| l.0).unwrap_or(0);
                mix(&link_id.to_le_bytes());
                if let Some((parent, out_idx)) = input.link {
                    let name = self.node(parent)
                        .map(|n| n.outputs[out_idx].name().to_string())
                        .unwrap_or_default();
                    mix(name.as_bytes());
                }
            }
            if node.special_type == SpecialType::Osl {
                mix(node.bytecode_hash.as_bytes());
            }
        }
        self.displacement_hash = format!("{:016x}", hash);
    }

    pub fn clean(&mut self) {
        self.constant_fold();
        self.simplify_settings();
        self.deduplicate_nodes();
        self.optimize_volume_output();
        let mut visited: BTreeSet<i32> = BTreeSet::new();
        let mut on_stack: BTreeSet<i32> = BTreeSet::new();
        let output_id = self.output_id();
        self.break_cycles(output_id, &mut visited, &mut on_stack);
        let aov_ids: Vec<i32> = self.nodes.iter()
            .filter(|n| n.special_type == SpecialType::OutputAov)
            .map(|n| n.id).collect();
        for id in aov_ids {
            self.break_cycles(id, &mut visited, &mut on_stack);
        }
        // Disconnect unused nodes, then remove them.
        let unused: Vec<i32> = self.nodes.iter()
            .filter(|n| !visited.contains(&n.id)).map(|n| n.id).collect();
        for id in &unused {
            let count = self.node(*id).map(|n| n.inputs.len()).unwrap_or(0);
            for i in 0..count {
                if self.node(*id).unwrap().inputs[i].link.is_some() {
                    self.disconnect_input((*id, i));
                }
            }
        }
        self.nodes.retain(|n| visited.contains(&n.id));
    }

    pub fn expand(&mut self) {
        let mut i = 0;
        while i < self.nodes.len() {
            if !self.nodes[i].expanded {
                self.nodes[i].expanded = true;
                let creates = self.nodes[i].expand_creates.clone();
                for kind in creates {
                    self.add_node(ShaderNode::new(&kind, vec![], vec![]));
                }
            }
            i += 1;
        }
    }

    /// Default texture-coordinate / geometry inputs for unlinked
    /// sockets carrying default-link flags.
    pub fn default_inputs(&mut self, do_osl: bool) {
        let mut geom: Option<i32> = None;
        let mut texco: Option<i32> = None;
        let mut normal_transform: Option<i32> = None;
        let mut i = 0;
        while i < self.nodes.len() {
            let node_id = self.nodes[i].id;
            let inputs: Vec<(usize, i32, bool)> = self.nodes[i].inputs.iter()
                .enumerate()
                .map(|(idx, input)| (idx, input.flags(), input.link.is_some()))
                .collect();
            for (idx, flags, linked) in inputs {
                if linked { continue; }
                if flags & socket_flags::OSL_INTERNAL != 0 && !do_osl {
                    continue;
                }
                let ensure_texco = |graph: &mut Self, texco: &mut Option<i32>| {
                    if texco.is_none() {
                        *texco = Some(graph.add_node(ShaderNode::new(
                            "texture_coordinate", vec![], vec![
                                SocketDef::new("Generated", SocketKind::Vector),
                                SocketDef::new("Normal", SocketKind::Vector),
                                SocketDef::new("UV", SocketKind::Vector),
                            ])));
                    }
                    texco.unwrap()
                };
                let ensure_geom = |graph: &mut Self, geom: &mut Option<i32>| {
                    if geom.is_none() {
                        *geom = Some(graph.add_node(ShaderNode::new(
                            "geometry", vec![], vec![
                                SocketDef::new("Incoming", SocketKind::Vector),
                                SocketDef::new("Normal", SocketKind::Vector),
                                SocketDef::new("Position", SocketKind::Vector),
                                SocketDef::new("Tangent", SocketKind::Vector),
                            ])));
                    }
                    geom.unwrap()
                };
                if flags & socket_flags::LINK_TEXTURE_GENERATED != 0 {
                    let t = ensure_texco(self, &mut texco);
                    self.connect((t, 0), (node_id, idx));
                }
                if flags & socket_flags::LINK_TEXTURE_NORMAL != 0 {
                    let t = ensure_texco(self, &mut texco);
                    self.connect((t, 1), (node_id, idx));
                } else if flags & socket_flags::LINK_TEXTURE_UV != 0 {
                    let t = ensure_texco(self, &mut texco);
                    self.connect((t, 2), (node_id, idx));
                } else if flags & socket_flags::LINK_TEXTURE_INCOMING != 0 {
                    let g = ensure_geom(self, &mut geom);
                    if normal_transform.is_none() {
                        let mut vt = ShaderNode::new("vector_transform", vec![
                            SocketDef::new("Vector", SocketKind::Vector),
                        ], vec![SocketDef::new("Vector", SocketKind::Vector)]);
                        vt.set_setting("transform_type", "normal");
                        vt.set_setting("convert_from", "world");
                        vt.set_setting("convert_to", "object");
                        let vt_id = self.add_node(vt);
                        self.connect((g, 0), (vt_id, 0));
                        normal_transform = Some(vt_id);
                    }
                    self.connect((normal_transform.unwrap(), 0), (node_id, idx));
                } else if flags & socket_flags::LINK_INCOMING != 0 {
                    let g = ensure_geom(self, &mut geom);
                    self.connect((g, 0), (node_id, idx));
                } else if flags & socket_flags::LINK_NORMAL != 0 {
                    let g = ensure_geom(self, &mut geom);
                    self.connect((g, 1), (node_id, idx));
                } else if flags & socket_flags::LINK_POSITION != 0 {
                    let g = ensure_geom(self, &mut geom);
                    self.connect((g, 2), (node_id, idx));
                } else if flags & socket_flags::LINK_TANGENT != 0 {
                    let g = ensure_geom(self, &mut geom);
                    self.connect((g, 3), (node_id, idx));
                }
            }
            i += 1;
        }
    }

    pub fn refine_bump_nodes(&mut self) {
        let mut i = 0;
        while i < self.nodes.len() {
            let node = self.nodes[i].clone();
            let height_idx = node.input_index("Height");
            if node.special_type == SpecialType::Bump {
                if let Some(height_idx) = height_idx {
                    if node.inputs[height_idx].link.is_some() {
                        let deps = self.find_dependencies((node.id, height_idx));
                        let dx_map = self.copy_nodes(&deps);
                        let dy_map = self.copy_nodes(&deps);
                        let filter_width = node.bump_filter_width;
                        for id in &deps {
                            if let Some(p) = self.pos(*id) {
                                self.nodes[p].bump = ShaderBump::Center;
                                self.nodes[p].bump_filter_width = filter_width;
                            }
                        }
                        for new_id in dx_map.values() {
                            if let Some(p) = self.pos(*new_id) {
                                self.nodes[p].bump = ShaderBump::Dx;
                                self.nodes[p].bump_filter_width = filter_width;
                            }
                        }
                        for new_id in dy_map.values() {
                            if let Some(p) = self.pos(*new_id) {
                                self.nodes[p].bump = ShaderBump::Dy;
                                self.nodes[p].bump_filter_width = filter_width;
                            }
                        }
                        let out = node.inputs[height_idx].link.unwrap();
                        let out_dx = (dx_map[&out.0], out.1);
                        let out_dy = (dy_map[&out.0], out.1);
                        if let Some(sx) = node.input_index("SampleX") {
                            self.connect(out_dx, (node.id, sx));
                        }
                        if let Some(sy) = node.input_index("SampleY") {
                            self.connect(out_dy, (node.id, sy));
                        }
                        if let Some(sc) = node.input_index("SampleCenter") {
                            self.connect(out, (node.id, sc));
                        }
                        self.disconnect_input((node.id, height_idx));
                    }
                }
            }
            i += 1;
        }
    }

    pub fn bump_from_displacement(&mut self, use_object_space: bool) {
        let output_id = self.output_id();
        let disp_idx = self.node(output_id).unwrap()
            .input_index("Displacement").unwrap();
        let Some(out) = self.node(output_id).unwrap().inputs[disp_idx].link
            else { return };
        let deps = self.find_dependencies((output_id, disp_idx));
        let mut bump = ShaderNode::new("bump", vec![
            SocketDef::new("Height", SocketKind::Float),
            SocketDef::new("Distance", SocketKind::Float),
            SocketDef::new("Normal", SocketKind::Vector),
            SocketDef::new("SampleCenter", SocketKind::Float),
            SocketDef::new("SampleX", SocketKind::Float),
            SocketDef::new("SampleY", SocketKind::Float),
        ], vec![SocketDef::new("Normal", SocketKind::Vector)]);
        bump.special_type = SpecialType::Bump;
        bump.set_setting("use_object_space",
                         if use_object_space { "true" } else { "false" });
        bump.inputs[1].value_float = 1.0;
        let filter_width = bump.bump_filter_width;
        let bump_id = self.add_node(bump);
        let center_map = self.copy_nodes(&deps);
        let dx_map = self.copy_nodes(&deps);
        let dy_map = self.copy_nodes(&deps);
        for (map, mode) in [(&center_map, ShaderBump::Center),
                            (&dx_map, ShaderBump::Dx),
                            (&dy_map, ShaderBump::Dy)] {
            for new_id in map.values() {
                if let Some(p) = self.pos(*new_id) {
                    self.nodes[p].bump = mode;
                    self.nodes[p].bump_filter_width = filter_width;
                }
            }
        }
        let set_normal = self.add_node(ShaderNode::new("set_normal", vec![
            SocketDef::new("Direction", SocketKind::Vector),
        ], vec![SocketDef::new("Normal", SocketKind::Vector)]));
        let geom = self.add_node(ShaderNode::new("geometry", vec![], vec![
            SocketDef::new("Normal", SocketKind::Vector),
        ]));
        self.connect((geom, 0), (bump_id, 2));
        let outs = [(center_map[&out.0], out.1, 3usize),
                    (dx_map[&out.0], out.1, 4usize),
                    (dy_map[&out.0], out.1, 5usize)];
        for (src, out_idx, bump_input) in outs {
            let dot = self.add_node(ShaderNode::new("vector_math", vec![
                SocketDef::new("Vector1", SocketKind::Vector),
                SocketDef::new("Vector2", SocketKind::Vector),
            ], vec![SocketDef::new("Value", SocketKind::Float)]));
            if let Some(p) = self.pos(dot) {
                self.nodes[p].set_setting("math_type", "dot_product");
            }
            self.connect((geom, 0), (dot, 1));
            self.connect((src, out_idx), (dot, 0));
            self.connect((dot, 0), (bump_id, bump_input));
        }
        self.connect((bump_id, 0), (set_normal, 0));
        let normal_idx = self.node(output_id).unwrap()
            .input_index("Normal").unwrap();
        self.connect((set_normal, 0), (output_id, normal_idx));
    }

    /// Multi-closure weight transform: mix/add closure tree becomes
    /// weight inputs on leaf closure nodes. Weight links are recorded
    /// as connections to `SurfaceMixWeight`/`VolumeMixWeight` inputs.
    pub fn transform_multi_closure(&mut self, node_id: i32,
                                   weight_out: Option<OutputRef>,
                                   volume: bool) {
        let node = match self.node(node_id) {
            Some(n) => n.clone(),
            None => return,
        };
        if node.special_type == SpecialType::CombineClosure {
            let fac_idx = node.input_index("Fac");
            let cl1 = node.input_index("Closure1")
                .and_then(|i| node.inputs[i].link);
            let cl2 = node.input_index("Closure2")
                .and_then(|i| node.inputs[i].link);
            let (weight1, weight2) = if let Some(fac_idx) = fac_idx {
                let mix = self.add_node(ShaderNode::new("mix_closure_weight",
                    vec![SocketDef::new("Fac", SocketKind::Float),
                         SocketDef::new("Weight", SocketKind::Float)],
                    vec![SocketDef::new("Weight1", SocketKind::Float),
                         SocketDef::new("Weight2", SocketKind::Float)]));
                if let Some(link) = node.inputs[fac_idx].link {
                    self.connect(link, (mix, 0));
                } else if let Some(p) = self.pos(mix) {
                    self.nodes[p].inputs[0].value_float =
                        node.inputs[fac_idx].value_float;
                }
                if let Some(weight) = weight_out {
                    self.connect(weight, (mix, 1));
                }
                (Some((mix, 0)), Some((mix, 1)))
            } else {
                (weight_out, weight_out)
            };
            if let Some((child, _)) = cl1 {
                self.transform_multi_closure(child, weight1, volume);
            }
            if let Some((child, _)) = cl2 {
                self.transform_multi_closure(child, weight2, volume);
            }
        } else {
            let weight_name = if volume {
                "VolumeMixWeight"
            } else {
                "SurfaceMixWeight"
            };
            let Some(weight_idx) = node.input_index(weight_name) else {
                return;
            };
            let mut weight_out = weight_out;
            let existing_link = node.inputs[weight_idx].link;
            let existing_value = node.inputs[weight_idx].value_float;
            if existing_link.is_some() || existing_value != 0.0 {
                let math = self.add_node(ShaderNode::new("math", vec![
                    SocketDef::new("Value1", SocketKind::Float),
                    SocketDef::new("Value2", SocketKind::Float),
                ], vec![SocketDef::new("Value", SocketKind::Float)]));
                if let Some(link) = existing_link {
                    self.connect(link, (math, 0));
                } else if let Some(p) = self.pos(math) {
                    self.nodes[p].inputs[0].value_float = existing_value;
                }
                if let Some(weight) = weight_out {
                    self.connect(weight, (math, 1));
                } else if let Some(p) = self.pos(math) {
                    self.nodes[p].inputs[1].value_float = 1.0;
                }
                if existing_link.is_some() {
                    self.disconnect_input((node_id, weight_idx));
                }
                weight_out = Some((math, 0));
            }
            if let Some(weight) = weight_out {
                self.connect(weight, (node_id, weight_idx));
            } else if let Some(p) = self.pos(node_id) {
                self.nodes[p].inputs[weight_idx].value_float =
                    existing_value + 1.0;
            }
        }
    }

    pub fn simplify(&mut self, use_osl: bool) {
        if !self.simplified {
            self.expand();
            self.default_inputs(use_osl);
            self.clean();
            self.refine_bump_nodes();
            self.simplified = true;
        }
    }
    pub fn finalize(&mut self, use_osl: bool, do_bump: bool,
                    bump_in_object_space: bool) {
        if !self.finalized {
            self.simplify(use_osl);
            if do_bump {
                self.bump_from_displacement(bump_in_object_space);
            }
            let output_id = self.output_id();
            let surface = self.node(output_id).unwrap()
                .input_index("Surface")
                .and_then(|i| self.node(output_id).unwrap().inputs[i].link);
            let volume = self.node(output_id).unwrap()
                .input_index("Volume")
                .and_then(|i| self.node(output_id).unwrap().inputs[i].link);
            if let Some((parent, _)) = surface {
                self.transform_multi_closure(parent, None, false);
            }
            if let Some((parent, _)) = volume {
                self.transform_multi_closure(parent, None, true);
            }
            self.finalized = true;
        }
    }

    pub fn has_volume_connected(&self) -> bool {
        let output = &self.nodes[0];
        let has_volume = output.input_index("Volume")
            .map(|i| output.inputs[i].link.is_some()).unwrap_or(false);
        if !self.finalized && !has_volume {
            if self.nodes.iter().any(|n| n.has_implicit_volume) {
                return true;
            }
        }
        has_volume
    }

    pub fn get_num_closures(&self) -> i32 {
        debug_assert!(self.finalized);
        let mut num_closures = 0i32;
        let mut num_volume_closures = 0i32;
        for node in &self.nodes {
            match node.closure_category {
                ClosureCategory::None => {}
                ClosureCategory::Bssrdf => num_closures += 3,
                ClosureCategory::BsdfMultiscatter => num_closures += 2,
                ClosureCategory::Principled => num_closures += 12,
                ClosureCategory::OpenPbr => num_closures += 12,
                ClosureCategory::Volume => {
                    num_volume_closures += MAX_VOLUME_STACK_SIZE;
                }
                ClosureCategory::TwoClosures => num_closures += 2,
                ClosureCategory::Single => num_closures += 1,
            }
        }
        if self.has_volume_connected() {
            num_closures = num_closures
                .max(num_volume_closures.min(MAX_CLOSURE));
        }
        num_closures
    }

    pub fn dump_graph(&self, verbose: bool) -> String {
        let mut out = String::from(
            "digraph shader_graph {\nranksep=1.5\nrankdir=LR\nsplines=false\n");
        for node in &self.nodes {
            out.push_str(&format!("// NODE: {}\n", node.id));
            out.push_str(&format!("\"{}\" [shape=record,label=\"{{", node.id));
            let visible_inputs: Vec<&ShaderInput> = node.inputs.iter()
                .filter(|i| verbose || i.link.is_some()).collect();
            if !visible_inputs.is_empty() {
                out.push('{');
                for (i, input) in visible_inputs.iter().enumerate() {
                    if i > 0 { out.push('|'); }
                    out.push_str(&format!("<IN_{}_{}>{}",
                        node.id, input.name(), input.name()));
                }
                out.push_str("}|");
            }
            out.push_str(&node.name);
            match node.bump {
                ShaderBump::Center => out.push_str("\\n(bump:center)"),
                ShaderBump::Dx => out.push_str("\\n(bump:dx)"),
                ShaderBump::Dy => out.push_str("\\n(bump:dy)"),
                ShaderBump::None => {}
            }
            let visible_outputs: Vec<&ShaderOutput> = node.outputs.iter()
                .filter(|o| verbose || !o.links.is_empty()).collect();
            if !visible_outputs.is_empty() {
                out.push_str("|{");
                for (i, output) in visible_outputs.iter().enumerate() {
                    if i > 0 { out.push('|'); }
                    out.push_str(&format!("<OUT_{}_{}>{}",
                        node.id, output.name(), output.name()));
                }
                out.push('}');
            }
            out.push_str("}\"]\n");
        }
        for node in &self.nodes {
            for output in &node.outputs {
                for input in &output.links {
                    let to_name = self.node(input.0)
                        .map(|n| n.inputs[input.1].name().to_string())
                        .unwrap_or_default();
                    out.push_str(&format!(
                        "// CONNECTION: {}:{}->{}\n\"{}\":\"OUT_{}_{}\" -> \"{}\":\"IN_{}_{}\" [label=\"\"]\n",
                        node.id, output.name(), input.0,
                        node.id, node.id, output.name(),
                        input.0, input.0, to_name));
                }
            }
        }
        out.push_str("}\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn value_node(v: f32) -> ShaderNode {
        let mut node = ShaderNode::new("value", vec![],
            vec![SocketDef::new("Value", SocketKind::Float)]);
        node.constant_value = Some(v);
        node
    }
    #[test]
    fn connect_autoconvert_and_reject() {
        let mut graph = ShaderGraph::new();
        let value = graph.add_node(value_node(1.0));
        let output = graph.output_id();
        // Float -> closure auto-converts through emission.
        assert!(graph.connect((value, 0), (output, 0)));
        assert!(graph.nodes.iter().any(|n| n.type_name == "emission"
            && n.from_auto_conversion));
        // Already connected input rejects.
        let other = graph.add_node(value_node(2.0));
        assert!(!graph.connect((other, 0), (output, 0)));
        // Closure -> float rejects.
        let bsdf = graph.add_node(ShaderNode::new("bsdf", vec![],
            vec![SocketDef::new("BSDF", SocketKind::Closure)]));
        let math = graph.add_node(ShaderNode::new("math",
            vec![SocketDef::new("Value", SocketKind::Float)], vec![]));
        assert!(!graph.connect((bsdf, 0), (math, 0)));
    }
    #[test]
    fn clean_removes_unused_and_breaks_cycles() {
        let mut graph = ShaderGraph::new();
        let a = graph.add_node(ShaderNode::new("a",
            vec![SocketDef::new("In", SocketKind::Closure)],
            vec![SocketDef::new("Out", SocketKind::Closure)]));
        let b = graph.add_node(ShaderNode::new("b",
            vec![SocketDef::new("In", SocketKind::Closure)],
            vec![SocketDef::new("Out", SocketKind::Closure)]));
        let unused = graph.add_node(value_node(9.0));
        graph.connect((a, 0), (b, 0));
        graph.connect((b, 0), (a, 0));
        let output = graph.output_id();
        graph.connect((b, 0), (output, 0));
        graph.clean();
        assert!(graph.node(unused).is_none());
        assert!(graph.warnings.iter().any(|w| w.contains("cycle")));
    }
    #[test]
    fn deduplicate_merges_equal_nodes() {
        let mut graph = ShaderGraph::new();
        let v1 = graph.add_node(value_node(1.0));
        let v2 = graph.add_node(value_node(1.0));
        let math = graph.add_node(ShaderNode::new("math", vec![
            SocketDef::new("A", SocketKind::Float),
            SocketDef::new("B", SocketKind::Float)], vec![]));
        graph.connect((v1, 0), (math, 0));
        graph.connect((v2, 0), (math, 1));
        // Constant fold would unlink first; test dedupe directly on a
        // fresh graph without constant values.
        let mut graph2 = ShaderGraph::new();
        let mut n1 = value_node(0.0);
        n1.constant_value = None;
        let mut n2 = n1.clone();
        n2.id = -1;
        let a = graph2.add_node(n1);
        let b = graph2.add_node(n2);
        let m = graph2.add_node(ShaderNode::new("math", vec![
            SocketDef::new("A", SocketKind::Float),
            SocketDef::new("B", SocketKind::Float)], vec![]));
        graph2.connect((a, 0), (m, 0));
        graph2.connect((b, 0), (m, 1));
        assert_eq!(graph2.deduplicate_nodes(), 1);
        let _ = graph;
    }
    #[test]
    fn volume_optimisation_and_closures() {
        let mut graph = ShaderGraph::new();
        let mut vol = ShaderNode::new("volume", vec![],
            vec![SocketDef::new("Volume", SocketKind::Closure)]);
        vol.has_volume_support = true;
        vol.closure_category = ClosureCategory::Volume;
        let vol_id = graph.add_node(vol);
        let output = graph.output_id();
        graph.connect((vol_id, 0), (output, 1));
        assert!(graph.optimize_volume_output());
        graph.finalized = true;
        assert_eq!(graph.get_num_closures(), MAX_VOLUME_STACK_SIZE);
    }
    #[test]
    fn displacement_hash_and_dump() {
        let mut graph = ShaderGraph::new();
        graph.compute_displacement_hash();
        assert_eq!(graph.displacement_hash, "");
        let tex = graph.add_node(ShaderNode::new("tex", vec![],
            vec![SocketDef::new("Vector", SocketKind::Vector)]));
        let output = graph.output_id();
        graph.connect((tex, 0), (output, 2));
        graph.compute_displacement_hash();
        assert_eq!(graph.displacement_hash.len(), 16);
        let dot = graph.dump_graph(false);
        assert!(dot.starts_with("digraph shader_graph"));
        assert!(dot.contains("CONNECTION"));
    }
    #[test]
    fn default_inputs_create_texco() {
        let mut graph = ShaderGraph::new();
        let node = graph.add_node(ShaderNode::new("tex", vec![
            SocketDef::new("Vector", SocketKind::Vector)
                .with_flags(socket_flags::LINK_TEXTURE_UV),
        ], vec![SocketDef::new("Color", SocketKind::Color)]));
        graph.default_inputs(false);
        let link = graph.node(node).unwrap().inputs[0].link.unwrap();
        assert_eq!(graph.node(link.0).unwrap().type_name,
                   "texture_coordinate");
        assert_eq!(link.1, 2);
    }
}
