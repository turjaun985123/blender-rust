// Rust port of upstream Blender file `source/blender/functions/tests/FN_lazy_function_test.cc`.
// Lazy-function tests: simple add, side effects, graph with cycle (partial evaluation).
// Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/tests/FN_lazy_function_test.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written-partial: gtest cases recreated as Rust tests over a simplified graph executor";

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueUsage { Used, Maybe, Unused }

pub struct NodeParams {
    inputs: Vec<Option<i32>>,
    outputs: Vec<Option<i32>>,
    set_outputs: Vec<bool>,
    pub requested_missing: Vec<usize>,
}
impl NodeParams {
    pub fn get_input(&self, index: usize) -> i32 {
        self.inputs[index].expect("input available")
    }
    pub fn try_get_input(&self, index: usize) -> Option<i32> { self.inputs[index] }
    pub fn try_get_input_or_request(&mut self, index: usize) -> Option<i32> {
        if self.inputs[index].is_none() && !self.requested_missing.contains(&index) {
            self.requested_missing.push(index);
        }
        self.inputs[index]
    }
    pub fn set_output(&mut self, index: usize, value: i32) {
        self.outputs[index] = Some(value);
        self.set_outputs[index] = true;
    }
    pub fn output_was_set(&self, index: usize) -> bool { self.set_outputs[index] }
}

pub type NodeFn = Rc<dyn Fn(&mut NodeParams)>;

pub struct LazyFunctionDesc {
    pub name: String,
    pub inputs: Vec<(String, ValueUsage)>,
    pub outputs: Vec<String>,
    pub allow_missing_requested_inputs: bool,
    pub function: NodeFn,
    /// Output -> input dependencies; default all inputs.
    pub output_dependencies: Option<Vec<Vec<usize>>>,
}
impl LazyFunctionDesc {
    pub fn possible_output_dependencies(&self, output_index: usize) -> Vec<usize> {
        match &self.output_dependencies {
            Some(deps) => deps[output_index].clone(),
            None => (0..self.inputs.len()).collect(),
        }
    }
}

pub fn add_lazy_function() -> LazyFunctionDesc {
    LazyFunctionDesc {
        name: "Add".into(),
        inputs: vec![("A".into(), ValueUsage::Used), ("B".into(), ValueUsage::Used)],
        outputs: vec!["Result".into()],
        allow_missing_requested_inputs: false,
        function: Rc::new(|params| {
            let result = params.get_input(0) + params.get_input(1);
            params.set_output(0, result);
        }),
        output_dependencies: None,
    }
}

/// Eager execution with all inputs provided.
pub fn execute_eagerly(function: &LazyFunctionDesc, inputs: Vec<i32>) -> Vec<i32> {
    assert_eq!(function.inputs.len(), inputs.len());
    let mut params = NodeParams {
        inputs: inputs.into_iter().map(Some).collect(),
        outputs: vec![None; function.outputs.len()],
        set_outputs: vec![false; function.outputs.len()],
        requested_missing: Vec::new(),
    };
    (function.function)(&mut params);
    assert!(params.set_outputs.iter().all(|set| *set));
    params.outputs.into_iter().map(|v| v.unwrap()).collect()
}

#[derive(Clone)]
pub struct Socket {
    pub node: usize,
    pub index_in_node: usize,
    pub is_input: bool,
    pub origin: Option<usize>,
    pub default_value: Option<i32>,
}
pub struct Node {
    pub function: Option<Rc<LazyFunctionDesc>>,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub is_interface: bool,
}
pub struct Graph {
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub graph_inputs: Vec<usize>,
    pub graph_outputs: Vec<usize>,
}
impl Graph {
    pub fn new() -> Self {
        let interface = || Node { function: None, inputs: Vec::new(),
            outputs: Vec::new(), is_interface: true };
        Self { nodes: vec![interface(), interface()], sockets: Vec::new(),
            graph_inputs: Vec::new(), graph_outputs: Vec::new() }
    }
    fn add_socket(&mut self, node: usize, index: usize, is_input: bool) -> usize {
        self.sockets.push(Socket { node, index_in_node: index, is_input,
            origin: None, default_value: None });
        self.sockets.len() - 1
    }
    pub fn add_input(&mut self) -> usize {
        let index = self.graph_inputs.len();
        let socket = self.add_socket(0, index, false);
        self.graph_inputs.push(socket);
        self.nodes[0].outputs = self.graph_inputs.clone();
        socket
    }
    pub fn add_output(&mut self) -> usize {
        let index = self.graph_outputs.len();
        let socket = self.add_socket(1, index, true);
        self.graph_outputs.push(socket);
        self.nodes[1].inputs = self.graph_outputs.clone();
        socket
    }
    pub fn add_function(&mut self, function: Rc<LazyFunctionDesc>) -> usize {
        let node_index = self.nodes.len();
        let inputs = (0..function.inputs.len())
            .map(|i| self.add_socket(node_index, i, true)).collect();
        let outputs = (0..function.outputs.len())
            .map(|i| self.add_socket(node_index, i, false)).collect();
        self.nodes.push(Node { function: Some(function), inputs, outputs, is_interface: false });
        node_index
    }
    pub fn add_link(&mut self, from: usize, to: usize) {
        assert!(self.sockets[to].origin.is_none());
        self.sockets[to].origin = Some(from);
    }
    pub fn set_default_value(&mut self, socket: usize, value: i32) {
        self.sockets[socket].default_value = Some(value);
    }
}

/// Demand-driven executor supporting partial evaluation: a node may
/// run repeatedly as more of its inputs become available, which is
/// what makes the cyclic graph below terminate.
pub struct GraphExecutor {
    graph: Graph,
    side_effect_nodes: Vec<usize>,
    values: RefCell<HashMap<usize, i32>>,
    finished_outputs: RefCell<HashMap<usize, Vec<bool>>>,
    executing: RefCell<Vec<usize>>,
}
impl GraphExecutor {
    pub fn new(graph: Graph, side_effect_nodes: Vec<usize>) -> Self {
        Self { graph, side_effect_nodes,
            values: RefCell::new(HashMap::new()),
            finished_outputs: RefCell::new(HashMap::new()),
            executing: RefCell::new(Vec::new()) }
    }
    pub fn execute(&self, graph_inputs: Vec<i32>) -> Vec<Option<i32>> {
        for (index, &socket) in self.graph.graph_inputs.iter().enumerate() {
            self.values.borrow_mut().insert(socket, graph_inputs[index]);
        }
        for &node in &self.side_effect_nodes {
            self.execute_node(node);
        }
        self.graph.graph_outputs.iter()
            .map(|&socket| self.pull(socket)).collect()
    }
    fn pull(&self, input_socket: usize) -> Option<i32> {
        let origin = self.graph.sockets[input_socket].origin?;
        if let Some(value) = self.values.borrow().get(&origin) {
            return Some(*value);
        }
        let origin_node = self.graph.sockets[origin].node;
        if self.graph.nodes[origin_node].is_interface {
            return self.graph.sockets[input_socket].default_value;
        }
        self.execute_node(origin_node);
        self.values.borrow().get(&origin).copied()
            .or(self.graph.sockets[input_socket].default_value)
    }
    fn input_values(&self, node: usize) -> Vec<Option<i32>> {
        self.graph.nodes[node].inputs.iter()
            .map(|&socket| match self.graph.sockets[socket].origin {
                Some(origin) => self.values.borrow().get(&origin).copied(),
                None => self.graph.sockets[socket].default_value,
            }).collect()
    }
    fn execute_node(&self, node: usize) {
        // Re-entering a node that is already executing means its value is
        // not ready yet (cyclic demand); upstream defers such execution
        // instead of recursing.
        if self.executing.borrow().contains(&node) { return; }
        self.executing.borrow_mut().push(node);
        self.execute_node_inner(node);
        self.executing.borrow_mut().retain(|&n| n != node);
    }
    fn execute_node_inner(&self, node: usize) {
        let Some(function) = self.graph.nodes[node].function.clone() else { return };
        for _ in 0..32 {
            let mut input_values = self.input_values(node);
            if !function.allow_missing_requested_inputs {
                // Upstream requests every `Used` input before executing and
                // does not run the node until they are ready; `Maybe`
                // inputs are only computed when requested during execution.
                for (index, (_, usage)) in function.inputs.iter().enumerate() {
                    if *usage == ValueUsage::Used && input_values[index].is_none() {
                        self.pull(self.graph.nodes[node].inputs[index]);
                    }
                }
                input_values = self.input_values(node);
                if function.inputs.iter().enumerate().any(|(index, (_, usage))|
                    *usage == ValueUsage::Used && input_values[index].is_none()) {
                    return;
                }
            }
            let already_set = self.finished_outputs.borrow()
                .get(&node).cloned()
                .unwrap_or_else(|| vec![false; function.outputs.len()]);
            let mut params = NodeParams {
                inputs: input_values,
                outputs: vec![None; function.outputs.len()],
                set_outputs: already_set,
                requested_missing: Vec::new(),
            };
            (function.function)(&mut params);
            let mut progressed = false;
            for (index, &socket) in self.graph.nodes[node].outputs.iter().enumerate() {
                if params.set_outputs[index] {
                    if let Some(value) = params.outputs[index] {
                        if self.values.borrow_mut().insert(socket, value).is_none() {
                            progressed = true;
                        }
                    }
                }
            }
            self.finished_outputs.borrow_mut()
                .insert(node, params.set_outputs.clone());
            if !params.requested_missing.is_empty() {
                // Inputs requested via try_get_input_or_request are computed
                // now and the node executes again with them available
                // (upstream lazy functions are state machines that may run
                // more than once), even if it has no outputs left to set.
                for &index in &params.requested_missing {
                    self.pull(self.graph.nodes[node].inputs[index]);
                }
                let now_available = self.input_values(node);
                if params.requested_missing.iter()
                    .any(|&index| now_available[index].is_some()) {
                    continue;
                }
                return;
            }
            if params.set_outputs.iter().all(|set| *set) {
                return;
            }
            // Pull missing inputs (possibly from this same node).
            let mut pulled = false;
            for (index, &socket) in self.graph.nodes[node].inputs.iter().enumerate() {
                if params.inputs[index].is_none() {
                    if self.pull(socket).is_some() { pulled = true; }
                }
            }
            if !progressed && !pulled {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_add() {
        let outputs = execute_eagerly(&add_lazy_function(), vec![30, 5]);
        assert_eq!(outputs, vec![35]);
    }
    #[test]
    fn side_effects() {
        let destinations = Rc::new(RefCell::new((0, 0)));
        let store_destinations = destinations.clone();
        let store = Rc::new(LazyFunctionDesc {
            name: "Store Value".into(),
            inputs: vec![("A".into(), ValueUsage::Used), ("B".into(), ValueUsage::Maybe)],
            outputs: Vec::new(),
            allow_missing_requested_inputs: false,
            function: Rc::new(move |params| {
                let mut dst = store_destinations.borrow_mut();
                dst.0 = params.get_input(0);
                if let Some(value) = params.try_get_input_or_request(1) {
                    dst.1 = value;
                }
            }),
            output_dependencies: None,
        });
        let mut graph = Graph::new();
        let add = Rc::new(add_lazy_function());
        let add_node_1 = graph.add_function(add.clone());
        let add_node_2 = graph.add_function(add);
        let store_node = graph.add_function(store);
        let graph_input = graph.add_input();
        let (a1_in, a1_out) = (graph.nodes[add_node_1].inputs.clone(), graph.nodes[add_node_1].outputs[0]);
        let (a2_in, a2_out) = (graph.nodes[add_node_2].inputs.clone(), graph.nodes[add_node_2].outputs[0]);
        let store_inputs = graph.nodes[store_node].inputs.clone();
        graph.add_link(graph_input, a1_in[0]);
        graph.add_link(graph_input, a2_in[0]);
        graph.add_link(a1_out, store_inputs[0]);
        graph.add_link(a2_out, store_inputs[1]);
        graph.set_default_value(a1_in[1], 10);
        graph.set_default_value(a2_in[1], 100);
        let executor = GraphExecutor::new(graph, vec![store_node]);
        executor.execute(vec![5]);
        assert_eq!(*destinations.borrow(), (15, 105));
    }
    #[test]
    fn graph_with_cycle() {
        let function = Rc::new(LazyFunctionDesc {
            name: "Partial Evaluation".into(),
            inputs: vec![("A".into(), ValueUsage::Used), ("B".into(), ValueUsage::Used)],
            outputs: vec!["A*2".into(), "B*5".into()],
            allow_missing_requested_inputs: true,
            function: Rc::new(|params| {
                if !params.output_was_set(0) {
                    if let Some(a) = params.try_get_input(0) {
                        params.set_output(0, a * 2);
                    }
                }
                if !params.output_was_set(1) {
                    if let Some(b) = params.try_get_input(1) {
                        params.set_output(1, b * 5);
                    }
                }
            }),
            output_dependencies: Some(vec![vec![0], vec![1]]),
        });
        assert_eq!(function.possible_output_dependencies(1), vec![1]);
        let mut graph = Graph::new();
        let node = graph.add_function(function);
        let input_socket = graph.add_input();
        let output_socket = graph.add_output();
        let inputs = graph.nodes[node].inputs.clone();
        let outputs = graph.nodes[node].outputs.clone();
        graph.add_link(input_socket, inputs[0]);
        graph.add_link(outputs[0], inputs[1]);
        graph.add_link(outputs[1], output_socket);
        let executor = GraphExecutor::new(graph, Vec::new());
        let results = executor.execute(vec![10]);
        assert_eq!(results, vec![Some(10 * 2 * 5)]);
    }
}
