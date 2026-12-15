//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dot_export.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Graphviz DOT export: graphs, clusters, nodes, ports, edges, attributes,
//! socket-table nodes. Omissions: pointer identity becomes indices;
//! attribute enums from BLI_dot_export_attribute_enums.hh are represented
//! by the rankdir/shape subsets used here plus string setters.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dot_export.hh";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

pub type NodeId = usize;
pub type ClusterId = usize;

#[derive(Clone, Debug, Default)]
pub struct Attributes {
    map: BTreeMap<String, String>,
}
impl Attributes {
    pub fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }
    pub fn set_float(&mut self, key: &str, value: f32) {
        self.set(key, &format!("{value:.6}"));
    }
    pub fn get(&self, key: &str) -> Option<&str> { self.map.get(key).map(|s| s.as_str()) }
    /// `[key="value", ...]`; values starting with `<` are HTML-like and
    /// emitted unquoted, quotes inside values are escaped.
    pub fn export_as_bracket_list(&self, out: &mut String) {
        out.push('[');
        for (key, value) in &self.map {
            if value.starts_with('<') {
                out.push_str(&format!("{key}={value}, "));
            } else {
                out.push_str(&format!("{key}=\""));
                for c in value.chars() {
                    if c == '"' { out.push('\\'); }
                    out.push(c);
                }
                out.push_str("\", ");
            }
        }
        out.push(']');
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrRankdir { Tb, Bt, Lr, Rl }
impl AttrRankdir {
    pub fn as_str(&self) -> &'static str {
        match self { Self::Tb => "TB", Self::Bt => "BT", Self::Lr => "LR", Self::Rl => "RL" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrShape { Box_, Rectangle, Circle, Ellipse, Diamond, Plaintext, None_ }
impl AttrShape {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Box_ => "box", Self::Rectangle => "rectangle", Self::Circle => "circle",
            Self::Ellipse => "ellipse", Self::Diamond => "diamond",
            Self::Plaintext => "plaintext", Self::None_ => "none",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub attributes: Attributes,
    cluster: Option<ClusterId>,
}
#[derive(Clone, Debug)]
pub struct Cluster {
    pub attributes: Attributes,
    parent: Option<ClusterId>,
    children: Vec<ClusterId>,
    nodes: Vec<NodeId>,
}
impl Cluster {
    pub fn name(&self, id: ClusterId) -> String { format!("cluster_{id}") }
    pub fn parent_cluster(&self) -> Option<ClusterId> { self.parent }
}

#[derive(Clone, Debug)]
pub struct NodePort {
    pub node: NodeId,
    pub port_name: Option<String>,
    pub port_position: Option<String>,
}
impl NodePort {
    pub fn new(node: NodeId) -> Self {
        Self { node, port_name: None, port_position: None }
    }
    pub fn with_port(node: NodeId, name: &str, position: &str) -> Self {
        Self { node, port_name: Some(name.to_string()),
               port_position: Some(position.to_string()) }
    }
    fn to_dot_string(&self, out: &mut String) {
        out.push_str(&format!("\"{}\"", self.node));
        if let Some(name) = &self.port_name { out.push_str(&format!(":{name}")); }
        if let Some(pos) = &self.port_position { out.push_str(&format!(":{pos}")); }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub a: NodePort,
    pub b: NodePort,
    pub attributes: Attributes,
}
impl Edge {
    pub fn set_arrowhead(&mut self, t: &str) { self.attributes.set("arrowhead", t); }
    pub fn set_arrowtail(&mut self, t: &str) { self.attributes.set("arrowtail", t); }
    pub fn set_dir(&mut self, t: &str) { self.attributes.set("dir", t); }
    pub fn set_label(&mut self, label: &str) { self.attributes.set("label", label); }
    fn export_as_statement(&self, directed: bool, out: &mut String) {
        self.a.to_dot_string(out);
        out.push_str(if directed { " -> " } else { " -- " });
        self.b.to_dot_string(out);
        out.push(' ');
        self.attributes.export_as_bracket_list(out);
    }
}

#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub attributes: Attributes,
    nodes: Vec<Node>,
    clusters: Vec<Cluster>,
    top_level_nodes: Vec<NodeId>,
    top_level_clusters: Vec<ClusterId>,
}
impl Graph {
    pub fn new() -> Self { Self::default() }
    pub fn new_node(&mut self, label: &str) -> NodeId {
        let mut node = Node { attributes: Attributes::default(), cluster: None };
        node.attributes.set("label", label);
        self.nodes.push(node);
        let id = self.nodes.len() - 1;
        self.top_level_nodes.push(id);
        id
    }
    pub fn new_cluster(&mut self, label: &str) -> ClusterId {
        let mut cluster = Cluster { attributes: Attributes::default(), parent: None,
                                    children: Vec::new(), nodes: Vec::new() };
        cluster.attributes.set("label", label);
        self.clusters.push(cluster);
        let id = self.clusters.len() - 1;
        self.top_level_clusters.push(id);
        id
    }
    pub fn node_mut(&mut self, id: NodeId) -> &mut Node { &mut self.nodes[id] }
    pub fn cluster_mut(&mut self, id: ClusterId) -> &mut Cluster { &mut self.clusters[id] }
    pub fn set_rankdir(&mut self, rankdir: AttrRankdir) {
        self.attributes.set("rankdir", rankdir.as_str());
    }
    pub fn set_node_shape(&mut self, id: NodeId, shape: AttrShape) {
        self.nodes[id].attributes.set("shape", shape.as_str());
    }
    pub fn set_node_background_color(&mut self, id: NodeId, name: &str) {
        self.nodes[id].attributes.set("fillcolor", name);
        self.nodes[id].attributes.set("style", "filled");
    }
    pub fn node_parent_cluster(&self, id: NodeId) -> Option<ClusterId> {
        self.nodes[id].cluster
    }
    pub fn set_node_parent_cluster(&mut self, node: NodeId, cluster: Option<ClusterId>) {
        let old = self.nodes[node].cluster;
        if old == cluster { return; }
        match old {
            None => self.top_level_nodes.retain(|&n| n != node),
            Some(c) => self.clusters[c].nodes.retain(|&n| n != node),
        }
        match cluster {
            None => self.top_level_nodes.push(node),
            Some(c) => self.clusters[c].nodes.push(node),
        }
        self.nodes[node].cluster = cluster;
    }
    pub fn set_cluster_parent(&mut self, cluster: ClusterId, parent: Option<ClusterId>) {
        let old = self.clusters[cluster].parent;
        if old == parent { return; }
        match old {
            None => self.top_level_clusters.retain(|&c| c != cluster),
            Some(p) => self.clusters[p].children.retain(|&c| c != cluster),
        }
        match parent {
            None => self.top_level_clusters.push(cluster),
            Some(p) => self.clusters[p].children.push(cluster),
        }
        self.clusters[cluster].parent = parent;
    }
    pub fn cluster_contains(&self, cluster: ClusterId, node: NodeId) -> bool {
        let mut current = self.nodes[node].cluster;
        while let Some(c) = current {
            if c == cluster { return true; }
            current = self.clusters[c].parent;
        }
        false
    }
    /// Random pastel bgcolor per cluster (upstream uses rand(); a small
    /// xorshift seeded from the cluster count keeps this dependency-free).
    pub fn set_random_cluster_bgcolors(&mut self) {
        let mut state = 0x9E37_79B9u32 ^ (self.clusters.len() as u32).wrapping_mul(2654435761);
        for cluster in &mut self.clusters {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let hue = (state % 10000) as f32 / 10000.0;
            cluster.attributes.set("bgcolor", &color_attr_from_hsv(hue, 0.3, 0.8));
        }
    }
    fn declare_node(&self, id: NodeId, out: &mut String) {
        out.push_str(&format!("\"{id}\" "));
        self.nodes[id].attributes.export_as_bracket_list(out);
        out.push('\n');
    }
    fn declare_cluster(&self, id: ClusterId, out: &mut String) {
        out.push_str(&format!("subgraph {} {{\n", self.clusters[id].name(id)));
        out.push_str("graph ");
        self.clusters[id].attributes.export_as_bracket_list(out);
        out.push_str("\n\n");
        for &node in &self.clusters[id].nodes { self.declare_node(node, out); }
        for &child in &self.clusters[id].children { self.declare_cluster(child, out); }
        out.push_str("}\n");
    }
    fn declare_nodes_and_clusters(&self, out: &mut String) {
        out.push_str("graph ");
        self.attributes.export_as_bracket_list(out);
        out.push_str("\n\n");
        for &node in &self.top_level_nodes { self.declare_node(node, out); }
        for &cluster in &self.top_level_clusters { self.declare_cluster(cluster, out); }
    }
    fn to_dot(&self, directed: bool, edges: &[Edge]) -> String {
        let mut out = String::from(if directed { "digraph {\n" } else { "graph {\n" });
        self.declare_nodes_and_clusters(&mut out);
        out.push('\n');
        for edge in edges {
            edge.export_as_statement(directed, &mut out);
            out.push('\n');
        }
        out.push_str("}\n");
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct DirectedGraph {
    pub graph: Graph,
    edges: Vec<Edge>,
}
impl DirectedGraph {
    pub fn new() -> Self { Self::default() }
    pub fn new_edge(&mut self, from: NodePort, to: NodePort) -> &mut Edge {
        self.edges.push(Edge { a: from, b: to, attributes: Attributes::default() });
        self.edges.last_mut().unwrap()
    }
    pub fn to_dot_string(&self) -> String { self.graph.to_dot(true, &self.edges) }
}
#[derive(Clone, Debug, Default)]
pub struct UndirectedGraph {
    pub graph: Graph,
    edges: Vec<Edge>,
}
impl UndirectedGraph {
    pub fn new() -> Self { Self::default() }
    pub fn new_edge(&mut self, a: NodePort, b: NodePort) -> &mut Edge {
        self.edges.push(Edge { a, b, attributes: Attributes::default() });
        self.edges.last_mut().unwrap()
    }
    pub fn to_dot_string(&self) -> String { self.graph.to_dot(false, &self.edges) }
}

pub fn color_attr_from_hsv(h: f32, s: f32, v: f32) -> String {
    format!("{h:.4} {s:.4} {v:.4}")
}

#[derive(Clone, Debug, Default)]
pub struct Socket {
    pub name: String,
    pub fontcolor: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct NodeWithSockets {
    pub node_name: String,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}
impl NodeWithSockets {
    pub fn add_input(&mut self, name: String) -> &mut Socket {
        self.inputs.push(Socket { name, fontcolor: None });
        self.inputs.last_mut().unwrap()
    }
    pub fn add_output(&mut self, name: String) -> &mut Socket {
        self.outputs.push(Socket { name, fontcolor: None });
        self.outputs.last_mut().unwrap()
    }
}

/// Builds the HTML-table label for a socket node; returns its ports.
pub struct NodeWithSocketsRef {
    node: NodeId,
}
impl NodeWithSocketsRef {
    pub fn new(graph: &mut Graph, node: NodeId, data: &NodeWithSockets) -> Self {
        let mut label = String::from("<<table border=\"0\" cellspacing=\"3\">");
        label.push_str("<tr><td colspan=\"3\" align=\"center\"><b>");
        label.push_str(if data.node_name.is_empty() { "No Name" } else { &data.node_name });
        label.push_str("</b></td></tr>");
        let socket_max = data.inputs.len().max(data.outputs.len());
        for i in 0..socket_max {
            label.push_str("<tr>");
            match data.inputs.get(i) {
                Some(input) => {
                    label.push_str(&format!("<td align=\"left\" port=\"in{i}\">"));
                    if let Some(color) = &input.fontcolor {
                        label.push_str(&format!("<font color=\"{color}\">"));
                    }
                    label.push_str(if input.name.is_empty() { "No Name" } else { &input.name });
                    if input.fontcolor.is_some() { label.push_str("</font>"); }
                    label.push_str("</td>");
                }
                None => label.push_str("<td></td>"),
            }
            label.push_str("<td></td>");
            match data.outputs.get(i) {
                Some(output) => {
                    label.push_str(&format!("<td align=\"right\" port=\"out{i}\">"));
                    if let Some(color) = &output.fontcolor {
                        label.push_str(&format!("<font color=\"{color}\">"));
                    }
                    label.push_str(if output.name.is_empty() { "No Name" } else { &output.name });
                    if output.fontcolor.is_some() { label.push_str("</font>"); }
                    label.push_str("</td>");
                }
                None => label.push_str("<td></td>"),
            }
            label.push_str("</tr>");
        }
        label.push_str("</table>>");
        graph.node_mut(node).attributes.set("label", &label);
        graph.set_node_shape(node, AttrShape::Rectangle);
        Self { node }
    }
    pub fn node(&self) -> NodeId { self.node }
    pub fn input(&self, index: usize) -> NodePort {
        NodePort::with_port(self.node, &format!("\"in{index}\""), "w")
    }
    pub fn output(&self, index: usize) -> NodePort {
        NodePort::with_port(self.node, &format!("\"out{index}\""), "e")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directed_with_cluster() {
        let mut g = DirectedGraph::new();
        let a = g.graph.new_node("A");
        let b = g.graph.new_node("B \"quoted\"");
        let cluster = g.graph.new_cluster("group");
        g.graph.set_node_parent_cluster(b, Some(cluster));
        assert!(g.graph.cluster_contains(cluster, b));
        assert!(!g.graph.cluster_contains(cluster, a));
        g.new_edge(NodePort::new(a), NodePort::new(b)).set_label("e");
        let dot = g.to_dot_string();
        assert!(dot.starts_with("digraph {\n"));
        assert!(dot.contains("subgraph cluster_0"));
        assert!(dot.contains(r#"label="B \"quoted\"""#));
        assert!(dot.contains(" -> "));
    }
    #[test]
    fn socket_node_label() {
        let mut g = UndirectedGraph::new();
        let n = g.graph.new_node("");
        let mut data = NodeWithSockets { node_name: "Mix".into(), ..Default::default() };
        data.add_input("Fac".into());
        data.add_output("Color".into());
        let r = NodeWithSocketsRef::new(&mut g.graph, n, &data);
        assert_eq!(r.input(0).port_name.as_deref(), Some("\"in0\""));
        let dot = g.to_dot_string();
        assert!(dot.contains("<table"));
        assert!(dot.contains("shape=\"rectangle\""));
        assert!(dot.starts_with("graph {\n"));
    }
}
