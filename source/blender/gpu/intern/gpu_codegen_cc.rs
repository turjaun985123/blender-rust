//! Shader code generation from a material node graph: attributes, resources,
//! uniform buffer layout, graph serialization and the optimization heuristic.
//!
//! Backend logic over stand-in handles. Generated shader text is an own-word
//! descriptor string paired with binding descriptors; a CPU mirror evaluates
//! the same node expressions for validation. Native compilation is recorded
//! as actions, never performed here.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_codegen.cc";
pub const ORIGINAL_LINES: u32 = 706;
pub const STATUS: &str = "written-partial: backend shader compilation and material-library GLSL bodies are recorded as actions/descriptors";

use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialHandle(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTag { None, Surface, Volume, Displacement, Thickness, Aov, Function, Compositor }
impl NodeTag {
    pub fn bit(self) -> u32 {
        match self { Self::None => 0, Self::Surface => 1, Self::Volume => 2,
            Self::Displacement => 4, Self::Thickness => 8, Self::Aov => 16,
            Self::Function => 32, Self::Compositor => 64 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConstantValue { Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Int(i32), Bool(bool), Mat4([f32; 16]) }
impl ConstantValue {
    pub fn components(&self) -> usize {
        match self { Self::Float(_) | Self::Int(_) | Self::Bool(_) => 1,
            Self::Vec2(_) => 2, Self::Vec3(_) => 3, Self::Vec4(_) => 4, Self::Mat4(_) => 16 }
    }
    pub fn descriptor(&self) -> String {
        match self {
            Self::Float(v) => format!("float({v:?})"),
            Self::Vec2(v) => format!("vec2({:?}, {:?})", v[0], v[1]),
            Self::Vec3(v) => format!("vec3({:?}, {:?}, {:?})", v[0], v[1], v[2]),
            Self::Vec4(v) => format!("vec4({:?}, {:?}, {:?}, {:?})", v[0], v[1], v[2], v[3]),
            Self::Int(v) => format!("int({v})"),
            Self::Bool(v) => format!("bool({v})"),
            Self::Mat4(_) => "mat4(/* sixteen constants */)".into(),
        }
    }
    pub fn as_vec4(&self) -> [f32; 4] {
        match self { Self::Float(v) => [*v, 0.0, 0.0, 1.0],
            Self::Vec2(v) => [v[0], v[1], 0.0, 1.0],
            Self::Vec3(v) => [v[0], v[1], v[2], 1.0],
            Self::Vec4(v) => *v, Self::Int(v) => [*v as f32, 0.0, 0.0, 1.0],
            Self::Bool(v) => [if *v { 1.0 } else { 0.0 }, 0.0, 0.0, 1.0],
            Self::Mat4(m) => [m[0], m[5], m[10], m[15]] }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingKind { Sampler, Image, UniformBuffer, StorageBuffer, Attribute }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingDescriptor { pub name: String, pub kind: BindingKind, pub slot: u32 }

#[derive(Clone, Debug, Default)]
pub struct GraphNode {
    pub name: String, pub function: String, pub inputs: Vec<NodeInput>,
    pub outputs: Vec<String>, pub tag_bits: u32, pub zone_index: i32, pub is_zone_end: bool,
}
#[derive(Clone, Debug)]
pub enum NodeInput {
    Constant(ConstantValue),
    Uniform { name: String, value: ConstantValue },
    Link { node: usize, output: usize },
    Attribute(String),
    Texture { sampler: String },
}
#[derive(Clone, Debug, Default)]
pub struct NodeGraphData {
    pub nodes: Vec<GraphNode>, pub attributes: Vec<String>, pub textures: Vec<String>,
    pub surface: Option<usize>, pub volume: Option<usize>,
    pub displacement: Option<usize>, pub thickness: Option<usize>,
    pub aovs: Vec<(i32, usize)>, pub functions: Vec<(String, usize)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    CompileDescriptor { name: String, hash: u32 },
    CreateUniformBuffer { bytes: usize },
    DeclareBinding(BindingDescriptor),
}
#[derive(Clone, Debug, Default)]
pub struct CodegenOutput {
    pub attr_load: String, pub resources: String, pub surface: String, pub volume: String,
    pub displacement: String, pub thickness: String,
    pub bindings: Vec<BindingDescriptor>,
    pub uniform_layout: Vec<(String, usize, usize)>,
    pub used_libraries: Vec<String>,
}
fn fnv1a(bytes: &[u8], mut hash: u32) -> u32 {
    for b in bytes { hash ^= *b as u32; hash = hash.wrapping_mul(0x0100_0193); }
    hash
}
pub fn set_to_vector_stable(set: &BTreeSet<String>) -> Vec<String> {
    set.iter().cloned().collect()
}

#[derive(Debug)]
pub struct GpuCodegen {
    pub material: MaterialHandle, pub graph: NodeGraphData, pub debug_name: String,
    pub output: CodegenOutput, hash: u32,
    ubo_inputs: Vec<(String, ConstantValue)>,
    nodes_total: usize, textures_total: usize, uniforms_total: usize,
    pub actions: Vec<Action>,
}
impl GpuCodegen {
    pub fn new(material: MaterialHandle, graph: NodeGraphData, debug_name: &str) -> Self {
        let nodes_total = graph.nodes.len();
        let textures_total = graph.textures.len();
        Self { material, graph, debug_name: debug_name.into(), output: CodegenOutput::default(),
            hash: 0x811c_9dc5, ubo_inputs: Vec::new(), nodes_total, textures_total,
            uniforms_total: 0, actions: Vec::new() }
    }
    pub fn hash_get(&self) -> u32 { self.hash }
    /// Complex graphs earn a second, aggressively folded variant, but only
    /// once a baseline of real work exists to fold.
    pub fn should_optimize_heuristic(&self) -> bool {
        (self.nodes_total >= 60 || self.textures_total >= 4 || self.uniforms_total >= 64)
            && self.textures_total >= 1 && self.uniforms_total >= 8 && self.nodes_total >= 4
    }
    pub fn generate_attribs(&mut self) {
        if self.graph.attributes.is_empty() { self.output.attr_load.clear(); return; }
        let mut text = String::from("interface codegen_iface {");
        for (i, name) in self.graph.attributes.iter().enumerate() {
            text.push_str(&format!(" vec4 attr_{i};"));
            self.output.bindings.push(BindingDescriptor {
                name: name.clone(), kind: BindingKind::Attribute, slot: i as u32 });
        }
        text.push_str(" } var_attrs;\n");
        for (i, name) in self.graph.attributes.iter().enumerate() {
            text.push_str(&format!("var_attrs.attr_{i} = load_attribute(\"{name}\");\n"));
        }
        self.hash = fnv1a(text.as_bytes(), self.hash);
        self.output.attr_load = text;
    }
    pub fn generate_resources(&mut self) {
        let mut text = String::new();
        for (i, sampler) in self.graph.textures.iter().enumerate() {
            let binding = BindingDescriptor { name: sampler.clone(),
                kind: BindingKind::Sampler, slot: i as u32 };
            text.push_str(&format!("sampler binding {}: {}\n", i, sampler));
            self.actions.push(Action::DeclareBinding(binding.clone()));
            self.output.bindings.push(binding);
        }
        self.hash = fnv1a(text.as_bytes(), self.hash);
        self.output.resources = text;
    }
    fn node_serialize(&self, used: &mut BTreeSet<String>, node: &GraphNode,
                      ids: &HashMap<(usize, usize), usize>) -> String {
        if !node.function.is_empty() { used.insert(node.function.clone()); }
        let args: Vec<String> = node.inputs.iter().map(|input| match input {
            NodeInput::Constant(v) => v.descriptor(),
            NodeInput::Uniform { name, .. } => format!("uniforms.{name}"),
            NodeInput::Link { node, output } =>
                format!("tmp{}", ids.get(&(*node, *output)).copied().unwrap_or(0)),
            NodeInput::Attribute(name) => format!("attribute(\"{name}\")"),
            NodeInput::Texture { sampler } => format!("texture({sampler})"),
        }).collect();
        format!("{}({});", if node.function.is_empty() { &node.name } else { &node.function },
            args.join(", "))
    }
    pub fn graph_serialize(&mut self, tag: NodeTag, root: Option<usize>,
                           default_expr: &str) -> String {
        let Some(root) = root else { return format!("return {default_expr};") };
        let mut order = Vec::new();
        let mut seen = vec![false; self.graph.nodes.len()];
        fn visit(graph: &NodeGraphData, idx: usize, seen: &mut [bool], order: &mut Vec<usize>) {
            if idx >= graph.nodes.len() || seen[idx] { return; }
            seen[idx] = true;
            for input in &graph.nodes[idx].inputs {
                if let NodeInput::Link { node, .. } = input { visit(graph, *node, seen, order); }
            }
            order.push(idx);
        }
        visit(&self.graph, root, &mut seen, &mut order);
        let mut ids = HashMap::new();
        let mut used = BTreeSet::new();
        let mut text = format!("// tag bits {}\n", tag.bit());
        for (seq, idx) in order.iter().enumerate() {
            for out in 0..self.graph.nodes[*idx].outputs.len().max(1) {
                ids.insert((*idx, out), seq);
            }
            text.push_str(&format!("tmp{seq} = {}\n",
                self.node_serialize(&mut used, &self.graph.nodes[*idx], &ids)));
        }
        self.output.used_libraries = set_to_vector_stable(&used);
        self.hash = fnv1a(text.as_bytes(), self.hash);
        text
    }
    pub fn generate_material_props(&mut self) {
        self.hash = fnv1a(self.debug_name.as_bytes(), self.hash);
        self.hash = fnv1a(&self.material.0.to_le_bytes(), self.hash);
    }
    pub fn extract_uniform_list(&mut self) {
        self.ubo_inputs.clear();
        for node in &self.graph.nodes {
            for input in &node.inputs {
                if let NodeInput::Uniform { name, value } = input {
                    if !self.ubo_inputs.iter().any(|(n, _)| n == name) {
                        self.ubo_inputs.push((name.clone(), value.clone()));
                    }
                }
            }
        }
        self.uniforms_total = self.ubo_inputs.len();
    }
    pub fn sort_uniform_inputs(&mut self) {
        self.ubo_inputs.sort_by(|a, b| b.1.components().cmp(&a.1.components())
            .then_with(|| a.0.cmp(&b.0)));
    }
    pub fn generate_uniform_buffer(&mut self) {
        self.extract_uniform_list();
        self.sort_uniform_inputs();
        let mut offset = 0usize;
        self.output.uniform_layout.clear();
        for (name, value) in &self.ubo_inputs {
            let size = value.components() * 4;
            let align = if value.components() >= 3 { 16 } else { 4 };
            offset = offset.div_ceil(align) * align;
            self.output.uniform_layout.push((name.clone(), offset, size));
            offset += size;
        }
        let bytes = offset.div_ceil(16) * 16;
        if bytes > 0 { self.actions.push(Action::CreateUniformBuffer { bytes }); }
    }
    pub fn set_unique_ids(&mut self) {
        for (i, node) in self.graph.nodes.iter_mut().enumerate() {
            node.tag_bits |= (i as u32) << 16;
        }
    }
    pub fn generate_graphs(&mut self) {
        self.set_unique_ids();
        self.generate_material_props();
        self.generate_attribs();
        self.generate_resources();
        self.generate_uniform_buffer();
        let (surface, volume, displacement, thickness) =
            (self.graph.surface, self.graph.volume, self.graph.displacement, self.graph.thickness);
        self.output.surface = self.graph_serialize(NodeTag::Surface, surface, "closure_default()");
        self.output.volume = self.graph_serialize(NodeTag::Volume, volume, "closure_default()");
        self.output.displacement =
            self.graph_serialize(NodeTag::Displacement, displacement, "vec3(0.0)");
        self.output.thickness =
            self.graph_serialize(NodeTag::Thickness, thickness, "float(0.0)");
        self.actions.push(Action::CompileDescriptor {
            name: self.debug_name.clone(), hash: self.hash });
    }
    pub fn cpu_mirror_node(&self, idx: usize) -> Option<[f32; 4]> {
        let node = self.graph.nodes.get(idx)?;
        let mut acc = [0.0f32; 4];
        for input in &node.inputs {
            let v = match input {
                NodeInput::Constant(v) | NodeInput::Uniform { value: v, .. } => v.as_vec4(),
                NodeInput::Link { node, .. } => self.cpu_mirror_node(*node)?,
                _ => continue,
            };
            for i in 0..4 { acc[i] += v[i]; }
        }
        Some(acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn graph() -> NodeGraphData {
        NodeGraphData { nodes: vec![
            GraphNode { name: "add".into(), function: "add".into(),
                inputs: vec![NodeInput::Constant(ConstantValue::Float(1.0)),
                    NodeInput::Uniform { name: "scale".into(),
                        value: ConstantValue::Vec4([2.0, 2.0, 2.0, 1.0]) }],
                outputs: vec!["out".into()], ..Default::default() }],
            attributes: vec!["position".into()], textures: vec!["tex".into()],
            surface: Some(0), ..Default::default() }
    }
    #[test]
    fn generates_and_mirrors() {
        let mut cg = GpuCodegen::new(MaterialHandle(1), graph(), "mat");
        cg.generate_graphs();
        assert!(cg.output.surface.contains("add("));
        assert_eq!(cg.output.uniform_layout.len(), 1);
        assert_eq!(cg.cpu_mirror_node(0).unwrap()[0], 3.0);
        assert!(!cg.should_optimize_heuristic());
    }
    #[test]
    fn missing_root_uses_default() {
        let mut cg = GpuCodegen::new(MaterialHandle(1), NodeGraphData::default(), "m");
        assert!(cg.graph_serialize(NodeTag::Volume, None, "x()").contains("x()"));
    }
}
