//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_procedure_executor.cc`.
//! Procedure executor implementation: variable states, value allocator, instruction scheduler with mask splitting.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_procedure_executor.cc";
pub const ORIGINAL_LINES: u32 = 1257;
pub const STATUS: &str = "written-partial: Value-enum variable storage; buffer reuse modelled by a free-list allocator; single-threaded scheduler";

use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }
impl Value {
    pub fn as_bool(&self) -> bool {
        match self { Value::Bool(b) => *b, _ => panic!("not bool") }
    }
    pub fn default_for(type_name: &str) -> Self {
        match type_name {
            "float" => Value::Float(0.0), "bool" => Value::Bool(false),
            "string" => Value::Str(String::new()), _ => Value::Int(0),
        }
    }
}

/// Storage forms a variable can take during execution. Discriminants
/// verified against upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueType {
    GVArray = 0,
    Span = 1,
    GVVectorArray = 2,
    GVectorArray = 3,
    OneSingle = 4,
    OneVector = 5,
}
pub const TOT_VARIABLE_VALUE_TYPES: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum VariableValue {
    /// Readonly per-index array (possibly broadcast upstream).
    GVArray(Vec<Value>),
    /// Writable per-index array.
    Span(Vec<Value>),
    GVVectorArray(Vec<Vec<Value>>),
    GVectorArray(Vec<Vec<Value>>),
    /// Single value for a one-element mask.
    OneSingle(Value),
    OneVector(Vec<Value>),
    Uninitialized,
}
impl VariableValue {
    pub fn value_type(&self) -> Option<ValueType> {
        match self {
            VariableValue::GVArray(_) => Some(ValueType::GVArray),
            VariableValue::Span(_) => Some(ValueType::Span),
            VariableValue::GVVectorArray(_) => Some(ValueType::GVVectorArray),
            VariableValue::GVectorArray(_) => Some(ValueType::GVectorArray),
            VariableValue::OneSingle(_) => Some(ValueType::OneSingle),
            VariableValue::OneVector(_) => Some(ValueType::OneVector),
            VariableValue::Uninitialized => None,
        }
    }
    pub fn get(&self, index: i64) -> &Value {
        match self {
            VariableValue::GVArray(a) | VariableValue::Span(a) => &a[index as usize],
            VariableValue::OneSingle(v) => v,
            _ => panic!("not a single-valued variable"),
        }
    }
    pub fn set(&mut self, index: i64, value: Value) {
        match self {
            VariableValue::Span(a) => a[index as usize] = value,
            VariableValue::OneSingle(v) => *v = value,
            _ => panic!("not a writable single-valued variable"),
        }
    }
    pub fn as_span_mut(&mut self) -> &mut Vec<Value> {
        match self {
            VariableValue::Span(a) => a,
            _ => panic!("not a span"),
        }
    }
    pub fn as_vectors_mut(&mut self) -> &mut Vec<Vec<Value>> {
        match self {
            VariableValue::GVectorArray(v) => v,
            _ => panic!("not a vector array"),
        }
    }
    pub fn as_vectors(&self) -> &[Vec<Value>] {
        match self {
            VariableValue::GVVectorArray(v) | VariableValue::GVectorArray(v) => v,
            VariableValue::OneVector(_) => panic!("use get_vector for one-vector"),
            _ => panic!("not a vector array"),
        }
    }
}

/// Recycles buffers of destructed variables for later variables of the
/// same type, which is what makes destruct placement matter.
#[derive(Default)]
pub struct ValueAllocator {
    free_spans: HashMap<String, Vec<Vec<Value>>>,
    free_vectors: HashMap<String, Vec<Vec<Vec<Value>>>>,
    pub allocated: usize,
    pub reused: usize,
}
impl ValueAllocator {
    pub fn obtain_span(&mut self, type_name: &str, size: usize) -> Vec<Value> {
        if let Some(buffer) = self.free_spans.get_mut(type_name)
            .and_then(|buffers| buffers.pop())
        {
            if buffer.len() == size {
                self.reused += 1;
                return buffer;
            }
        }
        self.allocated += 1;
        vec![Value::default_for(type_name); size]
    }
    pub fn release_span(&mut self, type_name: &str, buffer: Vec<Value>) {
        self.free_spans.entry(type_name.into()).or_default().push(buffer);
    }
    pub fn obtain_vectors(&mut self, type_name: &str, size: usize) -> Vec<Vec<Value>> {
        if let Some(buffer) = self.free_vectors.get_mut(type_name)
            .and_then(|buffers| buffers.pop())
        {
            if buffer.len() == size {
                self.reused += 1;
                return buffer.into_iter().map(|_| Vec::new()).collect();
            }
        }
        self.allocated += 1;
        vec![Vec::new(); size]
    }
    pub fn release_vectors(&mut self, type_name: &str, buffer: Vec<Vec<Value>>) {
        self.free_vectors.entry(type_name.into()).or_default().push(buffer);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Debug)]
pub struct DataType { pub category: DataCategory, pub type_name: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceType { Input, Output, Mutable }
#[derive(Clone, Debug)]
pub struct Variable { pub data_type: DataType, pub name: String }
#[derive(Clone, Debug)]
pub enum InstructionKind {
    Call { fn_name: String, params: Vec<usize>, next: Option<usize> },
    Branch { condition: usize, branch_true: Option<usize>, branch_false: Option<usize> },
    Destruct { variable: usize, next: Option<usize> },
    Dummy { next: Option<usize> },
    Return,
}
#[derive(Clone, Copy, Debug)]
pub struct Parameter { pub interface_type: InterfaceType, pub variable: usize }
#[derive(Clone, Debug, Default)]
pub struct Procedure {
    pub variables: Vec<Variable>,
    pub instructions: Vec<InstructionKind>,
    pub params: Vec<Parameter>,
    pub entry: Option<usize>,
}

pub struct VariableState {
    pub value: VariableValue,
    /// Mask indices for which the value is currently valid.
    pub valid_mask: Vec<i64>,
}
pub struct VariableStates {
    pub states: Vec<VariableState>,
    pub allocator: ValueAllocator,
    pub array_size: usize,
}
impl VariableStates {
    pub fn new(procedure: &Procedure, full_mask: &[i64]) -> Self {
        Self {
            states: procedure.variables.iter().map(|_| VariableState {
                value: VariableValue::Uninitialized, valid_mask: Vec::new(),
            }).collect(),
            allocator: ValueAllocator::default(),
            array_size: full_mask.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0),
        }
    }
    pub fn add_initial(&mut self, procedure: &Procedure, params: &[VariableValue],
                       full_mask: &[i64]) {
        for (param, value) in procedure.params.iter().zip(params) {
            self.states[param.variable].value = value.clone();
            self.states[param.variable].valid_mask = full_mask.to_vec();
        }
    }
    fn ensure_initialized(&mut self, procedure: &Procedure, variable: usize) {
        if self.states[variable].value == VariableValue::Uninitialized {
            let data_type = &procedure.variables[variable].data_type;
            self.states[variable].value = match data_type.category {
                DataCategory::Single => VariableValue::Span(
                    self.allocator.obtain_span(&data_type.type_name, self.array_size)),
                DataCategory::Vector => VariableValue::GVectorArray(
                    self.allocator.obtain_vectors(&data_type.type_name, self.array_size)),
            };
        }
    }
    fn destruct(&mut self, procedure: &Procedure, variable: usize) {
        let value = std::mem::replace(
            &mut self.states[variable].value, VariableValue::Uninitialized);
        self.states[variable].valid_mask.clear();
        let type_name = procedure.variables[variable].data_type.type_name.clone();
        match value {
            VariableValue::Span(buffer) => self.allocator.release_span(&type_name, buffer),
            VariableValue::GVectorArray(buffer) => {
                self.allocator.release_vectors(&type_name, buffer)
            }
            _ => {}
        }
    }
}

/// Work queue of (instruction, mask) pairs. Branching splits masks;
/// merging paths recombine at shared instructions when both arrive.
#[derive(Default)]
pub struct InstructionScheduler {
    queue: Vec<(usize, Vec<i64>)>,
    pub executed: Vec<usize>,
}
impl InstructionScheduler {
    pub fn add(&mut self, instruction: usize, mask: Vec<i64>) {
        if mask.is_empty() { return; }
        // Merge with an existing entry for the same instruction.
        if let Some((_, existing)) = self.queue.iter_mut().find(|(i, _)| *i == instruction) {
            for index in mask {
                if !existing.contains(&index) { existing.push(index); }
            }
            existing.sort_unstable();
            return;
        }
        self.queue.push((instruction, mask));
    }
    pub fn pop(&mut self) -> Option<(usize, Vec<i64>)> {
        if self.queue.is_empty() { None } else { Some(self.queue.remove(0)) }
    }
    pub fn is_done(&self) -> bool { self.queue.is_empty() }
}

pub type CallFn = Rc<dyn Fn(&[i64], &mut [&mut VariableValue])>;

pub struct ProcedureExecutor {
    pub procedure: Procedure,
    pub functions: HashMap<String, CallFn>,
}
impl ProcedureExecutor {
    pub fn new(procedure: Procedure, functions: HashMap<String, CallFn>) -> Self {
        Self { procedure, functions }
    }
    pub fn execution_hints(&self) -> (i64, bool) {
        // (min_grain_size, allocates_array), verified upstream.
        (10000, true)
    }

    pub fn call(&self, full_mask: &[i64], params: &mut [VariableValue]) -> ValueAllocator {
        assert!(self.procedure.entry.is_some(), "procedure has no entry");
        let mut states = VariableStates::new(&self.procedure, full_mask);
        states.add_initial(&self.procedure, params, full_mask);
        let mut scheduler = InstructionScheduler::default();
        scheduler.add(self.procedure.entry.unwrap(), full_mask.to_vec());
        let mut guard = 0usize;
        while let Some((instr_i, mask)) = scheduler.pop() {
            guard += 1;
            assert!(guard < 1_000_000, "procedure did not terminate");
            scheduler.executed.push(instr_i);
            match &self.procedure.instructions[instr_i] {
                InstructionKind::Call { fn_name, params: call_params, next } => {
                    for &var in call_params {
                        states.ensure_initialized(&self.procedure, var);
                    }
                    // Disjoint mutable references in parameter order.
                    let mut sorted: Vec<(usize, usize)> =
                        call_params.iter().copied().enumerate().collect();
                    sorted.sort_by_key(|&(_, var)| var);
                    let mut taken: Vec<(usize, &mut VariableValue)> = Vec::new();
                    let mut rest: &mut [VariableState] = &mut states.states;
                    let mut offset = 0;
                    for (position, var) in sorted {
                        let (head, tail) =
                            std::mem::take(&mut rest).split_at_mut(var - offset + 1);
                        taken.push((position, &mut head[var - offset].value));
                        rest = tail;
                        offset = var + 1;
                    }
                    taken.sort_by_key(|&(position, _)| position);
                    let mut refs: Vec<&mut VariableValue> =
                        taken.into_iter().map(|(_, v)| v).collect();
                    let function = self.functions.get(fn_name)
                        .unwrap_or_else(|| panic!("unknown function {fn_name}"));
                    function(&mask, &mut refs);
                    drop(refs);
                    for &var in call_params {
                        states.states[var].valid_mask = mask.clone();
                    }
                    if let Some(next) = next { scheduler.add(*next, mask); }
                }
                InstructionKind::Branch { condition, branch_true, branch_false } => {
                    let (mut true_mask, mut false_mask) = (Vec::new(), Vec::new());
                    for &i in &mask {
                        if states.states[*condition].value.get(i).as_bool() {
                            true_mask.push(i);
                        } else {
                            false_mask.push(i);
                        }
                    }
                    if let Some(next) = branch_false { scheduler.add(*next, false_mask); }
                    if let Some(next) = branch_true { scheduler.add(*next, true_mask); }
                }
                InstructionKind::Destruct { variable, next } => {
                    // Only destruct when every valid index reached here;
                    // otherwise keep the value for the other path. In
                    // this sequential model the mask is the full set of
                    // indices that flow through, so release the buffer
                    // for reuse when the destruct covers the valid mask.
                    let valid = states.states[*variable].valid_mask.clone();
                    if valid.iter().all(|i| mask.contains(i)) {
                        states.destruct(&self.procedure, *variable);
                    }
                    if let Some(next) = next { scheduler.add(*next, mask); }
                }
                InstructionKind::Dummy { next } => {
                    if let Some(next) = next { scheduler.add(*next, mask); }
                }
                InstructionKind::Return => {}
            }
        }
        for (param, value) in self.procedure.params.iter().zip(params.iter_mut()) {
            if param.interface_type != InterfaceType::Input {
                *value = states.states[param.variable].value.clone();
            }
        }
        states.allocator
    }
}

/// The one-element mask used for constant evaluation.
pub const ONE_MASK: [i64; 1] = [0];

#[cfg(test)]
mod tests {
    use super::*;
    fn dt(t: &str) -> DataType { DataType { category: DataCategory::Single, type_name: t.into() } }
    #[test]
    fn loop_with_buffer_reuse() {
        // out = in; while cond { out += 1; cond = out < limit }
        // Simplified: two sequential increments with a destructed temp.
        let procedure = Procedure {
            variables: vec![
                Variable { data_type: dt("int"), name: "in".into() },
                Variable { data_type: dt("int"), name: "temp".into() },
                Variable { data_type: dt("int"), name: "out".into() },
            ],
            instructions: vec![
                InstructionKind::Call { fn_name: "inc".into(), params: vec![0, 1], next: Some(1) },
                InstructionKind::Destruct { variable: 1, next: Some(2) },
                InstructionKind::Call { fn_name: "inc".into(), params: vec![0, 2], next: Some(3) },
                InstructionKind::Return,
            ],
            params: vec![
                Parameter { interface_type: InterfaceType::Input, variable: 0 },
                Parameter { interface_type: InterfaceType::Output, variable: 2 },
            ],
            entry: Some(0),
        };
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("inc".into(), Rc::new(|mask, values| {
            for &i in mask {
                let v = match values[0].get(i) { Value::Int(v) => *v, _ => unreachable!() };
                values[1].set(i, Value::Int(v + 1));
            }
        }));
        let executor = ProcedureExecutor::new(procedure, functions);
        assert_eq!(executor.execution_hints(), (10000, true));
        let mut params = vec![
            VariableValue::GVArray(vec![Value::Int(1), Value::Int(2)]),
            VariableValue::Uninitialized,
        ];
        let allocator = executor.call(&[0, 1], &mut params);
        assert_eq!(params[1], VariableValue::Span(vec![Value::Int(2), Value::Int(3)]));
        // The destructed temp buffer was reused for the output.
        assert!(allocator.reused >= 1);
        assert_eq!(ValueType::OneVector as u8, 5);
        assert_eq!(TOT_VARIABLE_VALUE_TYPES, 6);
    }
    #[test]
    fn scheduler_merges_masks() {
        let mut scheduler = InstructionScheduler::default();
        scheduler.add(3, vec![0, 2]);
        scheduler.add(3, vec![1, 2]);
        scheduler.add(4, vec![]);
        assert_eq!(scheduler.pop(), Some((3, vec![0, 1, 2])));
        assert!(scheduler.is_done());
    }
}
