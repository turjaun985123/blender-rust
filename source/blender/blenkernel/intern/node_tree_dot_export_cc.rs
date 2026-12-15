//! Node-tree export to Graphviz DOT text: nodes become table-shaped
//! vertices whose ports are sockets, links become directed edges.
//! Unavailable sockets and unused links are greyed out.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_tree_dot_export.cc";
pub const ORIGINAL_LINES: usize = 78;
pub const STATUS: &str = "written";

pub const GREY: &str = "#999999";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Socket {
    pub identifier: String,
    pub available: bool,
}
impl Socket {
    pub fn new(identifier: impl Into<String>) -> Self {
        Self { identifier: identifier.into(), available: true }
    }
    pub fn unavailable(identifier: impl Into<String>) -> Self {
        Self { identifier: identifier.into(), available: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Node {
    pub label: String,
    pub name: String,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}
impl Node {
    pub fn label_or_name(&self) -> &str {
        if self.label.is_empty() { &self.name } else { &self.label }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
    pub used: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

/// Hooks mirroring the upstream options object; defaults match upstream.
pub trait DotOptions {
    fn socket_name(&self, socket: &Socket) -> String {
        socket.identifier.clone()
    }
    fn socket_font_color(&self, socket: &Socket) -> Option<&'static str> {
        if socket.available { None } else { Some(GREY) }
    }
    fn edge_attributes(&self, link: &Link, attrs: &mut Vec<(String, String)>) {
        if !link.used {
            attrs.push(("color".to_owned(), GREY.to_owned()));
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultDotOptions;
impl DotOptions for DefaultDotOptions {}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '|' | '{' | '}' | '<' | '>' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn socket_cell<O: DotOptions>(options: &O, socket: &Socket, prefix: char, index: usize) -> String {
    let name = escape(&options.socket_name(socket));
    match options.socket_font_color(socket) {
        Some(color) => format!(
            "<td port=\"{prefix}{index}\"><font color=\"{color}\">{name}</font></td>"
        ),
        None => format!("<td port=\"{prefix}{index}\">{name}</td>"),
    }
}

/// Render the tree as a left-to-right DOT digraph. Links referring to
/// missing nodes/sockets are skipped so partial trees stay exportable.
pub fn node_tree_to_dot<O: DotOptions>(tree: &NodeTree, options: &O) -> String {
    let mut out = String::from("digraph {\n  rankdir=LR;\n");
    for (node_index, node) in tree.nodes.iter().enumerate() {
        let inputs: Vec<String> = node
            .inputs
            .iter()
            .enumerate()
            .map(|(i, s)| socket_cell(options, s, 'i', i))
            .collect();
        let outputs: Vec<String> = node
            .outputs
            .iter()
            .enumerate()
            .map(|(i, s)| socket_cell(options, s, 'o', i))
            .collect();
        out.push_str(&format!(
            "  n{node_index} [shape=none, label=<\n    <table border=\"0\" cellborder=\"1\" cellspacing=\"0\">\n"
        ));
        out.push_str(&format!(
            "      <tr><td colspan=\"2\">{}</td></tr>\n",
            escape(node.label_or_name())
        ));
        for row in 0..inputs.len().max(outputs.len()) {
            let left = inputs.get(row).cloned().unwrap_or_else(|| "<td></td>".to_owned());
            let right = outputs.get(row).cloned().unwrap_or_else(|| "<td></td>".to_owned());
            out.push_str(&format!("      <tr>{left}{right}</tr>\n"));
        }
        out.push_str("    </table>>];\n");
    }
    for link in &tree.links {
        let valid = tree.nodes.get(link.from_node).is_some_and(|n| link.from_socket < n.outputs.len())
            && tree.nodes.get(link.to_node).is_some_and(|n| link.to_socket < n.inputs.len());
        if !valid {
            continue;
        }
        let mut attrs = Vec::new();
        options.edge_attributes(link, &mut attrs);
        let attr_text = if attrs.is_empty() {
            String::new()
        } else {
            let parts: Vec<String> =
                attrs.iter().map(|(k, v)| format!("{k}=\"{}\"", escape(v))).collect();
            format!(" [{}]", parts.join(", "))
        };
        out.push_str(&format!(
            "  n{}:o{} -> n{}:i{}{};\n",
            link.from_node, link.from_socket, link.to_node, link.to_socket, attr_text
        ));
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> NodeTree {
        NodeTree {
            nodes: vec![
                Node {
                    name: "Value".into(),
                    outputs: vec![Socket::new("Value")],
                    ..Default::default()
                },
                Node {
                    label: "Out".into(),
                    name: "Output".into(),
                    inputs: vec![Socket::new("Color"), Socket::unavailable("Alpha")],
                    ..Default::default()
                },
            ],
            links: vec![Link { from_node: 0, from_socket: 0, to_node: 1, to_socket: 0, used: true }],
        }
    }

    #[test]
    fn exports_nodes_ports_and_edge() {
        let dot = node_tree_to_dot(&sample(), &DefaultDotOptions);
        assert!(dot.contains("rankdir=LR"));
        assert!(dot.contains("n0:o0 -> n1:i0;"));
    }

    #[test]
    fn greys_unavailable_and_unused() {
        let mut tree = sample();
        tree.links[0].used = false;
        let dot = node_tree_to_dot(&tree, &DefaultDotOptions);
        assert!(dot.contains("color=\"#999999\""));
        assert!(dot.contains("<font color=\"#999999\">Alpha</font>"));
    }

    #[test]
    fn skips_dangling_links_and_escapes() {
        let mut tree = sample();
        tree.nodes[0].name = "A|B\"C".into();
        tree.links.push(Link { from_node: 9, from_socket: 0, to_node: 1, to_socket: 0, used: true });
        let dot = node_tree_to_dot(&tree, &DefaultDotOptions);
        assert!(dot.contains("A\\|B\\\"C"));
        assert!(!dot.contains("n9"));
    }
}
