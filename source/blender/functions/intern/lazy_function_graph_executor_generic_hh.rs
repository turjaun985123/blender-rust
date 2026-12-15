// Rust port of upstream Blender file `source/blender/functions/intern/lazy_function_graph_executor_generic.hh`.
// Generic demand-driven graph executor: scheduling, usage propagation, requested inputs, side effects.
// Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/lazy_function_graph_executor_generic.hh";
pub const ORIGINAL_LINES: u32 = 1504;
pub const STATUS: &str = "written-partial: single-threaded scheduler (no task pool/atomics); Value-enum sockets; logging hooks omitted";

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

/// Node scheduling states, in upstream declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum NodeScheduleState {
    NotScheduled = 0,
    Scheduled = 1,
    Running = 2,
    RunningAndRescheduled = 3,
}

#[derive(Clone, Debug)]
pub struct InputState {
    pub value: Option<Value>,
    pub usage: ValueUsage,
    pub was_ready_for_execution: bool,
}
#[derive(Clone, Debug)]
pub struct OutputState {
    pub usage: ValueUsage,
    pub usage_for_execution: ValueUsage,
    pub has_been_computed: bool,
    pub potential_target_sockets: usize,
    pub value: Option<Value>,
}
#[derive(Clone, Debug)]
pub struct NodeState {
    pub inputs: Vec<InputState>,
    pub outputs: Vec<OutputState>,
    pub missing_required_inputs: usize,
    pub node_has_finished: bool,
    pub always_used_inputs_requested: bool,
    pub storage_and_defaults_initialized: bool,
    pub has_side_effects: bool,
    pub enabled_multi_threading: bool,
    pub schedule_state: NodeScheduleState,
    pub execution_count: usize,
}

/// Priority queue of nodes ready to run: priority nodes first.
#[derive(Default)]
pub struct ScheduledNodes {
    priority: Vec<usize>,
    normal: Vec<usize>,
}
impl ScheduledNodes {
    pub fn schedule(&mut self, node: usize, is_priority: bool) {
        let queue = if is_priority { &mut self.priority } else { &mut self.normal };
        if !queue.contains(&node) { queue.push(node); }
    }
    pub fn pop(&mut self) -> Option<usize> {
        if !self.priority.is_empty() { Some(self.priority.remove(0)) }
        else if !self.normal.is_empty() { Some(self.normal.remove(0)) }
        else { None }
    }
    pub fn is_empty(&self) -> bool { self.priority.is_empty() && self.normal.is_empty() }
}

pub struct GenericGraphExecutor {
    graph: Graph,
    node_states: Vec<NodeState>,
    socket_values: HashMap<usize, Value>,
    side_effect_nodes: Vec<usize>,
    pub log: Vec<String>,
}
impl GenericGraphExecutor {
    pub fn new(graph: Graph, side_effect_nodes: Vec<usize>) -> Self {
        let node_states = graph.nodes.iter().map(|node| NodeState {
            inputs: node.inputs.iter().map(|&s| InputState {
                value: None, usage: graph.sockets[s].usage, was_ready_for_execution: false,
            }).collect(),
            outputs: node.outputs.iter().map(|&s| OutputState {
                usage: ValueUsage::Maybe,
                usage_for_execution: ValueUsage::Maybe,
                has_been_computed: false,
                potential_target_sockets: graph.sockets[s].targets.len(),
                value: None,
            }).collect(),
            missing_required_inputs: 0,
            node_has_finished: false,
            always_used_inputs_requested: false,
            storage_and_defaults_initialized: false,
            has_side_effects: side_effect_nodes.contains(
                &graph.nodes.iter().position(|n| std::ptr::eq(n, node)).unwrap_or(usize::MAX)),
            enabled_multi_threading: false,
            schedule_state: NodeScheduleState::NotScheduled,
            execution_count: 0,
        }).collect();
        Self { graph, node_states, socket_values: HashMap::new(), side_effect_nodes, log: Vec::new() }
    }
    pub fn graph(&self) -> &Graph { &self.graph }
    pub fn node_state(&self, node: usize) -> &NodeState { &self.node_states[node] }

    fn initialize_defaults(&mut self, node: usize) {
        if self.node_states[node].storage_and_defaults_initialized { return; }
        self.node_states[node].storage_and_defaults_initialized = true;
        for (index, &socket) in self.graph.nodes[node].inputs.iter().enumerate() {
            if self.graph.sockets[socket].origin.is_none() {
                if let Some(default) = self.graph.sockets[socket].default_value.clone() {
                    self.node_states[node].inputs[index].value = Some(default);
                }
            }
        }
    }

    /// Execute the graph. Graph inputs are provided positionally
    /// (`None` = not available); returns graph outputs positionally.
    /// Only outputs that are used (graph outputs and side-effect nodes)
    /// pull computation through the graph.
    pub fn execute(&mut self, graph_inputs: Vec<Option<Value>>,
                   output_usages: &[ValueUsage]) -> Vec<Option<Value>> {
        for (index, &socket) in self.graph.graph_inputs.iter().enumerate() {
            if let Some(value) = graph_inputs.get(index).cloned().flatten() {
                self.socket_values.insert(socket, value);
            }
        }
        let mut scheduled = ScheduledNodes::default();
        // Request used graph outputs.
        for index in 0..self.graph.graph_outputs.len() {
            let socket = self.graph.graph_outputs[index];
            let usage = output_usages.get(index).copied().unwrap_or(ValueUsage::Used);
            if usage == ValueUsage::Used {
                self.request_socket(socket, &mut scheduled);
            }
        }
        for &node in &self.side_effect_nodes.clone() {
            self.node_states[node].has_side_effects = true;
            self.schedule_node(node, false, &mut scheduled);
        }
        let mut guard = 0usize;
        while let Some(node) = scheduled.pop() {
            guard += 1;
            assert!(guard < 100_000, "graph execution did not settle");
            self.execute_node(node, &mut scheduled);
        }
        self.graph.graph_outputs.iter().map(|&socket| {
            self.graph.sockets[socket].origin
                .and_then(|origin| self.socket_values.get(&origin).cloned())
                .or_else(|| self.graph.sockets[socket].default_value.clone())
        }).collect()
    }

    fn request_socket(&mut self, socket: usize, scheduled: &mut ScheduledNodes) {
        // `socket` is an input socket whose value is required.
        if let Some(origin) = self.graph.sockets[socket].origin {
            let origin_node = self.graph.sockets[origin].node;
            let origin_index = self.graph.sockets[origin].index_in_node;
            self.node_states[origin_node].outputs[origin_index].usage = ValueUsage::Used;
            self.node_states[origin_node].outputs[origin_index].usage_for_execution = ValueUsage::Used;
            if !self.socket_values.contains_key(&origin) {
                self.schedule_node(origin_node, true, scheduled);
            }
        }
    }

    fn schedule_node(&mut self, node: usize, priority: bool, scheduled: &mut ScheduledNodes) {
        if self.graph.nodes[node].is_interface { return; }
        match self.node_states[node].schedule_state {
            NodeScheduleState::NotScheduled => {
                self.node_states[node].schedule_state = NodeScheduleState::Scheduled;
                scheduled.schedule(node, priority);
            }
            NodeScheduleState::Running => {
                self.node_states[node].schedule_state = NodeScheduleState::RunningAndRescheduled;
                scheduled.schedule(node, priority);
            }
            _ => scheduled.schedule(node, priority),
        }
    }

    fn execute_node(&mut self, node: usize, scheduled: &mut ScheduledNodes) {
        if self.node_states[node].node_has_finished {
            self.node_states[node].schedule_state = NodeScheduleState::NotScheduled;
            return;
        }
        self.initialize_defaults(node);
        // Pull available input values from origin sockets; request the
        // always-used ones that are missing.
        let mut missing_always_used = Vec::new();
        for (index, &socket) in self.graph.nodes[node].inputs.iter().enumerate() {
            if let Some(origin) = self.graph.sockets[socket].origin {
                if let Some(value) = self.socket_values.get(&origin).cloned() {
                    self.node_states[node].inputs[index].value = Some(value);
                    self.node_states[node].inputs[index].was_ready_for_execution = true;
                } else if self.graph.sockets[socket].usage == ValueUsage::Used {
                    missing_always_used.push(socket);
                }
            }
        }
        self.node_states[node].missing_required_inputs = missing_always_used.len();
        if !missing_always_used.is_empty() {
            self.node_states[node].always_used_inputs_requested = true;
            self.node_states[node].schedule_state = NodeScheduleState::NotScheduled;
            for socket in missing_always_used {
                self.request_socket(socket, scheduled);
            }
            // Retry after origins have run: requeue behind them.
            self.schedule_node(node, false, scheduled);
            return;
        }
        let Some(function) = self.graph.nodes[node].function.clone() else { return };
        self.node_states[node].schedule_state = NodeScheduleState::Running;
        self.node_states[node].execution_count += 1;
        self.log.push(format!("execute {}", self.graph.nodes[node].name));
        let mut params = NodeParams {
            inputs: self.node_states[node].inputs.iter().map(|i| i.value.clone()).collect(),
            outputs: vec![None; self.graph.nodes[node].outputs.len()],
            output_usages: self.node_states[node].outputs.iter()
                .map(|o| o.usage_for_execution).collect(),
            set_outputs: vec![false; self.graph.nodes[node].outputs.len()],
            requested_missing: Vec::new(),
            unused_inputs: Vec::new(),
            multi_threading: false,
        };
        function(&mut params);
        self.node_states[node].enabled_multi_threading = params.multi_threading;
        // Publish computed outputs.
        for (index, &socket) in self.graph.nodes[node].outputs.iter().enumerate() {
            if params.set_outputs[index] {
                if let Some(value) = params.outputs[index].clone() {
                    self.socket_values.insert(socket, value.clone());
                    self.node_states[node].outputs[index].value = Some(value);
                    self.node_states[node].outputs[index].has_been_computed = true;
                }
            }
        }
        for &index in &params.unused_inputs {
            self.node_states[node].inputs[index].usage = ValueUsage::Unused;
        }
        if params.requested_missing.is_empty() {
            self.node_states[node].node_has_finished = true;
            self.node_states[node].schedule_state = NodeScheduleState::NotScheduled;
            // Wake consumers waiting on this node's outputs.
            let targets: Vec<usize> = self.graph.nodes[node].outputs.iter()
                .flat_map(|&s| self.graph.sockets[s].targets.clone()).collect();
            for target in targets {
                let consumer = self.graph.sockets[target].node;
                if !self.node_states[consumer].node_has_finished {
                    self.schedule_node(consumer, false, scheduled);
                }
            }
        } else {
            // Request missing inputs and retry later.
            self.node_states[node].schedule_state = NodeScheduleState::RunningAndRescheduled;
            let missing_sockets: Vec<usize> = params.requested_missing.iter()
                .map(|&i| self.graph.nodes[node].inputs[i]).collect();
            for socket in missing_sockets {
                self.request_socket(socket, scheduled);
            }
            self.node_states[node].schedule_state = NodeScheduleState::NotScheduled;
            self.schedule_node(node, false, scheduled);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn int(v: &Value) -> i32 { match v { Value::Int(v) => *v, _ => unreachable!() } }
    #[test]
    fn demand_driven_execution() {
        let mut graph = Graph::new("g");
        let input = graph.add_input("int", "Value");
        let add = graph.add_function("Add",
            vec![("A", "int", ValueUsage::Used), ("B", "int", ValueUsage::Maybe)],
            vec![("Result", "int")],
            Rc::new(|params| {
                let a = int(params.get_input(0));
                let b = params.try_get_input_or_request(1).map(int).unwrap_or(0);
                if params.requested_missing.is_empty() {
                    params.set_output(0, Value::Int(a + b));
                }
            }));
        let unused = graph.add_function("Unused",
            vec![("A", "int", ValueUsage::Used)], vec![("Result", "int")],
            Rc::new(|params| params.set_output(0, Value::Int(999))));
        let output = graph.add_output("int", "Result");
        let add_inputs = graph.nodes[add].inputs.clone();
        graph.add_link(input, add_inputs[0]);
        graph.set_default_value(add_inputs[1], Value::Int(5));
        let unused_input = graph.nodes[unused].inputs[0];
        graph.add_link(input, unused_input);
        let add_output = graph.nodes[add].outputs[0];
        graph.add_link(add_output, output);
        let mut executor = GenericGraphExecutor::new(graph, Vec::new());
        let outputs = executor.execute(vec![Some(Value::Int(10))], &[ValueUsage::Used]);
        assert_eq!(outputs, vec![Some(Value::Int(15))]);
        // The unconnected-to-output node never ran.
        assert_eq!(executor.node_state(unused).execution_count, 0);
        assert!(executor.node_state(add).node_has_finished);
    }
    #[test]
    fn side_effect_nodes_run() {
        let mut graph = Graph::new("g");
        let input = graph.add_input("int", "Value");
        let side = graph.add_function("Side",
            vec![("A", "int", ValueUsage::Used)], vec![],
            Rc::new(|params| { let _ = params.get_input(0); }));
        let side_input = graph.nodes[side].inputs[0];
        graph.add_link(input, side_input);
        let mut executor = GenericGraphExecutor::new(graph, vec![side]);
        let outputs = executor.execute(vec![Some(Value::Int(1))], &[]);
        assert!(outputs.is_empty());
        assert_eq!(executor.node_state(side).execution_count, 1);
        assert!(executor.node_state(side).has_side_effects);
    }
}
