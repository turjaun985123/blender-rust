//! Graph data structure composing many lazy functions into one.
//! Function nodes wrap a lazy function (its inputs/outputs become
//! sockets); two interface nodes mark the graph's own inputs and outputs.
//! Links run from output sockets to input sockets of the same type.
//! Upstream sockets/nodes are arena-allocated and referenced by pointer;
//! here they live in vectors inside [`Graph`] and are referenced by the
//! copyable [`NodeId`]/[`SocketId`] handles, with borrowed view types
//! mirroring the upstream class hierarchy.

use std::any::{Any, TypeId};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_lazy_function_graph.hh";
pub const ORIGINAL_LINES: u32 = 556;
pub const STATUS: &str =
    "written-partial: arena pointers become index handles; default values are shared-owned";

/// Stand-in for the runtime type descriptor (`CPPType` upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CppType {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    type_id: TypeId,
}
impl CppType {
    pub fn of<T: 'static>() -> Self {
        Self { name: std::any::type_name::<T>(), size: std::mem::size_of::<T>(),
               alignment: std::mem::align_of::<T>(), type_id: TypeId::of::<T>() }
    }
    pub fn named<T: 'static>(name: &'static str) -> Self {
        Self { name, ..Self::of::<T>() }
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
}

/// Whether an input is statically used, maybe used, or unused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueUsage { Used, Maybe, Unused }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputDesc {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
    pub usage: ValueUsage,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputDesc {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
}

/// Stand-in for a lazy function as seen by the graph: name and sockets.
pub trait LazyFunction: Send + Sync {
    fn name(&self) -> &str;
    fn inputs(&self) -> &[InputDesc];
    fn outputs(&self) -> &[OutputDesc];
}

/// Simple owned lazy-function description implementing [`LazyFunction`].
#[derive(Debug, Clone)]
pub struct FunctionDesc {
    pub name: String,
    pub inputs: Vec<InputDesc>,
    pub outputs: Vec<OutputDesc>,
}
impl LazyFunction for FunctionDesc {
    fn name(&self) -> &str { &self.name }
    fn inputs(&self) -> &[InputDesc] { &self.inputs }
    fn outputs(&self) -> &[OutputDesc] { &self.outputs }
}

/// Handle to a node inside a [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);
/// Handle to a socket inside a [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SocketId(pub usize);

struct SocketData {
    node: NodeId,
    cpp_type: CppType,
    is_input: bool,
    index_in_node: i32,
    index_in_graph: i32,
    origin: Option<SocketId>,
    default_value: Option<Arc<dyn Any + Send + Sync>>,
    targets: Vec<SocketId>,
}

enum NodeKind {
    Interface,
    Function(Arc<dyn LazyFunction>),
}

struct NodeData {
    kind: NodeKind,
    inputs: Vec<SocketId>,
    outputs: Vec<SocketId>,
    index_in_graph: i32,
    socket_names: Vec<String>,
}

/// Borrowed view of a socket (either direction).
#[derive(Clone, Copy)]
pub struct Socket<'g> { graph: &'g Graph, id: SocketId }
/// Borrowed view of an input socket.
#[derive(Clone, Copy)]
pub struct InputSocket<'g> { graph: &'g Graph, id: SocketId }
/// Borrowed view of an output socket.
#[derive(Clone, Copy)]
pub struct OutputSocket<'g> { graph: &'g Graph, id: SocketId }
/// Borrowed view of a node (either kind).
#[derive(Clone, Copy)]
pub struct Node<'g> { graph: &'g Graph, id: NodeId }
/// Borrowed view of a function node.
#[derive(Clone, Copy)]
pub struct FunctionNode<'g> { graph: &'g Graph, id: NodeId }
/// Borrowed view of an interface node.
#[derive(Clone, Copy)]
pub struct InterfaceNode<'g> { graph: &'g Graph, id: NodeId }

/// Graph interface inputs are output sockets on the input node.
pub type GraphInputSocket<'g> = OutputSocket<'g>;
/// Graph interface outputs are input sockets on the output node.
pub type GraphOutputSocket<'g> = InputSocket<'g>;

impl<'g> Socket<'g> {
    fn data(&self) -> &'g SocketData { &self.graph.sockets[self.id.0] }
    pub fn id(&self) -> SocketId { self.id }
    pub fn is_input(&self) -> bool { self.data().is_input }
    pub fn is_output(&self) -> bool { !self.data().is_input }
    /// Index among the node's sockets of the same direction.
    pub fn index(&self) -> i32 { self.data().index_in_node }
    pub fn index_in_graph(&self) -> i32 { self.data().index_in_graph }
    pub fn as_input(&self) -> InputSocket<'g> {
        assert!(self.is_input(), "socket is not an input");
        InputSocket { graph: self.graph, id: self.id }
    }
    pub fn as_output(&self) -> OutputSocket<'g> {
        assert!(self.is_output(), "socket is not an output");
        OutputSocket { graph: self.graph, id: self.id }
    }
    pub fn node(&self) -> Node<'g> { Node { graph: self.graph, id: self.data().node } }
    pub fn cpp_type(&self) -> &CppType { &self.data().cpp_type }
    pub fn name(&self) -> String { self.graph.socket_name(self.id) }
    pub fn detailed_name(&self) -> String {
        format!("{}.{}", self.node().name(), self.name())
    }
}

impl<'g> InputSocket<'g> {
    pub fn socket(&self) -> Socket<'g> { Socket { graph: self.graph, id: self.id } }
    pub fn id(&self) -> SocketId { self.id }
    /// Linked output socket feeding this input, if any.
    pub fn origin(&self) -> Option<OutputSocket<'g>> {
        self.graph.sockets[self.id.0].origin
            .map(|id| OutputSocket { graph: self.graph, id })
    }
    /// Value used when this input is needed but unlinked.
    pub fn default_value(&self) -> Option<&(dyn Any + Send + Sync)> {
        self.graph.sockets[self.id.0].default_value.as_deref()
    }
}

impl<'g> OutputSocket<'g> {
    pub fn socket(&self) -> Socket<'g> { Socket { graph: self.graph, id: self.id } }
    pub fn id(&self) -> SocketId { self.id }
    /// Input sockets this output feeds.
    pub fn targets(&self) -> Vec<InputSocket<'g>> {
        self.graph.sockets[self.id.0].targets.iter()
            .map(|&id| InputSocket { graph: self.graph, id }).collect()
    }
}

impl<'g> Node<'g> {
    fn data(&self) -> &'g NodeData { &self.graph.nodes[self.id.0] }
    pub fn id(&self) -> NodeId { self.id }
    pub fn is_interface(&self) -> bool { matches!(self.data().kind, NodeKind::Interface) }
    pub fn is_function(&self) -> bool { matches!(self.data().kind, NodeKind::Function(_)) }
    pub fn index_in_graph(&self) -> i32 { self.data().index_in_graph }
    pub fn inputs(&self) -> Vec<InputSocket<'g>> {
        self.data().inputs.iter().map(|&id| InputSocket { graph: self.graph, id }).collect()
    }
    pub fn outputs(&self) -> Vec<OutputSocket<'g>> {
        self.data().outputs.iter().map(|&id| OutputSocket { graph: self.graph, id }).collect()
    }
    pub fn input(&self, index: usize) -> InputSocket<'g> {
        InputSocket { graph: self.graph, id: self.data().inputs[index] }
    }
    pub fn output(&self, index: usize) -> OutputSocket<'g> {
        OutputSocket { graph: self.graph, id: self.data().outputs[index] }
    }
    pub fn name(&self) -> String { self.graph.node_name(self.id) }
    pub fn as_function(&self) -> FunctionNode<'g> {
        assert!(self.is_function(), "node is not a function node");
        FunctionNode { graph: self.graph, id: self.id }
    }
    pub fn as_interface(&self) -> InterfaceNode<'g> {
        assert!(self.is_interface(), "node is not an interface node");
        InterfaceNode { graph: self.graph, id: self.id }
    }
}

impl<'g> FunctionNode<'g> {
    pub fn node(&self) -> Node<'g> { Node { graph: self.graph, id: self.id } }
    pub fn function(&self) -> &'g dyn LazyFunction {
        match &self.graph.nodes[self.id.0].kind {
            NodeKind::Function(f) => f.as_ref(),
            NodeKind::Interface => panic!("interface node has no function"),
        }
    }
}

impl<'g> InterfaceNode<'g> {
    pub fn node(&self) -> Node<'g> { Node { graph: self.graph, id: self.id } }
    pub fn socket_names(&self) -> &'g [String] {
        &self.graph.nodes[self.id.0].socket_names
    }
}

/// Stand-in for a dot-export directed edge collecting attributes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DirectedEdge {
    pub attributes: Vec<(String, String)>,
}
impl DirectedEdge {
    pub fn set_attribute(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.attributes.push((key.into(), value.into()));
    }
}

/// Options customizing dot-graph generation.
pub trait ToDotOptions {
    fn socket_name(&self, socket: Socket<'_>) -> String { socket.name() }
    fn socket_font_color(&self, _socket: Socket<'_>) -> Option<String> { None }
    fn add_edge_attributes(&self, _from: OutputSocket<'_>, _to: InputSocket<'_>,
                           _edge: &mut DirectedEdge) {}
}
/// Default dot options.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultToDotOptions;
impl ToDotOptions for DefaultToDotOptions {}

/// Container of nodes and links between their sockets. The first two
/// nodes are always the interface input and output nodes.
pub struct Graph {
    name: String,
    nodes: Vec<NodeData>,
    sockets: Vec<SocketData>,
    graph_input_node: NodeId,
    graph_output_node: NodeId,
    graph_inputs: Vec<SocketId>,
    graph_outputs: Vec<SocketId>,
    socket_num: i32,
}

impl Graph {
    pub fn new(name: impl Into<String>) -> Self {
        let mut graph = Self {
            name: name.into(), nodes: Vec::new(), sockets: Vec::new(),
            graph_input_node: NodeId(0), graph_output_node: NodeId(1),
            graph_inputs: Vec::new(), graph_outputs: Vec::new(), socket_num: 0,
        };
        graph.push_node(NodeKind::Interface);
        graph.push_node(NodeKind::Interface);
        graph
    }
    pub fn with_default_name() -> Self { Self::new("unknown") }

    fn push_node(&mut self, kind: NodeKind) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(NodeData { kind, inputs: Vec::new(), outputs: Vec::new(),
                                   index_in_graph: -1, socket_names: Vec::new() });
        id
    }
    fn push_socket(&mut self, node: NodeId, cpp_type: CppType, is_input: bool) -> SocketId {
        let id = SocketId(self.sockets.len());
        let index_in_node = if is_input {
            self.nodes[node.0].inputs.len()
        } else {
            self.nodes[node.0].outputs.len()
        } as i32;
        self.sockets.push(SocketData {
            node, cpp_type, is_input, index_in_node, index_in_graph: -1,
            origin: None, default_value: None, targets: Vec::new(),
        });
        if is_input {
            self.nodes[node.0].inputs.push(id);
        } else {
            self.nodes[node.0].outputs.push(id);
        }
        id
    }

    pub fn name(&self) -> &str { &self.name }
    pub fn nodes(&self) -> Vec<Node<'_>> {
        (0..self.nodes.len()).map(|i| Node { graph: self, id: NodeId(i) }).collect()
    }
    pub fn function_nodes(&self) -> Vec<FunctionNode<'_>> {
        (2..self.nodes.len()).map(|i| FunctionNode { graph: self, id: NodeId(i) }).collect()
    }
    pub fn node(&self, id: NodeId) -> Node<'_> { Node { graph: self, id } }
    pub fn socket(&self, id: SocketId) -> Socket<'_> { Socket { graph: self, id } }
    pub fn graph_input_node(&self) -> InterfaceNode<'_> {
        InterfaceNode { graph: self, id: self.graph_input_node }
    }
    pub fn graph_output_node(&self) -> InterfaceNode<'_> {
        InterfaceNode { graph: self, id: self.graph_output_node }
    }
    pub fn graph_inputs(&self) -> Vec<GraphInputSocket<'_>> {
        self.graph_inputs.iter().map(|&id| OutputSocket { graph: self, id }).collect()
    }
    pub fn graph_outputs(&self) -> Vec<GraphOutputSocket<'_>> {
        self.graph_outputs.iter().map(|&id| InputSocket { graph: self, id }).collect()
    }
    pub fn socket_num(&self) -> i32 { self.socket_num }

    fn node_name(&self, id: NodeId) -> String {
        match &self.nodes[id.0].kind {
            NodeKind::Function(f) => f.name().to_string(),
            NodeKind::Interface if id == self.graph_input_node => "Graph Input".to_string(),
            NodeKind::Interface => "Graph Output".to_string(),
        }
    }
    fn socket_name(&self, id: SocketId) -> String {
        let socket = &self.sockets[id.0];
        let node = &self.nodes[socket.node.0];
        match &node.kind {
            NodeKind::Function(f) => {
                if socket.is_input {
                    f.inputs()[socket.index_in_node as usize].debug_name.to_string()
                } else {
                    f.outputs()[socket.index_in_node as usize].debug_name.to_string()
                }
            }
            NodeKind::Interface => node.socket_names
                .get(socket.index_in_node as usize).cloned().unwrap_or_default(),
        }
    }

    /// Add a function node whose sockets match the given function.
    pub fn add_function(&mut self, function: Arc<dyn LazyFunction>) -> NodeId {
        let inputs: Vec<CppType> = function.inputs().iter().map(|i| i.cpp_type).collect();
        let outputs: Vec<CppType> = function.outputs().iter().map(|o| o.cpp_type).collect();
        let node = self.push_node(NodeKind::Function(function));
        for cpp_type in inputs { self.push_socket(node, cpp_type, true); }
        for cpp_type in outputs { self.push_socket(node, cpp_type, false); }
        node
    }

    /// Add an input to the graph interface.
    pub fn add_input(&mut self, cpp_type: CppType, name: impl Into<String>) -> SocketId {
        let socket = self.push_socket(self.graph_input_node, cpp_type, false);
        self.nodes[self.graph_input_node.0].socket_names.push(name.into());
        self.graph_inputs.push(socket);
        socket
    }
    /// Add an output to the graph interface.
    pub fn add_output(&mut self, cpp_type: CppType, name: impl Into<String>) -> SocketId {
        let socket = self.push_socket(self.graph_output_node, cpp_type, true);
        self.nodes[self.graph_output_node.0].socket_names.push(name.into());
        self.graph_outputs.push(socket);
        socket
    }

    /// Link an output socket to an input socket of the same type. The
    /// input must not be linked already.
    pub fn add_link(&mut self, from: SocketId, to: SocketId) {
        assert!(!self.sockets[from.0].is_input, "link source must be an output socket");
        assert!(self.sockets[to.0].is_input, "link target must be an input socket");
        assert_eq!(self.sockets[from.0].cpp_type, self.sockets[to.0].cpp_type,
                   "linked sockets must have the same type");
        assert!(self.sockets[to.0].origin.is_none(), "input socket is already linked");
        self.sockets[to.0].origin = Some(from);
        self.sockets[from.0].targets.push(to);
    }

    /// Remove the link into `socket`, if it has one.
    pub fn clear_origin(&mut self, socket: SocketId) {
        if let Some(origin) = self.sockets[socket.0].origin.take() {
            self.sockets[origin.0].targets.retain(|&t| t != socket);
        }
    }

    /// Set (or clear) the default value of an input socket.
    pub fn set_default_value(&mut self, socket: SocketId,
                             value: Option<Arc<dyn Any + Send + Sync>>) {
        assert!(self.sockets[socket.0].is_input, "default value needs an input socket");
        self.sockets[socket.0].default_value = value;
    }

    pub fn update_node_indices(&mut self) {
        for (i, node) in self.nodes.iter_mut().enumerate() {
            node.index_in_graph = i as i32;
        }
    }
    pub fn update_socket_indices(&mut self) {
        for (i, socket) in self.sockets.iter_mut().enumerate() {
            socket.index_in_graph = i as i32;
        }
        self.socket_num = self.sockets.len() as i32;
    }
    pub fn node_indices_are_valid(&self) -> bool {
        self.nodes.iter().enumerate().all(|(i, n)| n.index_in_graph == i as i32)
    }

    /// Generate a dot graph string for debugging/visualization.
    pub fn to_dot(&self, options: &dyn ToDotOptions) -> String {
        fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
        let mut out = format!("digraph \"{}\" {{\n", escape(&self.name));
        for node in self.nodes() {
            let mut label = escape(&node.name());
            for input in node.inputs() {
                let name = escape(&options.socket_name(input.socket()));
                label.push_str(&format!("|<i{}> {}", input.socket().index(), name));
            }
            for output in node.outputs() {
                let name = escape(&options.socket_name(output.socket()));
                label.push_str(&format!("|<o{}> {}", output.socket().index(), name));
            }
            out.push_str(&format!(
                "  n{} [shape=record, label=\"{}\"];\n", node.id().0, label));
        }
        for (socket_index, socket) in self.sockets.iter().enumerate() {
            if let Some(origin) = socket.origin {
                let from = OutputSocket { graph: self, id: origin };
                let to = InputSocket { graph: self, id: SocketId(socket_index) };
                let mut edge = DirectedEdge::default();
                options.add_edge_attributes(from, to, &mut edge);
                if let Some(color) = options.socket_font_color(from.socket()) {
                    edge.set_attribute("color", color);
                }
                let attrs: Vec<String> = edge.attributes.iter()
                    .map(|(k, v)| format!("{}=\"{}\"", k, escape(v))).collect();
                out.push_str(&format!(
                    "  n{}:o{} -> n{}:i{}{};\n",
                    self.sockets[origin.0].node.0, self.sockets[origin.0].index_in_node,
                    socket.node.0, socket.index_in_node,
                    if attrs.is_empty() { String::new() }
                    else { format!(" [{}]", attrs.join(", ")) }));
            }
        }
        out.push_str("}\n");
        out
    }
    pub fn to_dot_default(&self) -> String { self.to_dot(&DefaultToDotOptions) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_function() -> Arc<dyn LazyFunction> {
        Arc::new(FunctionDesc {
            name: "Add".to_string(),
            inputs: vec![
                InputDesc { debug_name: "A", cpp_type: CppType::of::<i32>(),
                            usage: ValueUsage::Used },
                InputDesc { debug_name: "B", cpp_type: CppType::of::<i32>(),
                            usage: ValueUsage::Used },
            ],
            outputs: vec![OutputDesc { debug_name: "Value",
                                       cpp_type: CppType::of::<i32>() }],
        })
    }

    #[test]
    fn build_link_and_index_graph() {
        let mut graph = Graph::new("test");
        let in_a = graph.add_input(CppType::of::<i32>(), "A");
        let out = graph.add_output(CppType::of::<i32>(), "Value");
        let node = graph.add_function(add_function());
        let node_inputs: Vec<SocketId> =
            graph.node(node).inputs().iter().map(|s| s.id()).collect();
        let node_output = graph.node(node).output(0).id();
        graph.add_link(in_a, node_inputs[0]);
        graph.set_default_value(node_inputs[1], Some(Arc::new(5i32)));
        graph.add_link(node_output, out);
        graph.update_node_indices();
        graph.update_socket_indices();

        assert!(graph.node_indices_are_valid());
        assert_eq!(graph.socket_num(), 5);
        assert_eq!(graph.function_nodes().len(), 1);
        assert!(graph.node(node).is_function());
        assert!(graph.graph_input_node().node().is_interface());
        assert_eq!(graph.socket(in_a).name(), "A");
        assert_eq!(graph.socket(node_inputs[1]).detailed_name(), "Add.B");
        assert_eq!(graph.socket(out).as_input().origin().map(|s| s.id()),
                   Some(node_output));
        assert_eq!(graph.socket(node_output).as_output().targets().len(), 1);
        assert_eq!(graph.socket(node_inputs[1]).as_input().default_value()
                       .and_then(|v| v.downcast_ref::<i32>()), Some(&5));

        let dot = graph.to_dot_default();
        assert!(dot.contains("digraph \"test\""));
        assert!(dot.contains("->"));

        graph.clear_origin(node_inputs[0]);
        assert!(graph.socket(node_inputs[0]).as_input().origin().is_none());
        assert!(graph.socket(in_a).as_output().targets().is_empty());
    }

    #[test]
    #[should_panic]
    fn link_type_mismatch_panics() {
        let mut graph = Graph::new("bad");
        let input = graph.add_input(CppType::of::<f32>(), "F");
        let node = graph.add_function(add_function());
        let target = graph.node(node).input(0).id();
        graph.add_link(input, target);
    }
}
