// Turning a lazy-function graph into a lazy function itself, so graphs
// compose: a [`GraphExecutor`] wraps a [`Graph`] and executes it on
// demand, computing only the outputs the caller uses (plus nodes with
// side effects). Optional logger, side-effect provider and node-execute
// wrapper hooks mirror the upstream extension points.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str =
    "source/blender/functions/FN_lazy_function_graph_executor.hh";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: generic executor scheduling/threading replaced by recursive demand evaluation; preprocess layout simplified";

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
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ValueUsage { Used, Maybe, Unused }

/// Shared type-erased value flowing between sockets.
pub type Value = Arc<dyn Any + Send + Sync>;
pub fn value<T: Send + Sync + 'static>(v: T) -> Value { Arc::new(v) }

pub trait UserData: Send + Sync { fn as_any(&self) -> &dyn Any; }
pub trait LocalUserData { fn as_any(&self) -> &dyn Any; }

pub struct Context {
    storage: RefCell<Option<Box<dyn Any>>>,
    pub user_data: Option<Arc<dyn UserData>>,
    pub local_user_data: Option<Box<dyn LocalUserData>>,
}
impl Context {
    pub fn new(storage: Option<Box<dyn Any>>,
               user_data: Option<Arc<dyn UserData>>,
               local_user_data: Option<Box<dyn LocalUserData>>) -> Self {
        Self { storage: RefCell::new(storage), user_data, local_user_data }
    }
    pub fn empty() -> Self { Self::new(None, None, None) }
    pub fn take_storage(&self) -> Option<Box<dyn Any>> {
        self.storage.borrow_mut().take()
    }
    pub fn with_storage<R>(&self, f: impl FnOnce(Option<&mut dyn Any>) -> R) -> R {
        let mut guard = self.storage.borrow_mut();
        match guard.as_mut() {
            Some(s) => f(Some(s.as_mut())),
            None => f(None),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
    pub usage: ValueUsage,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub debug_name: &'static str,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
}
impl Signature {
    pub fn new(debug_name: &'static str, inputs: Vec<Input>, outputs: Vec<Output>) -> Self {
        Self { debug_name, inputs, outputs }
    }
}

/// Calling convention: pull inputs (requesting when missing), push outputs.
pub trait Params {
    fn signature(&self) -> &Signature;
    fn try_get_input_impl(&self, index: usize) -> Option<Value>;
    fn try_get_input_or_request_impl(&mut self, index: usize) -> Option<Value>;
    fn set_output_impl(&mut self, index: usize, value: Value);
    fn output_was_set_impl(&self, index: usize) -> bool;
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage;
    fn set_input_unused_impl(&mut self, index: usize);
    fn try_enable_multi_threading_impl(&mut self) -> bool { false }

    fn try_get_input(&self, index: usize) -> Option<Value> {
        assert!(index < self.signature().inputs.len());
        self.try_get_input_impl(index)
    }
    fn try_get_input_or_request(&mut self, index: usize) -> Option<Value> {
        assert!(index < self.signature().inputs.len());
        self.try_get_input_or_request_impl(index)
    }
    fn set_output(&mut self, index: usize, value: Value) {
        assert!(index < self.signature().outputs.len());
        self.set_output_impl(index, value);
    }
    fn output_was_set(&self, index: usize) -> bool {
        assert!(index < self.signature().outputs.len());
        self.output_was_set_impl(index)
    }
    fn get_output_usage(&self, index: usize) -> ValueUsage {
        assert!(index < self.signature().outputs.len());
        self.get_output_usage_impl(index)
    }
    fn set_input_unused(&mut self, index: usize) {
        assert!(index < self.signature().inputs.len());
        self.set_input_unused_impl(index);
    }
    fn try_enable_multi_threading(&mut self) -> bool {
        self.try_enable_multi_threading_impl()
    }
}

/// Typed helpers over [`Params`].
pub trait ParamsExt: Params {
    fn get_input<T: Send + Sync + 'static>(&self, index: usize) -> Option<Arc<T>> {
        self.try_get_input(index)?.downcast::<T>().ok()
    }
    fn set_output_typed<T: Send + Sync + 'static>(&mut self, index: usize, v: T) {
        self.set_output(index, value(v));
    }
}
impl<P: Params + ?Sized> ParamsExt for P {}

/// Stand-in lazy function interface.
pub trait LazyFunction: Send + Sync {
    fn signature(&self) -> &Signature;
    fn name(&self) -> String { self.signature().debug_name.to_string() }
    fn input_name(&self, index: usize) -> String {
        self.signature().inputs[index].debug_name.to_string()
    }
    fn output_name(&self, index: usize) -> String {
        self.signature().outputs[index].debug_name.to_string()
    }
    fn init_storage(&self) -> Option<Box<dyn Any>> { None }
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) { drop(storage); }
    fn execute(&self, params: &mut dyn Params, context: &Context) {
        self.execute_impl(params, context);
    }
    fn execute_impl(&self, params: &mut dyn Params, context: &Context);
}

/// Precomputed buffer layout for one graph execution (simplified form of
/// the generic executor's preprocessing data).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreprocessData {
    pub node_states_array_offset: i32,
    pub loaded_inputs_array_offset: i32,
    pub node_states_offsets: Vec<i32>,
    pub total_size: i32,
}
impl PreprocessData {
    pub fn for_graph(node_count: usize, socket_count: usize) -> Self {
        let align = std::mem::size_of::<usize>() as i32;
        let node_states_array_offset = 0;
        let loaded_inputs_array_offset = node_count as i32 * align;
        let base = loaded_inputs_array_offset
            + ((socket_count as i32 + align - 1) / align) * align;
        let node_states_offsets: Vec<i32> =
            (0..node_count).map(|i| base + i as i32 * align).collect();
        Self { node_states_array_offset, loaded_inputs_array_offset,
               total_size: base + node_count as i32 * align, node_states_offsets }
    }
}

/// One socket in the executor's graph model.
#[derive(Clone)]
pub struct GraphSocket {
    pub node: usize,
    pub is_input: bool,
    pub cpp_type: CppType,
    pub name: String,
    pub origin: Option<usize>,
    pub default_value: Option<Value>,
    pub targets: Vec<usize>,
}

/// One node in the executor's graph model. Interface nodes have no
/// function; the first two nodes are graph input and output.
pub struct GraphNode {
    pub name: String,
    pub function: Option<Arc<dyn LazyFunction>>,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
}
impl GraphNode {
    pub fn is_interface(&self) -> bool { self.function.is_none() }
    pub fn is_function(&self) -> bool { self.function.is_some() }
}

/// Minimal graph the executor runs: nodes, sockets and links, built with
/// the same operations as the graph header.
#[derive(Default)]
pub struct Graph {
    pub name: String,
    pub nodes: Vec<GraphNode>,
    pub sockets: Vec<GraphSocket>,
    pub graph_inputs: Vec<usize>,
    pub graph_outputs: Vec<usize>,
}

impl Graph {
    pub fn new(name: impl Into<String>) -> Self {
        let mut graph = Self { name: name.into(), ..Self::default() };
        graph.nodes.push(GraphNode { name: "Graph Input".into(), function: None,
                                     inputs: Vec::new(), outputs: Vec::new() });
        graph.nodes.push(GraphNode { name: "Graph Output".into(), function: None,
                                     inputs: Vec::new(), outputs: Vec::new() });
        graph
    }
    fn push_socket(&mut self, node: usize, is_input: bool, cpp_type: CppType,
                   name: String) -> usize {
        let id = self.sockets.len();
        self.sockets.push(GraphSocket { node, is_input, cpp_type, name,
                                        origin: None, default_value: None,
                                        targets: Vec::new() });
        if is_input { self.nodes[node].inputs.push(id); }
        else { self.nodes[node].outputs.push(id); }
        id
    }
    pub fn add_function(&mut self, function: Arc<dyn LazyFunction>) -> usize {
        let node = self.nodes.len();
        self.nodes.push(GraphNode { name: function.name(),
                                    function: Some(function.clone()),
                                    inputs: Vec::new(), outputs: Vec::new() });
        for input in &function.signature().inputs {
            self.push_socket(node, true, input.cpp_type, input.debug_name.to_string());
        }
        for output in &function.signature().outputs {
            self.push_socket(node, false, output.cpp_type,
                             output.debug_name.to_string());
        }
        node
    }
    pub fn add_input(&mut self, cpp_type: CppType, name: impl Into<String>) -> usize {
        let socket = self.push_socket(0, false, cpp_type, name.into());
        self.graph_inputs.push(socket);
        socket
    }
    pub fn add_output(&mut self, cpp_type: CppType, name: impl Into<String>) -> usize {
        let socket = self.push_socket(1, true, cpp_type, name.into());
        self.graph_outputs.push(socket);
        socket
    }
    pub fn add_link(&mut self, from: usize, to: usize) {
        assert!(!self.sockets[from].is_input && self.sockets[to].is_input);
        assert_eq!(self.sockets[from].cpp_type, self.sockets[to].cpp_type);
        assert!(self.sockets[to].origin.is_none(), "input already linked");
        self.sockets[to].origin = Some(from);
        self.sockets[from].targets.push(to);
    }
    pub fn set_default_value(&mut self, socket: usize, default: Option<Value>) {
        assert!(self.sockets[socket].is_input);
        self.sockets[socket].default_value = default;
    }
}

/// Which logging hooks are active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoggingEnabledState {
    pub socket_values: bool,
    pub before_node_execute: bool,
    pub after_node_execute: bool,
}
impl LoggingEnabledState {
    pub fn new(enabled: bool) -> Self {
        Self { socket_values: enabled, before_node_execute: enabled,
               after_node_execute: enabled }
    }
}
impl Default for LoggingEnabledState {
    fn default() -> Self { Self::new(true) }
}

/// Observes values produced during graph evaluation.
pub trait GraphExecutorLogger: Send + Sync {
    fn get_logging_enabled_state(&self, _context: &Context) -> LoggingEnabledState {
        LoggingEnabledState::default()
    }
    fn log_socket_value(&self, _socket: &GraphSocket, _value: &dyn Any,
                        _context: &Context) {}
    fn log_before_node_execute(&self, _node: &GraphNode, _params: &dyn Params,
                               _context: &Context) {}
    fn log_after_node_execute(&self, _node: &GraphNode, _params: &dyn Params,
                              _context: &Context) {}
    fn dump_when_outputs_are_missing(&self, _node: &GraphNode,
                                     _missing_sockets: &[usize],
                                     _context: &Context) {}
    fn dump_when_input_is_set_twice(&self, _target_socket: &GraphSocket,
                                    _from_socket: &GraphSocket,
                                    _context: &Context) {}
}

/// Reports nodes that must run for their side effects even when their
/// outputs are unused.
pub trait GraphExecutorSideEffectProvider: Send + Sync {
    fn get_nodes_with_side_effects(&self, _context: &Context) -> Vec<usize> {
        Vec::new()
    }
}

/// Wraps node execution, e.g. to adjust the context. Implementations are
/// expected to run the node's function, possibly with extra work.
pub trait GraphExecutorNodeExecuteWrapper: Send + Sync {
    fn execute_node(&self, node: &GraphNode, params: &mut dyn Params,
                    context: &Context);
}
/// Wrapper that simply executes the node's function.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultNodeExecuteWrapper;
impl GraphExecutorNodeExecuteWrapper for DefaultNodeExecuteWrapper {
    fn execute_node(&self, node: &GraphNode, params: &mut dyn Params,
                    context: &Context) {
        if let Some(function) = &node.function {
            function.execute(params, context);
        }
    }
}

/// Per-node params used while executing one graph node.
struct NodeParams {
    signature: Signature,
    inputs: Vec<Option<Value>>,
    requested: Vec<bool>,
    unused: Vec<bool>,
    outputs: Vec<Option<Value>>,
    output_usages: Vec<ValueUsage>,
}
impl Params for NodeParams {
    fn signature(&self) -> &Signature { &self.signature }
    fn try_get_input_impl(&self, index: usize) -> Option<Value> {
        self.inputs[index].clone()
    }
    fn try_get_input_or_request_impl(&mut self, index: usize) -> Option<Value> {
        self.requested[index] = true;
        self.inputs[index].clone()
    }
    fn set_output_impl(&mut self, index: usize, value: Value) {
        self.outputs[index] = Some(value);
    }
    fn output_was_set_impl(&self, index: usize) -> bool {
        self.outputs[index].is_some()
    }
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage {
        self.output_usages[index]
    }
    fn set_input_unused_impl(&mut self, index: usize) { self.unused[index] = true; }
    fn try_enable_multi_threading_impl(&mut self) -> bool { true }
}

/// State of one graph execution.
struct ExecutionState {
    socket_values: HashMap<usize, Value>,
    executed_nodes: HashSet<usize>,
    in_progress: HashSet<usize>,
}

/// A lazy function that executes a whole graph.
pub struct GraphExecutor {
    graph: Arc<Graph>,
    graph_inputs: Vec<usize>,
    graph_outputs: Vec<usize>,
    graph_input_index_by_socket_index: Vec<i32>,
    graph_output_index_by_socket_index: Vec<i32>,
    logger: Option<Arc<dyn GraphExecutorLogger>>,
    side_effect_provider: Option<Arc<dyn GraphExecutorSideEffectProvider>>,
    node_execute_wrapper: Option<Arc<dyn GraphExecutorNodeExecuteWrapper>>,
    preprocess_data: PreprocessData,
    signature: Signature,
}

pub type Logger = dyn GraphExecutorLogger;
pub type SideEffectProvider = dyn GraphExecutorSideEffectProvider;
pub type NodeExecuteWrapper = dyn GraphExecutorNodeExecuteWrapper;

impl GraphExecutor {
    pub fn new(graph: Arc<Graph>,
               logger: Option<Arc<dyn GraphExecutorLogger>>,
               side_effect_provider: Option<Arc<dyn GraphExecutorSideEffectProvider>>,
               node_execute_wrapper: Option<Arc<dyn GraphExecutorNodeExecuteWrapper>>)
        -> Self
    {
        let inputs = graph.graph_inputs.clone();
        let outputs = graph.graph_outputs.clone();
        Self::with_interface(graph, inputs, outputs, logger,
                             side_effect_provider, node_execute_wrapper)
    }

    pub fn with_interface(
        graph: Arc<Graph>,
        graph_inputs: Vec<usize>,
        graph_outputs: Vec<usize>,
        logger: Option<Arc<dyn GraphExecutorLogger>>,
        side_effect_provider: Option<Arc<dyn GraphExecutorSideEffectProvider>>,
        node_execute_wrapper: Option<Arc<dyn GraphExecutorNodeExecuteWrapper>>,
    ) -> Self {
        let mut input_index = vec![-1i32; graph.sockets.len()];
        for (i, &socket) in graph_inputs.iter().enumerate() {
            input_index[socket] = i as i32;
        }
        let mut output_index = vec![-1i32; graph.sockets.len()];
        for (i, &socket) in graph_outputs.iter().enumerate() {
            output_index[socket] = i as i32;
        }
        let signature = Signature::new("Graph Executor",
            graph_inputs.iter().map(|&s| Input {
                debug_name: "Input", cpp_type: graph.sockets[s].cpp_type,
                usage: ValueUsage::Maybe,
            }).collect(),
            graph_outputs.iter().map(|&s| Output {
                debug_name: "Output", cpp_type: graph.sockets[s].cpp_type,
            }).collect());
        let preprocess_data =
            PreprocessData::for_graph(graph.nodes.len(), graph.sockets.len());
        Self { graph, graph_inputs, graph_outputs,
               graph_input_index_by_socket_index: input_index,
               graph_output_index_by_socket_index: output_index,
               logger, side_effect_provider, node_execute_wrapper,
               preprocess_data, signature }
    }

    pub fn graph(&self) -> &Graph { &self.graph }
    pub fn preprocess_data(&self) -> &PreprocessData { &self.preprocess_data }
    pub fn graph_inputs(&self) -> &[usize] { &self.graph_inputs }
    pub fn graph_outputs(&self) -> &[usize] { &self.graph_outputs }

    fn logging_state(&self, context: &Context) -> LoggingEnabledState {
        match &self.logger {
            Some(logger) => logger.get_logging_enabled_state(context),
            None => LoggingEnabledState::new(false),
        }
    }

    fn store_socket_value(&self, state: &mut ExecutionState, socket: usize,
                          value: Value, context: &Context) {
        if let Some(existing) = state.socket_values.get(&socket) {
            if !Arc::ptr_eq(existing, &value) {
                if let Some(logger) = &self.logger {
                    logger.dump_when_input_is_set_twice(
                        &self.graph.sockets[socket], &self.graph.sockets[socket],
                        context);
                }
            }
            return;
        }
        if self.logging_state(context).socket_values {
            if let Some(logger) = &self.logger {
                logger.log_socket_value(&self.graph.sockets[socket],
                                        value.as_ref(), context);
            }
        }
        state.socket_values.insert(socket, value);
    }

    /// Evaluate the value arriving at an input socket (link or default).
    fn eval_input_socket(&self, state: &mut ExecutionState, socket: usize,
                         outer: &mut dyn Params, context: &Context) -> Option<Value> {
        if let Some(origin) = self.graph.sockets[socket].origin {
            return self.eval_output_socket(state, origin, outer, context);
        }
        self.graph.sockets[socket].default_value.clone()
    }

    /// Evaluate the value produced by an output socket.
    fn eval_output_socket(&self, state: &mut ExecutionState, socket: usize,
                          outer: &mut dyn Params, context: &Context) -> Option<Value> {
        if let Some(value) = state.socket_values.get(&socket) {
            return Some(value.clone());
        }
        let input_index = self.graph_input_index_by_socket_index[socket];
        if input_index >= 0 {
            let value = outer.try_get_input_or_request(input_index as usize)?;
            self.store_socket_value(state, socket, value.clone(), context);
            return Some(value);
        }
        let node = self.graph.sockets[socket].node;
        self.execute_node(state, node, outer, context);
        state.socket_values.get(&socket).cloned()
    }

    /// Execute one function node, feeding requested inputs on demand and
    /// re-running it until its outputs settle (lazy-function protocol).
    fn execute_node(&self, state: &mut ExecutionState, node_index: usize,
                    outer: &mut dyn Params, context: &Context) {
        if state.executed_nodes.contains(&node_index)
            || !state.in_progress.insert(node_index)
        {
            return;
        }
        let node = &self.graph.nodes[node_index];
        let Some(function) = node.function.clone() else {
            state.in_progress.remove(&node_index);
            return;
        };
        // Demand outputs that feed used graph outputs or other nodes;
        // here every output with a target is potentially used.
        let output_usages: Vec<ValueUsage> = node.outputs.iter().map(|&s| {
            if self.graph.sockets[s].targets.is_empty() {
                ValueUsage::Unused
            } else {
                ValueUsage::Maybe
            }
        }).collect();
        let mut params = NodeParams {
            signature: function.signature().clone(),
            inputs: vec![None; node.inputs.len()],
            requested: vec![false; node.inputs.len()],
            unused: vec![false; node.inputs.len()],
            outputs: vec![None; node.outputs.len()],
            output_usages,
        };
        // Statically used inputs are provided before the first run.
        for (i, input) in function.signature().inputs.iter().enumerate() {
            if input.usage == ValueUsage::Used {
                params.inputs[i] =
                    self.eval_input_socket(state, node.inputs[i], outer, context);
                params.requested[i] = true;
            }
        }
        loop {
            if self.logging_state(context).before_node_execute {
                if let Some(logger) = &self.logger {
                    logger.log_before_node_execute(node, &params, context);
                }
            }
            match &self.node_execute_wrapper {
                Some(wrapper) => wrapper.execute_node(node, &mut params, context),
                None => function.execute(&mut params, context),
            }
            if self.logging_state(context).after_node_execute {
                if let Some(logger) = &self.logger {
                    logger.log_after_node_execute(node, &params, context);
                }
            }
            // Satisfy newly requested inputs, then run again if any arrived.
            let mut progressed = false;
            for i in 0..node.inputs.len() {
                if params.requested[i] && params.inputs[i].is_none()
                    && !params.unused[i]
                {
                    if let Some(v) =
                        self.eval_input_socket(state, node.inputs[i], outer, context)
                    {
                        params.inputs[i] = Some(v);
                        progressed = true;
                    }
                }
            }
            if !progressed { break; }
        }
        let missing: Vec<usize> = node.outputs.iter().enumerate()
            .filter(|(i, &s)| params.outputs[*i].is_none()
                    && !self.graph.sockets[s].targets.is_empty())
            .map(|(_, &s)| s).collect();
        if !missing.is_empty() {
            if let Some(logger) = &self.logger {
                logger.dump_when_outputs_are_missing(node, &missing, context);
            }
        }
        for (i, output) in params.outputs.into_iter().enumerate() {
            if let Some(value) = output {
                self.store_socket_value(state, node.outputs[i], value, context);
            }
        }
        state.in_progress.remove(&node_index);
        state.executed_nodes.insert(node_index);
    }
}

/// Storage kept between executions of a graph executor.
#[derive(Debug, Default)]
pub struct ExecutorStorage {
    pub execution_count: u64,
}

impl LazyFunction for GraphExecutor {
    fn signature(&self) -> &Signature { &self.signature }
    fn input_name(&self, index: usize) -> String {
        self.graph.sockets[self.graph_inputs[index]].name.clone()
    }
    fn output_name(&self, index: usize) -> String {
        self.graph.sockets[self.graph_outputs[index]].name.clone()
    }
    fn init_storage(&self) -> Option<Box<dyn Any>> {
        Some(Box::new(ExecutorStorage::default()))
    }
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) { drop(storage); }

    fn execute_impl(&self, params: &mut dyn Params, context: &Context) {
        context.with_storage(|storage| {
            if let Some(storage) = storage {
                if let Some(storage) = storage.downcast_mut::<ExecutorStorage>() {
                    storage.execution_count += 1;
                }
            }
        });
        let mut state = ExecutionState {
            socket_values: HashMap::new(),
            executed_nodes: HashSet::new(),
            in_progress: HashSet::new(),
        };
        // Nodes with side effects run even if their outputs are unused.
        if let Some(provider) = &self.side_effect_provider {
            for node in provider.get_nodes_with_side_effects(context) {
                self.execute_node(&mut state, node, params, context);
            }
        }
        for (i, &socket) in self.graph_outputs.iter().enumerate() {
            if params.get_output_usage(i) == ValueUsage::Unused
                || params.output_was_set(i)
            {
                continue;
            }
            if let Some(value) =
                self.eval_input_socket(&mut state, socket, params, context)
            {
                params.set_output(i, value);
            }
        }
        // Mark graph inputs that were never needed as unused.
        for (i, &socket) in self.graph_inputs.iter().enumerate() {
            if !state.socket_values.contains_key(&socket) {
                params.set_input_unused(i);
            }
        }
        let _ = &self.graph_output_index_by_socket_index;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Add { signature: Signature }
    impl Add {
        fn new() -> Self {
            Self { signature: Signature::new("Add",
                vec![Input { debug_name: "A", cpp_type: CppType::of::<i32>(),
                             usage: ValueUsage::Used },
                     Input { debug_name: "B", cpp_type: CppType::of::<i32>(),
                             usage: ValueUsage::Used }],
                vec![Output { debug_name: "Value", cpp_type: CppType::of::<i32>() }]) }
        }
    }
    impl LazyFunction for Add {
        fn signature(&self) -> &Signature { &self.signature }
        fn execute_impl(&self, params: &mut dyn Params, _context: &Context) {
            if params.output_was_set(0) { return; }
            let a = params.get_input::<i32>(0).map(|v| *v).unwrap_or(0);
            let b = params.get_input::<i32>(1).map(|v| *v).unwrap_or(0);
            params.set_output_typed(0, a + b);
        }
    }

    struct OuterParams {
        signature: Signature,
        inputs: Vec<Option<Value>>,
        outputs: Vec<Option<Value>>,
        unused: Vec<bool>,
    }
    impl Params for OuterParams {
        fn signature(&self) -> &Signature { &self.signature }
        fn try_get_input_impl(&self, i: usize) -> Option<Value> {
            self.inputs[i].clone()
        }
        fn try_get_input_or_request_impl(&mut self, i: usize) -> Option<Value> {
            self.inputs[i].clone()
        }
        fn set_output_impl(&mut self, i: usize, v: Value) {
            self.outputs[i] = Some(v);
        }
        fn output_was_set_impl(&self, i: usize) -> bool { self.outputs[i].is_some() }
        fn get_output_usage_impl(&self, _i: usize) -> ValueUsage { ValueUsage::Used }
        fn set_input_unused_impl(&mut self, i: usize) { self.unused[i] = true; }
    }

    #[derive(Default)]
    struct RecordingLogger { events: Mutex<Vec<String>> }
    impl GraphExecutorLogger for RecordingLogger {
        fn log_before_node_execute(&self, node: &GraphNode, _p: &dyn Params,
                                   _c: &Context) {
            self.events.lock().unwrap().push(format!("before:{}", node.name));
        }
        fn log_socket_value(&self, socket: &GraphSocket, _v: &dyn Any, _c: &Context) {
            self.events.lock().unwrap().push(format!("socket:{}", socket.name));
        }
    }

    #[test]
    fn executes_graph_on_demand() {
        let mut graph = Graph::new("test");
        let in_a = graph.add_input(CppType::of::<i32>(), "A");
        let out = graph.add_output(CppType::of::<i32>(), "Value");
        let node = graph.add_function(Arc::new(Add::new()));
        let (node_in_a, node_in_b, node_out) = (
            graph.nodes[node].inputs[0], graph.nodes[node].inputs[1],
            graph.nodes[node].outputs[0]);
        graph.add_link(in_a, node_in_a);
        graph.set_default_value(node_in_b, Some(value(32i32)));
        graph.add_link(node_out, out);

        let logger = Arc::new(RecordingLogger::default());
        let executor = GraphExecutor::new(
            Arc::new(graph), Some(logger.clone()), None, None);
        assert_eq!(executor.input_name(0), "A");
        assert_eq!(executor.output_name(0), "Value");
        assert_eq!(executor.preprocess_data().node_states_offsets.len(), 3);

        let mut params = OuterParams {
            signature: executor.signature().clone(),
            inputs: vec![Some(value(10i32))],
            outputs: vec![None],
            unused: vec![false],
        };
        let context = Context::new(executor.init_storage(), None, None);
        executor.execute(&mut params, &context);
        let result = params.outputs[0].clone().unwrap()
            .downcast::<i32>().unwrap();
        assert_eq!(*result, 42);
        assert!(!params.unused[0]);
        assert!(logger.events.lock().unwrap()
            .iter().any(|e| e == "before:Add"));
    }
}
