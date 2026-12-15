//! Rust port of upstream Blender file `source/blender/functions/intern/lazy_function_graph.cc`.
//! Lazy-function graph construction: nodes, sockets, links, indices and dot export.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/lazy_function_graph.cc";
pub const ORIGINAL_LINES: u32 = 259;
pub const STATUS: &str = "written-partial: arena-allocated pointer graph replaced by index-based nodes/sockets; dot export simplified";

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }

#[derive(Clone, Debug)]
pub struct FunctionDesc {
    pub name: String,
    pub inputs: Vec<(String, String)>,  // (debug name, type name)
    pub outputs: Vec<(String, String)>,
}
impl FunctionDesc {
    pub fn new(name: &str, inputs: Vec<(&str, &str)>, outputs: Vec<(&str, &str)>) -> Self {
        Self {
            name: name.into(),
            inputs: inputs.into_iter().map(|(n, t)| (n.into(), t.into())).collect(),
            outputs: outputs.into_iter().map(|(n, t)| (n.into(), t.into())).collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub node: usize,
    pub index_in_node: usize,
    pub index_in_graph: usize,
    pub is_input: bool,
    pub type_name: String,
    /// For input sockets: the output socket feeding it.
    pub origin: Option<usize>,
    /// For output sockets: input sockets it feeds.
    pub targets: Vec<usize>,
    pub default_value: Option<Value>,
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    Function(FunctionDesc),
    Interface { socket_names: Vec<String> },
}
#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub index_in_graph: usize,
}
impl Node {
    pub fn is_function(&self) -> bool { matches!(self.kind, NodeKind::Function(_)) }
    pub fn is_interface(&self) -> bool { matches!(self.kind, NodeKind::Interface { .. }) }
    pub fn name(&self) -> String {
        match &self.kind {
            NodeKind::Function(f) => f.name.clone(),
            NodeKind::Interface { .. } => "Interface".into(),
        }
    }
}

/// Graph with two interface nodes (inputs/outputs) created up front,
/// followed by function nodes in insertion order.
#[derive(Clone, Debug)]
pub struct Graph {
    name: String,
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub graph_inputs: Vec<usize>,
    pub graph_outputs: Vec<usize>,
    socket_num: usize,
}
impl Graph {
    pub fn new(name: &str) -> Self {
        let interface = |index: usize| Node {
            kind: NodeKind::Interface { socket_names: Vec::new() },
            inputs: Vec::new(), outputs: Vec::new(), index_in_graph: index,
        };
        Self {
            name: name.into(),
            nodes: vec![interface(0), interface(1)],
            sockets: Vec::new(),
            graph_inputs: Vec::new(),
            graph_outputs: Vec::new(),
            socket_num: 0,
        }
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn graph_input_node(&self) -> usize { 0 }
    pub fn graph_output_node(&self) -> usize { 1 }
    pub fn function_nodes(&self) -> Vec<usize> {
        self.nodes.iter().enumerate()
            .filter(|(_, n)| n.is_function()).map(|(i, _)| i).collect()
    }
    pub fn socket_num(&self) -> usize { self.socket_num }

    fn add_socket(&mut self, node: usize, index_in_node: usize, is_input: bool, type_name: &str) -> usize {
        self.sockets.push(Socket {
            node, index_in_node, index_in_graph: 0, is_input,
            type_name: type_name.into(), origin: None, targets: Vec::new(),
            default_value: None,
        });
        self.sockets.len() - 1
    }

    pub fn add_function(&mut self, function: FunctionDesc) -> usize {
        let node_index = self.nodes.len();
        let mut inputs = Vec::new();
        for (i, (_, type_name)) in function.inputs.iter().enumerate() {
            inputs.push(self.add_socket(node_index, i, true, type_name));
        }
        let mut outputs = Vec::new();
        for (i, (_, type_name)) in function.outputs.iter().enumerate() {
            outputs.push(self.add_socket(node_index, i, false, type_name));
        }
        self.nodes.push(Node {
            kind: NodeKind::Function(function), inputs, outputs,
            index_in_graph: node_index,
        });
        node_index
    }

    /// Graph inputs are output sockets of the input interface node.
    pub fn add_input(&mut self, type_name: &str, name: &str) -> usize {
        let index = self.graph_inputs.len();
        let socket = self.add_socket(0, index, false, type_name);
        self.graph_inputs.push(socket);
        self.nodes[0].outputs = self.graph_inputs.clone();
        if let NodeKind::Interface { socket_names } = &mut self.nodes[0].kind {
            socket_names.push(name.into());
        }
        socket
    }
    /// Graph outputs are input sockets of the output interface node.
    pub fn add_output(&mut self, type_name: &str, name: &str) -> usize {
        let index = self.graph_outputs.len();
        let socket = self.add_socket(1, index, true, type_name);
        self.graph_outputs.push(socket);
        self.nodes[1].inputs = self.graph_outputs.clone();
        if let NodeKind::Interface { socket_names } = &mut self.nodes[1].kind {
            socket_names.push(name.into());
        }
        socket
    }

    pub fn add_link(&mut self, from: usize, to: usize) {
        assert!(self.sockets[to].origin.is_none(), "input socket already linked");
        assert_eq!(self.sockets[from].type_name, self.sockets[to].type_name,
            "linked socket types must match");
        assert!(!self.sockets[from].is_input && self.sockets[to].is_input);
        self.sockets[to].origin = Some(from);
        self.sockets[from].targets.push(to);
    }
    pub fn clear_origin(&mut self, socket: usize) {
        if let Some(origin) = self.sockets[socket].origin.take() {
            self.sockets[origin].targets.retain(|&t| t != socket);
        }
    }
    pub fn set_default_value(&mut self, socket: usize, value: Value) {
        self.sockets[socket].default_value = Some(value);
    }

    pub fn update_node_indices(&mut self) {
        for (i, node) in self.nodes.iter_mut().enumerate() {
            node.index_in_graph = i;
        }
    }
    pub fn update_socket_indices(&mut self) {
        let mut counter = 0;
        for node in &self.nodes {
            for &socket in node.inputs.iter().chain(node.outputs.iter()) {
                self.sockets[socket].index_in_graph = counter;
                counter += 1;
            }
        }
        self.socket_num = counter;
    }
    pub fn node_indices_are_valid(&self) -> bool {
        self.nodes.iter().enumerate().all(|(i, n)| n.index_in_graph == i)
    }

    pub fn socket_name(&self, socket: usize) -> String {
        let socket = &self.sockets[socket];
        match &self.nodes[socket.node].kind {
            NodeKind::Function(f) => {
                if socket.is_input { f.inputs[socket.index_in_node].0.clone() }
                else { f.outputs[socket.index_in_node].0.clone() }
            }
            NodeKind::Interface { socket_names } => socket_names[socket.index_in_node].clone(),
        }
    }
    pub fn socket_detailed_name(&self, socket: usize) -> String {
        let s = &self.sockets[socket];
        format!("{}:{}:{}:{}", self.nodes[s.node].name(),
            if s.is_input { "IN" } else { "OUT" }, s.index_in_node, self.socket_name(socket))
    }

    pub fn to_dot(&self) -> String {
        let mut out = format!("digraph \"{}\" {{\n", self.name);
        for (i, node) in self.nodes.iter().enumerate() {
            out.push_str(&format!("  node{i} [label=\"{}\"];\n", node.name()));
        }
        for (i, socket) in self.sockets.iter().enumerate() {
            if let Some(origin) = socket.origin {
                out.push_str(&format!("  node{} -> node{} [label=\"{} -> {}\"];\n",
                    self.sockets[origin].node, socket.node,
                    self.socket_detailed_name(origin), self.socket_detailed_name(i)));
            }
        }
        out.push_str("}\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_link_and_indices() {
        let mut graph = Graph::new("test");
        let input = graph.add_input("int", "Value");
        let add = graph.add_function(FunctionDesc::new("Add",
            vec![("A", "int"), ("B", "int")], vec![("Result", "int")]));
        let output = graph.add_output("int", "Result");
        let add_inputs = graph.nodes[add].inputs.clone();
        let add_output = graph.nodes[add].outputs[0];
        graph.add_link(input, add_inputs[0]);
        graph.set_default_value(add_inputs[1], Value::Int(1));
        graph.add_link(add_output, output);
        graph.update_node_indices();
        graph.update_socket_indices();
        assert!(graph.node_indices_are_valid());
        assert_eq!(graph.socket_num(), graph.sockets.len());
        assert_eq!(graph.socket_detailed_name(add_inputs[0]), "Add:IN:0:A");
        assert_eq!(graph.socket_name(input), "Value");
        assert!(graph.to_dot().contains("Add"));
        graph.clear_origin(add_inputs[0]);
        assert!(graph.sockets[add_inputs[0]].origin.is_none());
        assert!(graph.sockets[input].targets.is_empty());
    }
}
