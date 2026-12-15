//! Rust port of upstream Blender file `source/blender/functions/intern/lazy_function_graph_executor.cc`.
//! Graph executor as a lazy function, with logger and side-effect provider defaults.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/lazy_function_graph_executor.cc";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: generic executor simplified to demand-driven evaluation in this file; Value-enum sockets";

use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueUsage { Used = 0, Maybe = 1, Unused = 2 }

/// Node-local parameter access during execution.
pub struct NodeParams {
    inputs: Vec<Option<Value>>,
    outputs: Vec<Option<Value>>,
    output_usages: Vec<ValueUsage>,
    set_outputs: Vec<bool>,
    /// Inputs that were requested but not yet available.
    pub requested_missing: Vec<usize>,
    pub unused_inputs: Vec<usize>,
    multi_threading: bool,
}
impl NodeParams {
    pub fn try_get_input(&self, index: usize) -> Option<&Value> { self.inputs[index].as_ref() }
    pub fn try_get_input_or_request(&mut self, index: usize) -> Option<&Value> {
        if self.inputs[index].is_none() && !self.requested_missing.contains(&index) {
            self.requested_missing.push(index);
        }
        self.inputs[index].as_ref()
    }
    pub fn get_input(&self, index: usize) -> &Value {
        self.inputs[index].as_ref().expect("input not available")
    }
    pub fn set_output(&mut self, index: usize, value: Value) {
        self.outputs[index] = Some(value);
        self.set_outputs[index] = true;
    }
    pub fn output_was_set(&self, index: usize) -> bool { self.set_outputs[index] }
    pub fn get_output_usage(&self, index: usize) -> ValueUsage { self.output_usages[index] }
    pub fn set_input_unused(&mut self, index: usize) {
        if !self.unused_inputs.contains(&index) { self.unused_inputs.push(index); }
    }
    pub fn try_enable_multi_threading(&mut self) -> bool {
        self.multi_threading = true;
        true
    }
}

pub type NodeFn = Rc<dyn Fn(&mut NodeParams)>;

#[derive(Clone)]
pub struct Socket {
    pub node: usize,
    pub index_in_node: usize,
    pub is_input: bool,
    pub type_name: String,
    pub name: String,
    pub origin: Option<usize>,
    pub targets: Vec<usize>,
    pub default_value: Option<Value>,
    /// Declared usage for function inputs.
    pub usage: ValueUsage,
}
pub struct Node {
    pub name: String,
    pub function: Option<NodeFn>,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub is_interface: bool,
}
pub struct Graph {
    pub name: String,
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub graph_inputs: Vec<usize>,
    pub graph_outputs: Vec<usize>,
}
impl Graph {
    pub fn new(name: &str) -> Self {
        let interface = || Node { name: "Interface".into(), function: None,
            inputs: Vec::new(), outputs: Vec::new(), is_interface: true };
        Self { name: name.into(), nodes: vec![interface(), interface()],
            sockets: Vec::new(), graph_inputs: Vec::new(), graph_outputs: Vec::new() }
    }
    fn add_socket(&mut self, node: usize, index: usize, is_input: bool,
                  type_name: &str, name: &str, usage: ValueUsage) -> usize {
        self.sockets.push(Socket { node, index_in_node: index, is_input,
            type_name: type_name.into(), name: name.into(), origin: None,
            targets: Vec::new(), default_value: None, usage });
        self.sockets.len() - 1
    }
    pub fn add_input(&mut self, type_name: &str, name: &str) -> usize {
        let index = self.graph_inputs.len();
        let socket = self.add_socket(0, index, false, type_name, name, ValueUsage::Maybe);
        self.graph_inputs.push(socket);
        self.nodes[0].outputs = self.graph_inputs.clone();
        socket
    }
    pub fn add_output(&mut self, type_name: &str, name: &str) -> usize {
        let index = self.graph_outputs.len();
        let socket = self.add_socket(1, index, true, type_name, name, ValueUsage::Used);
        self.graph_outputs.push(socket);
        self.nodes[1].inputs = self.graph_outputs.clone();
        socket
    }
    pub fn add_function(&mut self, name: &str,
                        inputs: Vec<(&str, &str, ValueUsage)>,
                        outputs: Vec<(&str, &str)>,
                        function: NodeFn) -> usize {
        let node_index = self.nodes.len();
        let mut input_sockets = Vec::new();
        for (i, (n, t, usage)) in inputs.iter().enumerate() {
            input_sockets.push(self.add_socket(node_index, i, true, t, n, *usage));
        }
        let mut output_sockets = Vec::new();
        for (i, (n, t)) in outputs.iter().enumerate() {
            output_sockets.push(self.add_socket(node_index, i, false, t, n, ValueUsage::Maybe));
        }
        self.nodes.push(Node { name: name.into(), function: Some(function),
            inputs: input_sockets, outputs: output_sockets, is_interface: false });
        node_index
    }
    pub fn add_link(&mut self, from: usize, to: usize) {
        assert!(self.sockets[to].origin.is_none());
        assert_eq!(self.sockets[from].type_name, self.sockets[to].type_name);
        self.sockets[to].origin = Some(from);
        self.sockets[from].targets.push(to);
    }
    pub fn set_default_value(&mut self, socket: usize, value: Value) {
        self.sockets[socket].default_value = Some(value);
    }
}

/// Executor storage created per execution (upstream: generic executor
/// instance in linear-allocator storage).
#[derive(Default)]
pub struct ExecutorStorage {
    pub executed_nodes: Vec<String>,
    pub socket_values: HashMap<usize, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoggingEnabledState { pub enabled: bool }

/// Logging hooks; all defaults do nothing, logging is enabled.
pub trait GraphExecutorLogger {
    fn get_logging_enabled_state(&self) -> LoggingEnabledState {
        LoggingEnabledState { enabled: true }
    }
    fn log_socket_value(&self, _socket: usize, _value: &Value) {}
    fn log_before_node_execute(&self, _node: usize) {}
    fn log_after_node_execute(&self, _node: usize) {}
    fn dump_when_outputs_are_missing(&self, _node: usize, _missing: &[usize]) {}
    fn dump_when_input_is_set_twice(&self, _target: usize, _from: usize) {}
}
pub struct DefaultLogger;
impl GraphExecutorLogger for DefaultLogger {}

/// Which nodes must run for their side effects; default: none.
pub trait GraphExecutorSideEffectProvider {
    fn get_nodes_with_side_effects(&self) -> Vec<usize> { Vec::new() }
}
pub struct DefaultSideEffectProvider;
impl GraphExecutorSideEffectProvider for DefaultSideEffectProvider {}

#[derive(Clone, Debug)]
pub struct ExecutorInput { pub debug_name: String, pub type_name: String, pub usage: ValueUsage }
#[derive(Clone, Debug)]
pub struct ExecutorOutput { pub debug_name: String, pub type_name: String }

pub struct GraphExecutor {
    graph: Graph,
    graph_inputs: Vec<usize>,
    graph_outputs: Vec<usize>,
    graph_input_index_by_socket: HashMap<usize, usize>,
    graph_output_index_by_socket: HashMap<usize, usize>,
    inputs: Vec<ExecutorInput>,
    outputs: Vec<ExecutorOutput>,
    side_effect_nodes: Vec<usize>,
}
impl GraphExecutor {
    pub fn new(graph: Graph) -> Self {
        let inputs = graph.graph_inputs.clone();
        let outputs = graph.graph_outputs.clone();
        Self::with_sockets(graph, inputs, outputs, Vec::new())
    }
    pub fn with_sockets(graph: Graph, graph_inputs: Vec<usize>, graph_outputs: Vec<usize>,
                        side_effect_nodes: Vec<usize>) -> Self {
        let mut inputs = Vec::new();
        let mut input_index = HashMap::new();
        for (i, &socket) in graph_inputs.iter().enumerate() {
            assert!(graph.nodes[graph.sockets[socket].node].is_interface);
            inputs.push(ExecutorInput {
                debug_name: "In".into(),
                type_name: graph.sockets[socket].type_name.clone(),
                usage: ValueUsage::Maybe,
            });
            input_index.insert(socket, i);
        }
        let mut outputs = Vec::new();
        let mut output_index = HashMap::new();
        for (i, &socket) in graph_outputs.iter().enumerate() {
            assert!(graph.nodes[graph.sockets[socket].node].is_interface);
            outputs.push(ExecutorOutput {
                debug_name: "Out".into(),
                type_name: graph.sockets[socket].type_name.clone(),
            });
            output_index.insert(socket, i);
        }
        Self { graph, graph_inputs, graph_outputs,
            graph_input_index_by_socket: input_index,
            graph_output_index_by_socket: output_index,
            inputs, outputs, side_effect_nodes }
    }
    pub fn name(&self) -> &str { &self.graph.name }
    pub fn inputs(&self) -> &[ExecutorInput] { &self.inputs }
    pub fn outputs(&self) -> &[ExecutorOutput] { &self.outputs }
    /// Requested inputs may be missing; the executor asks for them.
    pub fn allow_missing_requested_inputs(&self) -> bool { true }
    pub fn input_name(&self, index: usize) -> String {
        self.graph.sockets[self.graph_inputs[index]].name.clone()
    }
    pub fn output_name(&self, index: usize) -> String {
        self.graph.sockets[self.graph_outputs[index]].name.clone()
    }
    pub fn graph_input_index(&self, socket: usize) -> Option<usize> {
        self.graph_input_index_by_socket.get(&socket).copied()
    }
    pub fn graph_output_index(&self, socket: usize) -> Option<usize> {
        self.graph_output_index_by_socket.get(&socket).copied()
    }

    pub fn init_storage(&self) -> ExecutorStorage { ExecutorStorage::default() }
    pub fn destruct_storage(&self, _storage: ExecutorStorage) {}

    /// Demand-driven execution: pull each used graph output, running
    /// origin nodes recursively; side-effect nodes run unconditionally.
    pub fn execute(&self, storage: &mut ExecutorStorage,
                   graph_inputs: Vec<Option<Value>>,
                   output_usages: &[ValueUsage]) -> Vec<Option<Value>> {
        for (index, &socket) in self.graph_inputs.iter().enumerate() {
            if let Some(value) = graph_inputs.get(index).cloned().flatten() {
                storage.socket_values.insert(socket, value);
            }
        }
        for &node in &self.side_effect_nodes {
            self.execute_node(storage, node);
        }
        let mut results = Vec::new();
        for (index, &socket) in self.graph_outputs.iter().enumerate() {
            let usage = output_usages.get(index).copied().unwrap_or(ValueUsage::Used);
            if usage == ValueUsage::Unused {
                results.push(None);
                continue;
            }
            results.push(self.pull_socket(storage, socket));
        }
        results
    }

    fn pull_socket(&self, storage: &mut ExecutorStorage, input_socket: usize) -> Option<Value> {
        let origin = self.graph.sockets[input_socket].origin?;
        if let Some(value) = storage.socket_values.get(&origin) {
            return Some(value.clone());
        }
        let origin_node = self.graph.sockets[origin].node;
        if self.graph.nodes[origin_node].is_interface {
            return self.graph.sockets[input_socket].default_value.clone();
        }
        self.execute_node(storage, origin_node);
        storage.socket_values.get(&origin).cloned()
            .or_else(|| self.graph.sockets[input_socket].default_value.clone())
    }

    fn execute_node(&self, storage: &mut ExecutorStorage, node: usize) {
        let Some(function) = self.graph.nodes[node].function.clone() else { return };
        // Gather inputs, pulling origins for always-used inputs and
        // defaults for unlinked ones; retry while requests are unmet.
        for _ in 0..16 {
            let mut input_values: Vec<Option<Value>> = Vec::new();
            for &socket in &self.graph.nodes[node].inputs {
                let value = match self.graph.sockets[socket].origin {
                    Some(origin) => storage.socket_values.get(&origin).cloned(),
                    None => self.graph.sockets[socket].default_value.clone(),
                };
                input_values.push(value);
            }
            let mut params = NodeParams {
                inputs: input_values,
                outputs: vec![None; self.graph.nodes[node].outputs.len()],
                output_usages: vec![ValueUsage::Used; self.graph.nodes[node].outputs.len()],
                set_outputs: vec![false; self.graph.nodes[node].outputs.len()],
                requested_missing: Vec::new(),
                unused_inputs: Vec::new(),
                multi_threading: false,
            };
            function(&mut params);
            for (index, &socket) in self.graph.nodes[node].outputs.iter().enumerate() {
                if params.set_outputs[index] {
                    if let Some(value) = params.outputs[index].clone() {
                        storage.socket_values.insert(socket, value);
                    }
                }
            }
            if params.requested_missing.is_empty() {
                storage.executed_nodes.push(self.graph.nodes[node].name.clone());
                return;
            }
            let mut progressed = false;
            for &index in &params.requested_missing {
                let socket = self.graph.nodes[node].inputs[index];
                if self.pull_socket(storage, socket).is_some() { progressed = true; }
            }
            if !progressed {
                storage.executed_nodes.push(self.graph.nodes[node].name.clone());
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executor_interface_and_execution() {
        let mut graph = Graph::new("double-graph");
        let input = graph.add_input("int", "Value");
        let double = graph.add_function("Double",
            vec![("In", "int", ValueUsage::Used)], vec![("Out", "int")],
            Rc::new(|params| {
                if let Some(Value::Int(v)) = params.try_get_input_or_request(0) {
                    let v = *v;
                    params.set_output(0, Value::Int(v * 2));
                }
            }));
        let output = graph.add_output("int", "Result");
        let double_input = graph.nodes[double].inputs[0];
        let double_output = graph.nodes[double].outputs[0];
        graph.add_link(input, double_input);
        graph.add_link(double_output, output);
        let executor = GraphExecutor::new(graph);
        assert_eq!(executor.name(), "double-graph");
        assert_eq!(executor.inputs()[0].debug_name, "In");
        assert_eq!(executor.inputs()[0].usage, ValueUsage::Maybe);
        assert_eq!(executor.outputs()[0].debug_name, "Out");
        assert_eq!(executor.input_name(0), "Value");
        assert_eq!(executor.output_name(0), "Result");
        assert!(executor.allow_missing_requested_inputs());
        let mut storage = executor.init_storage();
        let outputs = executor.execute(&mut storage, vec![Some(Value::Int(21))], &[ValueUsage::Used]);
        assert_eq!(outputs, vec![Some(Value::Int(42))]);
        executor.destruct_storage(storage);
        assert!(DefaultLogger.get_logging_enabled_state().enabled);
        assert!(DefaultSideEffectProvider.get_nodes_with_side_effects().is_empty());
    }
}
