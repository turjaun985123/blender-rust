//! Rust port of `intern/cycles/hydra/material.cpp`: translating a Hydra
//! material network (native Cycles nodes or UsdPreviewSurface family) into
//! a Cycles shader graph descriptor, with parameter/connection updates.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/material.cpp";
pub const ORIGINAL_LINES: u32 = 639;
pub const STATUS: &str = "written-partial: HdMaterial schemas, ShaderGraph/NodeType registry and VtValue are stand-ins (graph recorded as descriptors; node existence supplied by caller)";

use std::collections::HashMap;

pub const TOKENS: &[(&str, &str)] = &[
    ("cycles", "cycles"), ("cyclesSurface", "cycles:surface"),
    ("cyclesDisplacement", "cycles:displacement"), ("cyclesVolume", "cycles:volume"),
    ("UsdPreviewSurface", "UsdPreviewSurface"), ("UsdUVTexture", "UsdUVTexture"),
    ("UsdPrimvarReader_float", "UsdPrimvarReader_float"),
    ("UsdPrimvarReader_float2", "UsdPrimvarReader_float2"),
    ("UsdPrimvarReader_float3", "UsdPrimvarReader_float3"),
    ("UsdPrimvarReader_float4", "UsdPrimvarReader_float4"),
    ("UsdPrimvarReader_int", "UsdPrimvarReader_int"),
    ("UsdTransform2d", "UsdTransform2d"),
];

/// Normalise a network node name to a full path: empty stays empty, a valid
/// absolute path passes through, a bare identifier becomes a root child.
pub fn material_node_name_to_path(name: &str) -> String {
    if name.is_empty() { return String::new(); }
    if name.starts_with('/') && is_valid_path(name) { return name.to_string(); }
    format!("/{name}")
}
fn is_valid_path(s: &str) -> bool {
    s.len() > 1 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '.'))
        && !s.ends_with('/')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind { Boolean, Float, Int, Uint, Color, Vector, Point, Normal, Other }

/// USD node type -> Cycles node type + parameter renames.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsdToCyclesMapping {
    pub usd_type: &'static str,
    pub node_type: &'static str,
    pub params: &'static [(&'static str, &'static str)],
    pub is_texture: bool,
}
impl UsdToCyclesMapping {
    pub fn has_parameter_mapping(&self, name: &str) -> bool {
        self.params.iter().any(|(k, _)| *k == name)
    }
    /// Resolve a USD parameter/output name to the Cycles socket name.
    /// `input_kind` is set when resolving an upstream output feeding a
    /// known input; `value` may be rewritten (texture wrap mode).
    pub fn parameter_name(&self, name: &str, input_kind: Option<SocketKind>,
                          value: Option<&mut String>) -> String {
        if self.is_texture {
            if let Some(v) = value {
                if name == "wrapS" || name == "wrapT" {
                    if v == "repeat" { *v = "periodic".to_string(); }
                    return "extension".to_string();
                }
            }
        }
        if let Some(kind) = input_kind {
            match name {
                "a" => return "alpha".to_string(),
                "rgb" | "r" | "g" | "b" => return "color".to_string(),
                "result" => return match kind {
                    SocketKind::Boolean | SocketKind::Float
                    | SocketKind::Int | SocketKind::Uint => "alpha".to_string(),
                    _ => "color".to_string(),
                },
                _ => {}
            }
        }
        self.params.iter().find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string()).unwrap_or_else(|| name.to_string())
    }
}

pub const PREVIEW_SURFACE: UsdToCyclesMapping = UsdToCyclesMapping {
    usd_type: "UsdPreviewSurface", node_type: "principled_bsdf", is_texture: false,
    params: &[("diffuseColor", "base_color"), ("emissiveColor", "emission"),
              ("specularColor", "specular"), ("clearcoatRoughness", "coat_roughness"),
              ("opacity", "alpha")],
    // opacityThreshold / occlusion / displacement have no mapping upstream.
};
pub const UV_TEXTURE: UsdToCyclesMapping = UsdToCyclesMapping {
    usd_type: "UsdUVTexture", node_type: "image_texture", is_texture: true,
    params: &[("st", "vector"), ("wrapS", "extension"), ("wrapT", "extension"),
              ("file", "filename"), ("sourceColorSpace", "colorspace")],
};
pub const PRIMVAR_READER: UsdToCyclesMapping = UsdToCyclesMapping {
    usd_type: "UsdPrimvarReader", node_type: "attribute", is_texture: false,
    params: &[("varname", "attribute")],
};
pub fn find_usd_mapping(usd_type: &str) -> Option<&'static UsdToCyclesMapping> {
    match usd_type {
        "UsdPreviewSurface" => Some(&PREVIEW_SURFACE),
        "UsdUVTexture" => Some(&UV_TEXTURE),
        "UsdPrimvarReader_float" | "UsdPrimvarReader_float2"
        | "UsdPrimvarReader_float3" | "UsdPrimvarReader_float4"
        | "UsdPrimvarReader_int" => Some(&PRIMVAR_READER),
        _ => None,
    }
}
/// Native Cycles nodes need no parameter remapping.
pub fn find_cycles_mapping(_cycles_type: &str) -> Option<&'static UsdToCyclesMapping> { None }

/// Strip the native-node prefix (`cycles_` or `cycles:`); note the original
/// always strips 7 chars, so `cycles:foo` becomes `:foo` upstream too.
pub fn native_cycles_type(node_type_id: &str) -> Option<String> {
    if node_type_id.starts_with("cycles_") || node_type_id.starts_with("cycles:") {
        Some(node_type_id["cycles_".len()..].to_string())
    } else { None }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphNode {
    pub path: String,
    pub node_type: String,
    pub mapping: Option<&'static UsdToCyclesMapping>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub params: HashMap<String, String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<(String, String)>, // "path.output" -> "path.input"
    pub terminal_links: Vec<(String, String)>,
}
impl ShaderGraph {
    pub fn any_output_linked(&self) -> bool { !self.terminal_links.is_empty() }
    /// Instance-id AOV is added to every network so picking works.
    pub fn add_instance_id_aov(&mut self) {
        self.nodes.push(GraphNode { path: "/instance_id_aov".into(),
            node_type: "output_aov".into(), ..Default::default() });
        self.nodes.push(GraphNode { path: "/instance_id_attr".into(),
            node_type: "attribute".into(), ..Default::default() });
        self.edges.push(("/instance_id_attr.Fac".into(),
                         "/instance_id_aov.Value".into()));
    }
}

#[derive(Clone, Debug, Default)]
pub struct NetworkNode {
    pub name: String,
    pub node_identifier: String,
    pub parameters: Vec<(String, String)>,
    /// (dst socket, [(upstream node, upstream output), ...])
    pub connections: Vec<(String, Vec<(String, String)>)>,
    pub known_inputs: Vec<(String, SocketKind)>, // socket name/ui name + kind
    pub known_outputs: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct MaterialNetwork {
    pub nodes: Vec<NetworkNode>,
    pub terminals: Vec<(String, String, String)>, // name, upstream node, output
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const RESOURCE: Self = Self(1);
    pub const PARAMS: Self = Self(2);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits(DirtyBits::RESOURCE.0 | DirtyBits::PARAMS.0)
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesMaterial {
    pub id: String,
    pub shader_present: bool,
    pub graph: Option<ShaderGraph>,
    pub node_index: HashMap<String, usize>, // path -> graph node slot
    pub warnings: Vec<String>,
    pub tag_updates: u32,
}
impl HdCyclesMaterial {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Default::default() }
    }

    /// Sync: parameter-only fast path when a graph exists and the resource
    /// is clean; otherwise rebuild, falling back to a default principled
    /// surface so something is visible when translation fails.
    pub fn sync(&mut self, bits: DirtyBits, cycles_network: Option<&MaterialNetwork>,
                universal_network: Option<&MaterialNetwork>,
                node_type_exists: impl Fn(&str) -> bool) {
        if bits == DirtyBits::CLEAN { return; }
        let dirty_params = bits.contains(DirtyBits::PARAMS);
        let dirty_resource = bits.contains(DirtyBits::RESOURCE);
        if dirty_resource || dirty_params {
            // Prefer the cycles network, else the universal one.
            let network = cycles_network.or(universal_network);
            if let Some(network) = network {
                if !self.node_index.is_empty() && !dirty_resource {
                    self.update_parameters_network(network);
                    self.tag_updates += 1;
                    return;
                }
            }
            let mut graph = match network {
                None => {
                    self.warnings.push(format!(
                        "Could not get a material network for {}", self.id));
                    None
                }
                Some(network) => {
                    let g = self.build_shader_graph(network, &node_type_exists);
                    if g.is_none() {
                        self.warnings.push(format!(
                            "Could not build a shader graph for {}", self.id));
                    }
                    g
                }
            };
            let mut graph = graph.take().unwrap_or_else(|| {
                let mut g = ShaderGraph::default();
                g.nodes.push(GraphNode { path: "/default_bsdf".into(),
                    node_type: "principled_bsdf".into(), ..Default::default() });
                g.terminal_links.push(("/default_bsdf.BSDF".into(), "output.Surface".into()));
                g
            });
            graph.add_instance_id_aov();
            self.shader_present = true;
            self.graph = Some(graph);
            self.tag_updates += 1;
        }
    }

    fn update_parameters_network(&mut self, network: &MaterialNetwork) {
        for node in &network.nodes {
            let path = material_node_name_to_path(&node.name);
            if !self.node_index.contains_key(&path) {
                self.warnings.push(format!(
                    "Could not update parameters on missing node '{path}'"));
                continue;
            }
            self.update_parameters_node(node, &path);
        }
    }

    fn update_parameters_node(&mut self, node: &NetworkNode, path: &str) {
        let Some(graph) = &mut self.graph else { return };
        let Some(&slot) = self.node_index.get(path) else { return };
        for (param_name, raw_value) in &node.parameters {
            let mut value = raw_value.clone();
            let mapping = graph.nodes[slot].mapping;
            let input_name = match mapping {
                Some(m) => m.parameter_name(param_name, None, Some(&mut value)),
                None => param_name.clone(),
            };
            // Socket lookup is case-insensitive and also matches UI names.
            let found = node.known_inputs.iter()
                .any(|(n, _)| n.eq_ignore_ascii_case(&input_name));
            if !found {
                let msg = match mapping {
                    Some(m) if m.has_parameter_mapping(param_name) => format!(
                        "USD input '{param_name}' on node '{path}' maps to unavailable \
                         Cycles input '{input_name}'"),
                    Some(_) => format!(
                        "Unsupported USD input '{param_name}' on node '{path}'; value ignored"),
                    None => format!("Could not find parameter '{param_name}' on node '{path}'"),
                };
                self.warnings.push(msg);
                continue;
            }
            graph.nodes[slot].params.insert(input_name, value);
        }
    }

    fn update_connections(&mut self, node: &NetworkNode, path: &str) {
        let Some(graph) = &mut self.graph else { return };
        let Some(&slot) = self.node_index.get(path) else { return };
        for (dst_socket, conns) in &node.connections {
            if conns.is_empty() { continue; }
            let mapping = graph.nodes[slot].mapping;
            let input_name = match mapping {
                Some(m) => m.parameter_name(dst_socket, None, None),
                None => dst_socket.clone(),
            };
            let input_kind = node.known_inputs.iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(&input_name)).map(|(_, k)| *k);
            let Some(input_kind) = input_kind else {
                self.warnings.push(format!(
                    "Ignoring connection on '{path}.{dst_socket}', input not found"));
                continue;
            };
            if conns.len() > 1 {
                // Cycles inputs are single-connection; take the first.
                self.warnings.push(format!(
                    "Ignoring multiple connections to '{path}.{dst_socket}'"));
            }
            let (upstream, upstream_output) = &conns[0];
            let upstream_path = material_node_name_to_path(upstream);
            let Some(&src_slot) = self.node_index.get(&upstream_path) else {
                self.warnings.push(format!(
                    "Ignoring connection from '{upstream_path}.{upstream_output}', \
                     node not found"));
                continue;
            };
            let output_name = match graph.nodes[src_slot].mapping {
                Some(m) => m.parameter_name(upstream_output, Some(input_kind), None),
                None => upstream_output.clone(),
            };
            let output_known = graph.nodes[src_slot].outputs.iter()
                .any(|o| o.eq_ignore_ascii_case(&output_name));
            if !output_known {
                self.warnings.push(format!(
                    "Ignoring connection from '{upstream_path}.{upstream_output}', \
                     output not found"));
                continue;
            }
            graph.edges.push((format!("{upstream_path}.{output_name}"),
                              format!("{path}.{input_name}")));
        }
    }

    /// Two passes: create all nodes with parameters, then wire connections,
    /// then terminals. Returns None when nothing linked to an output.
    pub fn build_shader_graph(&mut self, network: &MaterialNetwork,
                              node_type_exists: &impl Fn(&str) -> bool)
                              -> Option<ShaderGraph> {
        self.node_index.clear();
        let mut graph = ShaderGraph::default();
        // Keep the graph reachable for parameter/connection helpers.
        self.graph = Some(ShaderGraph::default());
        for node in &network.nodes {
            let path = material_node_name_to_path(&node.name);
            if self.node_index.contains_key(&path) { continue; }
            let (cycles_type, mapping) = match native_cycles_type(&node.node_identifier) {
                Some(t) => (t.clone(), find_cycles_mapping(&t)),
                None => match find_usd_mapping(&node.node_identifier) {
                    Some(m) => (m.node_type.to_string(), Some(m)),
                    None => (node.node_identifier.clone(), None),
                },
            };
            if !node_type_exists(&cycles_type) {
                self.warnings.push(format!("Could not create node '{path}'"));
                continue;
            }
            let slot = graph.nodes.len();
            graph.nodes.push(GraphNode {
                path: path.clone(), node_type: cycles_type, mapping,
                inputs: node.known_inputs.iter().map(|(n, _)| n.clone()).collect(),
                outputs: node.known_outputs.clone(),
                params: HashMap::new(),
            });
            self.node_index.insert(path.clone(), slot);
            // Apply parameters through the shared helper on a scratch graph.
            self.graph = Some(std::mem::take(&mut graph));
            self.update_parameters_node(node, &path);
            graph = self.graph.take().unwrap_or_default();
        }
        self.graph = Some(std::mem::take(&mut graph));
        for node in &network.nodes {
            let path = material_node_name_to_path(&node.name);
            if !self.node_index.contains_key(&path) {
                self.warnings.push(format!("Could not find node '{path}' to connect"));
                continue;
            }
            self.update_connections(node, &path);
        }
        graph = self.graph.take().unwrap_or_default();

        for (terminal, upstream, upstream_output) in &network.terminals {
            let upstream_path = material_node_name_to_path(upstream);
            let Some(&slot) = self.node_index.get(&upstream_path) else {
                self.warnings.push(format!(
                    "Could not find terminal node '{upstream_path}'"));
                continue;
            };
            let node_type = graph.nodes[slot].node_type.clone();
            let (input_name, default_output): (Option<&str>, Option<&str>) =
                match terminal.as_str() {
                    "surface" | "cycles:surface" => (Some("Surface"), Some(
                        match node_type.as_str() {
                            "add_closure" | "mix_closure" => "Closure",
                            "emission" => "Emission",
                            _ => "BSDF",
                        })),
                    "displacement" | "cycles:displacement" =>
                        (Some("Displacement"), Some("Displacement")),
                    "volume" | "cycles:volume" => (Some("Volume"), Some("Volume")),
                    _ => (None, None),
                };
            // Native nodes keep the authored output name; mapped USD nodes
            // use the known default output.
            let output_name = if !upstream_output.is_empty()
                && graph.nodes[slot].mapping.is_none() {
                Some(upstream_output.as_str())
            } else { default_output };
            let (Some(input_name), Some(output_name)) = (input_name, output_name) else {
                self.warnings.push(format!(
                    "Could not find terminal input '{upstream_path}'"));
                continue;
            };
            if !graph.nodes[slot].outputs.iter()
                .any(|o| o.eq_ignore_ascii_case(output_name)) {
                self.warnings.push(format!(
                    "Could not find terminal output '{upstream_path}.{output_name}'"));
                continue;
            }
            graph.terminal_links.push((format!("{upstream_path}.{output_name}"),
                                       format!("output.{input_name}")));
        }
        if !graph.any_output_linked() {
            // Avoid a transparent surface from an all-unsupported network.
            self.node_index.clear();
            return None;
        }
        Some(graph)
    }

    pub fn finalize(&mut self, keep_nodes: bool) {
        if !self.shader_present { return; }
        self.node_index.clear();
        if !keep_nodes { self.graph = None; }
        self.shader_present = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn preview_network() -> MaterialNetwork {
        MaterialNetwork {
            nodes: vec![NetworkNode {
                name: "Preview".into(), node_identifier: "UsdPreviewSurface".into(),
                parameters: vec![("diffuseColor".into(), "1,0,0".into()),
                                 ("opacityThreshold".into(), "0.5".into())],
                connections: Vec::new(),
                known_inputs: vec![("base_color".into(), SocketKind::Color)],
                known_outputs: vec!["BSDF".into()],
            }],
            terminals: vec![("surface".into(), "Preview".into(), "surface".into())],
        }
    }
    #[test]
    fn preview_surface_maps_and_links() {
        let mut m = HdCyclesMaterial::new("/mat");
        m.sync(initial_dirty_bits_mask(), None, Some(&preview_network()),
               |t| t == "principled_bsdf");
        let g = m.graph.as_ref().unwrap();
        assert_eq!(g.nodes[0].node_type, "principled_bsdf");
        assert_eq!(g.nodes[0].params.get("base_color").map(String::as_str), Some("1,0,0"));
        assert!(g.terminal_links.iter().any(|(_, to)| to == "output.Surface"));
        assert!(g.nodes.iter().any(|n| n.node_type == "output_aov"));
        assert!(m.warnings.iter().any(|w| w.contains("opacityThreshold")));
    }
    #[test]
    fn wrap_repeat_becomes_periodic_and_paths_normalise() {
        let mut v = "repeat".to_string();
        assert_eq!(UV_TEXTURE.parameter_name("wrapS", None, Some(&mut v)), "extension");
        assert_eq!(v, "periodic");
        assert_eq!(material_node_name_to_path("Node"), "/Node");
        assert_eq!(material_node_name_to_path("/a/b"), "/a/b");
        assert_eq!(material_node_name_to_path(""), "");
        assert_eq!(PREVIEW_SURFACE.parameter_name("result", Some(SocketKind::Float), None),
                   "alpha");
    }
    #[test]
    fn failed_network_falls_back_to_default() {
        let mut m = HdCyclesMaterial::new("/mat");
        m.sync(initial_dirty_bits_mask(), None, None, |_| true);
        let g = m.graph.as_ref().unwrap();
        assert!(g.nodes.iter().any(|n| n.node_type == "principled_bsdf"));
        assert!(m.shader_present);
    }
}
