//! Graphviz (DOT) export of the depsgraph: ID/component clusters with
//! operation nodes inside, relation edges styled by flag, plus legend.
//! DOT text is generated directly (the BLI dot-export helper is a
//! neighbour subsystem, reimplemented here in miniature).
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/debug/deg_debug_relations_graphviz.cc";
pub const ORIGINAL_LINES: usize = 529;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub const FONTNAME: &str = "helvetica";
pub const GRAPH_LABEL_SIZE: f32 = 20.0;
pub const NODE_LABEL_SIZE: f32 = 14.0;
pub const MAX_COLORS: usize = 12;
pub const COLORS_LIGHT: [&str; 13] = [
    "#8dd3c7", "#ffffb3", "#bebada", "#fb8072", "#80b1d3", "#fdb462",
    "#b3de69", "#fccde5", "#d9d9d9", "#bc80bd", "#ccebc5", "#ffed6f",
    "#ff00ff",
];

/// Relation flags verified in depsgraph_relation.hh.
pub const RELATION_FLAG_CYCLIC: u32 = 1 << 0;
pub const RELATION_FLAG_NO_FLUSH: u32 = 1 << 1;
pub const RELATION_FLAG_FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
pub const RELATION_FLAG_GODMODE: u32 = 1 << 4;
/// Operation flags verified in deg_node_operation.hh.
pub const DEPSOP_FLAG_NEEDS_UPDATE: u32 = 1 << 0;
pub const DEPSOP_FLAG_DIRECTLY_MODIFIED: u32 = 1 << 1;
pub const DEPSOP_FLAG_PINNED: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeClass { Generic, Component, Operation }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeType {
    Undefined, Operation, TimeSource, IdRef, Parameters, Animation,
    Transform, Geometry, Sequencer, Compositor, LayerCollections,
    CopyOnEval, ObjectFromLayer, Hierarchy, Audio, Armature,
    GenericDatablock, Scene, Visibility, EvalPose, Bone, ParticleSystem,
    ParticleSettings, Shading, PointCache, ImageAnimation, Cache,
    BatchCache, Instancing, Synchronization, NtreeOutput,
    NtreeGeometryPreprocess,
}
impl NodeType {
    pub fn is_component(self) -> bool {
        !matches!(self, NodeType::Undefined | NodeType::Operation
                  | NodeType::TimeSource | NodeType::IdRef)
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub node_type: NodeType,
    pub class: NodeClass,
    pub operation_flag: u32,
    pub is_noop: bool,
    /// Owning component type for operations (arrowhead rule).
    pub owner_type: Option<NodeType>,
    pub owner_need_tag_cow: bool,
    pub children: Vec<usize>,
}
impl Node {
    pub fn identifier(&self) -> &str { &self.name }
}

#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize, pub name: String, pub flag: u32 }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub nodes: Vec<Node>,
    pub relations: Vec<Relation>,
    pub id_nodes: Vec<usize>,
    pub time_source: Option<usize>,
}
impl Depsgraph {
    pub fn add_node(&mut self, node: Node) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
}

pub fn node_color_index(node: &Node) -> i32 {
    match node.node_type {
        NodeType::IdRef => return 5,
        NodeType::Operation if node.is_noop => {
            return if node.operation_flag & DEPSOP_FLAG_PINNED != 0 { 7 } else { 8 };
        }
        _ => {}
    }
    match node.class {
        NodeClass::Operation => 4,
        NodeClass::Component => 1,
        NodeClass::Generic => 9,
    }
}

fn escape_label(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

#[derive(Default)]
struct DotExportContext {
    show_tags: bool,
    /// node index -> dot node id
    nodes_map: HashMap<usize, String>,
    /// node index -> cluster id
    clusters_map: HashMap<usize, String>,
    /// cluster id -> contained dot node ids (for lhead/ltail checks)
    cluster_members: HashMap<String, Vec<String>>,
    next_id: usize,
    body: String,
}
impl DotExportContext {
    fn fresh(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}{}", self.next_id)
    }
    fn node_style(&self, node: &Node) -> String {
        let mut base = "filled";
        if self.show_tags && node.class == NodeClass::Operation
            && node.operation_flag
                & (DEPSOP_FLAG_DIRECTLY_MODIFIED | DEPSOP_FLAG_NEEDS_UPDATE) != 0
        {
            base = "striped";
        }
        match node.class {
            NodeClass::Operation => format!("{base},rounded"),
            _ => base.to_string(),
        }
    }
    fn node_color(&self, node: &Node) -> &'static str {
        if self.show_tags && node.class == NodeClass::Operation {
            if node.operation_flag & DEPSOP_FLAG_DIRECTLY_MODIFIED != 0 {
                return "orangered4";
            }
            if node.operation_flag & DEPSOP_FLAG_NEEDS_UPDATE != 0 {
                return "dodgerblue3";
            }
        }
        "black"
    }
    fn node_penwidth(&self, node: &Node) -> f32 {
        if self.show_tags && node.class == NodeClass::Operation
            && node.operation_flag
                & (DEPSOP_FLAG_DIRECTLY_MODIFIED | DEPSOP_FLAG_NEEDS_UPDATE) != 0
        {
            4.0
        } else {
            1.0
        }
    }
    fn node_fillcolor(&self, node: &Node) -> &'static str {
        let index = node_color_index(node);
        if index < 0 { "gainsboro" }
        else { COLORS_LIGHT[index as usize % MAX_COLORS] }
    }
    fn attrs(&self, node: &Node, label: &str, fontsize: f32) -> String {
        format!(
            "label=\"{}\", fontname=\"{FONTNAME}\", fontsize={fontsize}, \
             style=\"{}\", color=\"{}\", fillcolor=\"{}\", penwidth={}",
            escape_label(label), self.node_style(node), self.node_color(node),
            self.node_fillcolor(node), self.node_penwidth(node))
    }

    fn node_single(&mut self, graph: &Depsgraph, node: usize, indent: &str) {
        let dot_id = self.fresh("n");
        self.nodes_map.insert(node, dot_id.clone());
        let n = &graph.nodes[node];
        self.body.push_str(&format!(
            "{indent}{dot_id} [shape=box, {}];\n",
            self.attrs(n, n.identifier(), NODE_LABEL_SIZE)));
    }

    fn node_cluster(&mut self, graph: &Depsgraph, node: usize, indent: &str) {
        let cluster_id = self.fresh("cluster_");
        self.clusters_map.insert(node, cluster_id.clone());
        let n = &graph.nodes[node];
        self.body.push_str(&format!(
            "{indent}subgraph {cluster_id} {{\n{indent}  margin=16;\n{indent}  {};\n",
            self.attrs(n, n.identifier(), NODE_LABEL_SIZE)));
        // Invisible placeholder so edges can target the cluster.
        let dot_id = self.fresh("n");
        self.nodes_map.insert(node, dot_id.clone());
        self.body.push_str(&format!(
            "{indent}  {dot_id} [shape=point, style=invis, label=\"\"];\n"));
        let children = graph.nodes[node].children.clone();
        let mut members = vec![dot_id];
        for child in children {
            self.node(graph, child, &format!("{indent}  "));
            if let Some(member) = self.nodes_map.get(&child) {
                members.push(member.clone());
            }
            if let Some(child_cluster) = self.clusters_map.get(&child).cloned() {
                if let Some(child_members) = self.cluster_members.get(&child_cluster) {
                    members.extend(child_members.iter().cloned());
                }
            }
        }
        self.cluster_members.insert(cluster_id, members);
        self.body.push_str(&format!("{indent}}}\n"));
    }

    fn node(&mut self, graph: &Depsgraph, node: usize, indent: &str) {
        let n = &graph.nodes[node];
        match n.node_type {
            _ if n.node_type.is_component() || n.node_type == NodeType::IdRef => {
                if n.children.is_empty() {
                    self.node_single(graph, node, indent);
                } else {
                    self.node_cluster(graph, node, indent);
                }
            }
            _ => self.node_single(graph, node, indent),
        }
    }

    fn relation_attrs(&self, graph: &Depsgraph, rel: &Relation) -> String {
        let color = if rel.flag & RELATION_FLAG_CYCLIC != 0 {
            "red4"
        } else if rel.flag & RELATION_FLAG_GODMODE != 0 {
            "blue4"
        } else {
            "black"
        };
        let mut style = "solid";
        if rel.flag & RELATION_FLAG_NO_FLUSH != 0 { style = "dashed"; }
        if rel.flag & RELATION_FLAG_FLUSH_USER_EDIT_ONLY != 0 { style = "dotted"; }
        let (from, to) = (&graph.nodes[rel.from], &graph.nodes[rel.to]);
        let mut arrowhead = "normal";
        if from.class == NodeClass::Operation && to.class == NodeClass::Operation
            && from.owner_type == Some(NodeType::CopyOnEval) && !to.owner_need_tag_cow
        {
            arrowhead = "box";
        }
        format!("id=\"{}\", color=\"{color}\", style=\"{style}\", \
                 arrowhead=\"{arrowhead}\", penwidth=2",
                escape_label(&rel.name))
    }

    fn node_relations(&mut self, graph: &Depsgraph, node: usize) {
        for rel in graph.relations.iter().filter(|r| r.to == node) {
            let (Some(tail), Some(head)) =
                (self.nodes_map.get(&rel.from).cloned(),
                 self.nodes_map.get(&rel.to).cloned())
            else { continue };
            let mut attrs = self.relation_attrs(graph, rel);
            if let Some(tail_cluster) = self.clusters_map.get(&rel.from) {
                if self.cluster_members.get(tail_cluster)
                    .is_some_and(|m| m.contains(&head))
                {
                    attrs.push_str(&format!(", ltail=\"{tail_cluster}\""));
                }
            }
            if let Some(head_cluster) = self.clusters_map.get(&rel.to) {
                if self.cluster_members.get(head_cluster)
                    .is_some_and(|m| m.contains(&tail))
                {
                    attrs.push_str(&format!(", lhead=\"{head_cluster}\""));
                }
            }
            self.body.push_str(&format!("  {tail} -> {head} [{attrs}];\n"));
        }
    }

    fn legend(&mut self) {
        let dot_id = self.fresh("n");
        let mut table = String::from(
            "<<TABLE BORDER=\"0\" CELLBORDER=\"1\" CELLSPACING=\"0\" CELLPADDING=\"4\">\
             <TR><TD COLSPAN=\"2\"><B>Legend</B></TD></TR>");
        for (name, index) in [("Operation", 4), ("Component", 1), ("ID Node", 5),
                              ("NOOP", 8), ("Pinned OP", 7)] {
            table.push_str(&format!(
                "<TR><TD>{name}</TD><TD BGCOLOR=\"{}\"></TD></TR>", COLORS_LIGHT[index]));
        }
        table.push_str("</TABLE>>");
        self.body.push_str(&format!(
            "  {dot_id} [rank=sink, shape=none, margin=0, fontname=\"{FONTNAME}\", \
             label={table}];\n"));
    }
}

fn operation_nodes(graph: &Depsgraph) -> Vec<usize> {
    // Operations nested under components of ID nodes, in graph order.
    let mut result = Vec::new();
    fn walk(graph: &Depsgraph, node: usize, out: &mut Vec<usize>) {
        for child in &graph.nodes[node].children {
            if graph.nodes[*child].class == NodeClass::Operation {
                out.push(*child);
            }
            walk(graph, *child, out);
        }
    }
    for id_node in &graph.id_nodes { walk(graph, *id_node, &mut result); }
    result
}

pub fn deg_debug_graph_to_dot(graph: &Depsgraph, label: &str) -> String {
    deg_debug_graph_to_dot_with_tags(graph, label, false)
}

pub fn deg_debug_graph_to_dot_with_tags(graph: &Depsgraph, label: &str,
                                        show_tags: bool) -> String {
    let mut ctx = DotExportContext { show_tags, ..Default::default() };
    for id_node in &graph.id_nodes {
        ctx.node(graph, *id_node, "  ");
    }
    if let Some(time_source) = graph.time_source {
        ctx.node(graph, time_source, "  ");
    }
    for op in operation_nodes(graph) {
        ctx.node_relations(graph, op);
    }
    if let Some(time_source) = graph.time_source {
        ctx.node_relations(graph, time_source);
    }
    ctx.legend();
    format!(
        "digraph {{\n  rankdir=LR;\n  compound=true;\n  labelloc=t;\n  \
         fontsize={GRAPH_LABEL_SIZE};\n  fontname=\"{FONTNAME}\";\n  \
         label=\"{}\";\n  splines=ortho;\n  overlap=scalexy;\n{}}}\n",
        escape_label(label), ctx.body)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, node_type: NodeType, class: NodeClass) -> Node {
        Node { name: name.into(), node_type, class, operation_flag: 0,
               is_noop: false, owner_type: None, owner_need_tag_cow: false,
               children: Vec::new() }
    }
    #[test]
    fn clusters_edges_and_legend() {
        let mut g = Depsgraph::default();
        let op_a = g.add_node(node("Transform Eval", NodeType::Operation,
                                   NodeClass::Operation));
        let comp = g.add_node(node("Transform", NodeType::Transform,
                                   NodeClass::Component));
        g.nodes[comp].children = vec![op_a];
        let id = g.add_node(node("OBCube", NodeType::IdRef, NodeClass::Generic));
        g.nodes[id].children = vec![comp];
        let time = g.add_node(node("Time Source", NodeType::TimeSource,
                                   NodeClass::Generic));
        g.id_nodes = vec![id];
        g.time_source = Some(time);
        g.relations.push(Relation { from: time, to: op_a, name: "Time".into(),
                                    flag: RELATION_FLAG_CYCLIC });
        let dot = deg_debug_graph_to_dot(&g, "Depsgraph");
        assert!(dot.starts_with("digraph {"));
        assert!(dot.contains("rankdir=LR"));
        assert!(dot.contains("subgraph cluster_"));
        assert!(dot.contains("OBCube"));
        assert!(dot.contains("color=\"red4\""));
        assert!(dot.contains("Legend"));
        assert!(dot.contains("Pinned OP"));
    }
    #[test]
    fn color_index_rules() {
        let mut noop = node("x", NodeType::Operation, NodeClass::Operation);
        noop.is_noop = true;
        assert_eq!(node_color_index(&noop), 8);
        noop.operation_flag = DEPSOP_FLAG_PINNED;
        assert_eq!(node_color_index(&noop), 7);
        assert_eq!(node_color_index(&node("c", NodeType::Transform,
                                          NodeClass::Component)), 1);
    }
}
