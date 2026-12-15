//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_procedure_executor.hh`.
//! A multi-function that executes a procedure internally.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_procedure_executor.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: index-based IR and Value-enum storage; detailed scheduling lives in the executor .cc port";

use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }
impl Value {
    pub fn as_bool(&self) -> bool {
        match self { Value::Bool(b) => *b, _ => panic!("branch condition is not bool") }
    }
    pub fn default_for(type_name: &str) -> Self {
        match type_name {
            "float" => Value::Float(0.0),
            "bool" => Value::Bool(false),
            "string" => Value::Str(String::new()),
            _ => Value::Int(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// Storage for one variable during execution.
#[derive(Clone, Debug, PartialEq)]
pub enum VariableStorage {
    Single(Vec<Value>),
    Vector(Vec<Vec<Value>>),
    Uninitialized,
}

/// A callable used by call instructions: receives the mask and the
/// storages of its parameter variables, in order.
pub type CallFn = Rc<dyn Fn(&[i64], &mut [&mut VariableStorage])>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamInfo { pub name: String, pub interface_type: InterfaceType, pub data_type: DataType }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signature { pub function_name: String, pub params: Vec<ParamInfo> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionHints { pub min_grain_size: i64, pub allocates_array: bool, pub uniform_execution_time: bool }

pub struct ProcedureExecutor {
    signature: Signature,
    procedure: Procedure,
    functions: HashMap<String, CallFn>,
}
impl ProcedureExecutor {
    /// The signature is derived from the procedure parameters; every
    /// parameter is named "Parameter", as upstream.
    pub fn new(procedure: Procedure, functions: HashMap<String, CallFn>) -> Self {
        let signature = Signature {
            function_name: "Procedure Executor".into(),
            params: procedure.params.iter().map(|param| ParamInfo {
                name: "Parameter".into(),
                interface_type: param.interface_type,
                data_type: procedure.variables[param.variable].data_type.clone(),
            }).collect(),
        };
        Self { signature, procedure, functions }
    }
    pub fn signature(&self) -> &Signature { &self.signature }
    pub fn procedure(&self) -> &Procedure { &self.procedure }
    pub fn execution_hints(&self) -> ExecutionHints {
        // Verified against the upstream implementation.
        ExecutionHints { min_grain_size: 10000, allocates_array: true, uniform_execution_time: true }
    }

    /// Execute over `mask`. `params` holds one storage per procedure
    /// parameter; outputs/mutables are written back into it.
    pub fn call(&self, mask: &[i64], params: &mut [VariableStorage]) {
        let array_size = mask.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
        let mut storages: Vec<VariableStorage> = self.procedure.variables.iter()
            .map(|_| VariableStorage::Uninitialized).collect();
        for (param, storage) in self.procedure.params.iter().zip(params.iter()) {
            storages[param.variable] = storage.clone();
        }
        // Work stack of (instruction, mask); branches split the mask.
        let mut stack: Vec<(usize, Vec<i64>)> = vec![(self.procedure.entry.expect("procedure has no entry"), mask.to_vec())];
        let mut guard = 0usize;
        while let Some((instr_i, current_mask)) = stack.pop() {
            guard += 1;
            assert!(guard < 1_000_000, "procedure did not terminate");
            if current_mask.is_empty() { continue; }
            match &self.procedure.instructions[instr_i] {
                InstructionKind::Call { fn_name, params: call_params, next } => {
                    for &var in call_params {
                        if storages[var] == VariableStorage::Uninitialized {
                            let var_type = &self.procedure.variables[var].data_type;
                            storages[var] = match var_type.category {
                                DataCategory::Single => VariableStorage::Single(
                                    vec![Value::default_for(&var_type.type_name); array_size]),
                                DataCategory::Vector => VariableStorage::Vector(vec![Vec::new(); array_size]),
                            };
                        }
                    }
                    // Split storages into disjoint mutable references.
                    let mut refs: Vec<&mut VariableStorage> = Vec::new();
                    let mut rest: &mut [VariableStorage] = &mut storages;
                    let mut sorted: Vec<(usize, usize)> = call_params.iter().copied().enumerate().collect();
                    sorted.sort_by_key(|&(_, var)| var);
                    let mut taken: Vec<(usize, &mut VariableStorage)> = Vec::new();
                    let mut offset = 0;
                    for (position, var) in sorted {
                        let (head, tail) = std::mem::take(&mut rest).split_at_mut(var - offset + 1);
                        taken.push((position, &mut head[var - offset]));
                        rest = tail;
                        offset = var + 1;
                    }
                    taken.sort_by_key(|&(position, _)| position);
                    for (_, storage) in taken { refs.push(storage); }
                    let function = self.functions.get(fn_name)
                        .unwrap_or_else(|| panic!("unknown function {fn_name}"));
                    function(&current_mask, &mut refs);
                    if let Some(next) = next { stack.push((*next, current_mask)); }
                }
                InstructionKind::Branch { condition, branch_true, branch_false } => {
                    let (mut true_mask, mut false_mask) = (Vec::new(), Vec::new());
                    if let VariableStorage::Single(values) = &storages[*condition] {
                        for &i in &current_mask {
                            if values[i as usize].as_bool() { true_mask.push(i); } else { false_mask.push(i); }
                        }
                    } else { panic!("branch condition not initialized"); }
                    if let Some(next) = branch_false { stack.push((*next, false_mask)); }
                    if let Some(next) = branch_true { stack.push((*next, true_mask)); }
                }
                InstructionKind::Destruct { variable, next } => {
                    storages[*variable] = VariableStorage::Uninitialized;
                    if let Some(next) = next { stack.push((*next, current_mask)); }
                }
                InstructionKind::Dummy { next } => {
                    if let Some(next) = next { stack.push((*next, current_mask)); }
                }
                InstructionKind::Return => {}
            }
        }
        for (param, storage) in self.procedure.params.iter().zip(params.iter_mut()) {
            if param.interface_type != InterfaceType::Input {
                *storage = storages[param.variable].clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executes_branching_procedure() {
        // if cond { out = in + 1 } else { out = in }
        let dt = |t: &str| DataType { category: DataCategory::Single, type_name: t.into() };
        let procedure = Procedure {
            variables: vec![
                Variable { data_type: dt("bool"), name: "cond".into() },
                Variable { data_type: dt("int"), name: "in".into() },
                Variable { data_type: dt("int"), name: "out".into() },
            ],
            instructions: vec![
                InstructionKind::Branch { condition: 0, branch_true: Some(1), branch_false: Some(2) },
                InstructionKind::Call { fn_name: "inc".into(), params: vec![1, 2], next: Some(3) },
                InstructionKind::Call { fn_name: "copy".into(), params: vec![1, 2], next: Some(3) },
                InstructionKind::Return,
            ],
            params: vec![
                Parameter { interface_type: InterfaceType::Input, variable: 0 },
                Parameter { interface_type: InterfaceType::Input, variable: 1 },
                Parameter { interface_type: InterfaceType::Output, variable: 2 },
            ],
            entry: Some(0),
        };
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("inc".into(), Rc::new(|mask, storages| {
            for &i in mask {
                let v = match &storages[0] { VariableStorage::Single(a) => a[i as usize].clone(), _ => unreachable!() };
                if let (Value::Int(v), VariableStorage::Single(out)) = (v, &mut *storages[1]) {
                    out[i as usize] = Value::Int(v + 1);
                }
            }
        }));
        functions.insert("copy".into(), Rc::new(|mask, storages| {
            for &i in mask {
                let v = match &storages[0] { VariableStorage::Single(a) => a[i as usize].clone(), _ => unreachable!() };
                if let VariableStorage::Single(out) = &mut *storages[1] { out[i as usize] = v; }
            }
        }));
        let executor = ProcedureExecutor::new(procedure, functions);
        assert_eq!(executor.signature().function_name, "Procedure Executor");
        assert!(executor.execution_hints().allocates_array);
        let mut params = vec![
            VariableStorage::Single(vec![Value::Bool(true), Value::Bool(false)]),
            VariableStorage::Single(vec![Value::Int(10), Value::Int(20)]),
            VariableStorage::Single(vec![Value::Int(0), Value::Int(0)]),
        ];
        executor.call(&[0, 1], &mut params);
        assert_eq!(params[2], VariableStorage::Single(vec![Value::Int(11), Value::Int(20)]));
    }
}
