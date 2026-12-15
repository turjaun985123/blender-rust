//! Rust port of upstream Blender file `source/blender/functions/tests/FN_multi_function_procedure_test.cc`.
//! Procedure tests: constant, simple, branch, evaluate-one, loop, vectors, buffer reuse.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/tests/FN_multi_function_procedure_test.cc";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str = "written-partial: gtest cases recreated as Rust tests over a simplified procedure interpreter";

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Bool(bool) }
impl Value {
    pub fn as_int(&self) -> i32 {
        match self { Value::Int(v) => *v, _ => panic!("not int") }
    }
    pub fn as_bool(&self) -> bool {
        match self { Value::Bool(v) => *v, _ => panic!("not bool") }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Storage {
    Single(Vec<Value>),
    Vectors(Vec<Vec<Value>>),
    Uninitialized,
}
impl Storage {
    pub fn ints(&self) -> Vec<i32> {
        match self {
            Storage::Single(values) => values.iter().map(|v| v.as_int()).collect(),
            _ => panic!("not single storage"),
        }
    }
}

pub type CallFn = Rc<dyn Fn(&[i64], &mut [&mut Storage])>;

#[derive(Clone, Debug)]
pub enum Instruction {
    Call { function: String, params: Vec<usize>, next: Option<usize> },
    Branch { condition: usize, branch_true: Option<usize>, branch_false: Option<usize> },
    Destruct { variable: usize, next: Option<usize> },
    Dummy { next: Option<usize> },
    Return,
}

#[derive(Default)]
pub struct Procedure {
    pub variable_count: usize,
    pub instructions: Vec<Instruction>,
    /// (is_input, variable) in parameter order.
    pub params: Vec<(bool, usize)>,
    pub entry: Option<usize>,
}
impl Procedure {
    pub fn new_variable(&mut self) -> usize {
        self.variable_count += 1;
        self.variable_count - 1
    }
    pub fn validate(&self) -> bool {
        self.entry.is_some() && self.instructions.iter().all(|instr| match instr {
            Instruction::Call { next, .. }
            | Instruction::Destruct { next, .. }
            | Instruction::Dummy { next } => next.is_some(),
            Instruction::Branch { branch_true, branch_false, .. } => {
                branch_true.is_some() && branch_false.is_some()
            }
            Instruction::Return => true,
        })
    }
}

pub struct ProcedureExecutor {
    pub procedure: Procedure,
    pub functions: HashMap<String, CallFn>,
    pub evaluations: Cell<usize>,
    pub buffers_allocated: Cell<usize>,
    pub buffers_reused: Cell<usize>,
}
impl ProcedureExecutor {
    pub fn new(procedure: Procedure, functions: HashMap<String, CallFn>) -> Self {
        Self { procedure, functions, evaluations: Cell::new(0),
            buffers_allocated: Cell::new(0), buffers_reused: Cell::new(0) }
    }
    pub fn call(&self, mask: &[i64], params: &mut [Storage]) {
        assert!(self.procedure.validate());
        let array_size = mask.iter().max()
            .map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
        let mut storages: Vec<Storage> =
            vec![Storage::Uninitialized; self.procedure.variable_count];
        for ((_, variable), value) in self.procedure.params.iter().zip(params.iter()) {
            storages[*variable] = value.clone();
        }
        let mut free_buffers: Vec<Vec<Value>> = Vec::new();
        let mut queue: Vec<(usize, Vec<i64>)> =
            vec![(self.procedure.entry.unwrap(), mask.to_vec())];
        let mut guard = 0;
        while let Some((instr_i, current_mask)) = queue.pop() {
            guard += 1;
            assert!(guard < 100_000, "procedure did not terminate");
            if current_mask.is_empty() { continue; }
            match &self.procedure.instructions[instr_i] {
                Instruction::Call { function, params: call_params, next } => {
                    self.evaluations.set(self.evaluations.get() + 1);
                    for &var in call_params {
                        if storages[var] == Storage::Uninitialized {
                            if let Some(buffer) = free_buffers.pop() {
                                if buffer.len() == array_size {
                                    self.buffers_reused.set(self.buffers_reused.get() + 1);
                                    storages[var] = Storage::Single(buffer);
                                    continue;
                                }
                            }
                            self.buffers_allocated.set(self.buffers_allocated.get() + 1);
                            storages[var] = Storage::Single(
                                vec![Value::Int(0); array_size]);
                        }
                    }
                    let mut sorted: Vec<(usize, usize)> =
                        call_params.iter().copied().enumerate().collect();
                    sorted.sort_by_key(|&(_, var)| var);
                    let mut taken: Vec<(usize, &mut Storage)> = Vec::new();
                    let mut rest: &mut [Storage] = &mut storages;
                    let mut offset = 0;
                    for (position, var) in sorted {
                        let (head, tail) =
                            std::mem::take(&mut rest).split_at_mut(var - offset + 1);
                        taken.push((position, &mut head[var - offset]));
                        rest = tail;
                        offset = var + 1;
                    }
                    taken.sort_by_key(|&(position, _)| position);
                    let mut refs: Vec<&mut Storage> =
                        taken.into_iter().map(|(_, s)| s).collect();
                    let function = self.functions.get(function)
                        .unwrap_or_else(|| panic!("unknown function {function}"));
                    function(&current_mask, &mut refs);
                    if let Some(next) = next { queue.push((*next, current_mask)); }
                }
                Instruction::Branch { condition, branch_true, branch_false } => {
                    let (mut true_mask, mut false_mask) = (Vec::new(), Vec::new());
                    if let Storage::Single(values) = &storages[*condition] {
                        for &i in &current_mask {
                            if values[i as usize].as_bool() {
                                true_mask.push(i);
                            } else {
                                false_mask.push(i);
                            }
                        }
                    }
                    if let Some(next) = branch_false { queue.push((*next, false_mask)); }
                    if let Some(next) = branch_true { queue.push((*next, true_mask)); }
                }
                Instruction::Destruct { variable, next } => {
                    let old = std::mem::replace(
                        &mut storages[*variable], Storage::Uninitialized);
                    if let Storage::Single(buffer) = old {
                        free_buffers.push(buffer);
                    }
                    if let Some(next) = next { queue.push((*next, current_mask)); }
                }
                Instruction::Dummy { next } => {
                    if let Some(next) = next { queue.push((*next, current_mask)); }
                }
                Instruction::Return => {}
            }
        }
        for ((is_input, variable), value) in
            self.procedure.params.iter().zip(params.iter_mut())
        {
            if !is_input {
                *value = storages[*variable].clone();
            }
        }
    }
}

fn binary_int_op(f: fn(i32, i32) -> i32) -> CallFn {
    Rc::new(move |mask, storages| {
        for &i in mask {
            let a = match &storages[0] { Storage::Single(v) => v[i as usize].as_int(), _ => unreachable!() };
            let b = match &storages[1] { Storage::Single(v) => v[i as usize].as_int(), _ => unreachable!() };
            if let Storage::Single(out) = &mut *storages[2] {
                out[i as usize] = Value::Int(f(a, b));
            }
        }
    })
}
fn unary_int_op(f: fn(i32) -> i32) -> CallFn {
    Rc::new(move |mask, storages| {
        for &i in mask {
            let a = match &storages[0] { Storage::Single(v) => v[i as usize].as_int(), _ => unreachable!() };
            if let Storage::Single(out) = &mut *storages[1] {
                out[i as usize] = Value::Int(f(a));
            }
        }
    })
}
fn int_storage(values: &[i32]) -> Storage {
    Storage::Single(values.iter().map(|v| Value::Int(*v)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_output() {
        let mut procedure = Procedure::default();
        let out = procedure.new_variable();
        procedure.params.push((false, out));
        procedure.instructions = vec![
            Instruction::Call { function: "constant".into(), params: vec![out], next: Some(1) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("constant".into(), Rc::new(|mask, storages| {
            if let Storage::Single(values) = &mut *storages[0] {
                for &i in mask { values[i as usize] = Value::Int(10); }
            }
        }));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[0, 0])];
        executor.call(&[0, 1], &mut params);
        assert_eq!(params[0].ints(), vec![10, 10]);
    }
    #[test]
    fn simple_test() {
        // out = in + 10 + 7-ish chain giving 17, 18, 19 for 0, 1, 2.
        let mut procedure = Procedure::default();
        let input = procedure.new_variable();
        let temp = procedure.new_variable();
        let out = procedure.new_variable();
        procedure.params = vec![(true, input), (false, out)];
        procedure.instructions = vec![
            Instruction::Call { function: "add10".into(), params: vec![input, temp], next: Some(1) },
            Instruction::Call { function: "add7".into(), params: vec![temp, out], next: Some(2) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("add10".into(), unary_int_op(|a| a + 10));
        functions.insert("add7".into(), unary_int_op(|a| a + 7));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[0, 1, 2]), int_storage(&[0, 0, 0])];
        executor.call(&[0, 1, 2], &mut params);
        assert_eq!(params[1].ints(), vec![17, 18, 19]);
    }
    #[test]
    fn branch_test() {
        // if cond { out = in * 10 } else { out = in + 1 }
        let mut procedure = Procedure::default();
        let cond = procedure.new_variable();
        let input = procedure.new_variable();
        let out = procedure.new_variable();
        procedure.params = vec![(true, cond), (true, input), (false, out)];
        procedure.instructions = vec![
            Instruction::Branch { condition: cond, branch_true: Some(1), branch_false: Some(2) },
            Instruction::Call { function: "mul10".into(), params: vec![input, out], next: Some(3) },
            Instruction::Call { function: "inc".into(), params: vec![input, out], next: Some(3) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("mul10".into(), unary_int_op(|a| a * 10));
        functions.insert("inc".into(), unary_int_op(|a| a + 1));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![
            Storage::Single(vec![Value::Bool(false), Value::Bool(true),
                                 Value::Bool(false), Value::Bool(true)]),
            int_storage(&[0, 2, 10, 1]),
            int_storage(&[0, 0, 0, 0]),
        ];
        executor.call(&[0, 1, 2, 3], &mut params);
        assert_eq!(params[2].ints(), vec![1, 20, 11, 10]);
    }
    #[test]
    fn evaluate_one() {
        // Single-element mask: one evaluation total.
        let mut procedure = Procedure::default();
        let input = procedure.new_variable();
        let out = procedure.new_variable();
        procedure.params = vec![(true, input), (false, out)];
        procedure.instructions = vec![
            Instruction::Call { function: "inc".into(), params: vec![input, out], next: Some(1) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("inc".into(), unary_int_op(|a| a + 1));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[10]), int_storage(&[0])];
        executor.call(&[0], &mut params);
        assert_eq!(params[1].ints(), vec![11]);
        assert_eq!(executor.evaluations.get(), 1);
    }
    #[test]
    fn simple_loop() {
        // out starts at in; loop while out < 1000: out = out * 2 + 1.
        // Modelled with branch back to the loop head dummy.
        let mut procedure = Procedure::default();
        let input = procedure.new_variable();
        let value = procedure.new_variable();
        let cond = procedure.new_variable();
        let temp = procedure.new_variable();
        procedure.params = vec![(true, input), (false, value)];
        procedure.instructions = vec![
            Instruction::Call { function: "copy".into(), params: vec![input, value], next: Some(1) },
            Instruction::Dummy { next: Some(2) },
            Instruction::Call { function: "lt1000".into(), params: vec![value, cond], next: Some(3) },
            Instruction::Branch { condition: cond, branch_true: Some(4), branch_false: Some(5) },
            Instruction::Call { function: "step".into(), params: vec![value, temp], next: Some(6) },
            Instruction::Return,
            Instruction::Call { function: "copy".into(), params: vec![temp, value], next: Some(1) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("copy".into(), unary_int_op(|a| a));
        functions.insert("step".into(), unary_int_op(|a| a * 2 + 1));
        functions.insert("lt1000".into(), Rc::new(|mask, storages| {
            for &i in mask {
                let v = match &storages[0] { Storage::Single(s) => s[i as usize].as_int(), _ => unreachable!() };
                if let Storage::Single(out) = &mut *storages[1] {
                    out[i as usize] = Value::Bool(v < 1000);
                }
            }
        }));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[1, 2, 3]), int_storage(&[0, 0, 0])];
        executor.call(&[0, 1, 2], &mut params);
        // 1 -> 3 -> 7 -> ... -> 1023; 2 -> 5 -> ... -> 1279? verify by loop in test.
        for (start, result) in [(1, params[1].ints()[0]), (2, params[1].ints()[1]),
                                (3, params[1].ints()[2])] {
            let mut expected = start;
            while expected < 1000 { expected = expected * 2 + 1; }
            assert_eq!(result, expected);
        }
    }
    #[test]
    fn vectors() {
        // Range vectors then squared-size vectors, sizes 6/4/0/4/6 shape.
        let mut procedure = Procedure::default();
        let sizes = procedure.new_variable();
        let ranges = procedure.new_variable();
        procedure.params = vec![(true, sizes), (false, ranges)];
        procedure.instructions = vec![
            Instruction::Call { function: "range".into(), params: vec![sizes, ranges], next: Some(1) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("range".into(), Rc::new(|mask, storages| {
            for &i in mask {
                let size = match &storages[0] { Storage::Single(s) => s[i as usize].as_int(), _ => unreachable!() };
                if let Storage::Vectors(vectors) = &mut *storages[1] {
                    vectors[i as usize] = (0..size).map(Value::Int).collect();
                }
            }
        }));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[6, 4, 0, 4, 6]),
            Storage::Vectors(vec![Vec::new(); 5])];
        executor.call(&[0, 1, 2, 3, 4], &mut params);
        if let Storage::Vectors(vectors) = &params[1] {
            let sizes: Vec<usize> = vectors.iter().map(|v| v.len()).collect();
            assert_eq!(sizes, vec![6, 4, 0, 4, 6]);
        } else { panic!("expected vectors"); }
    }
    #[test]
    fn buffer_reuse() {
        // Temp destructed before output allocation reuses its buffer.
        let mut procedure = Procedure::default();
        let input = procedure.new_variable();
        let temp = procedure.new_variable();
        let out = procedure.new_variable();
        procedure.params = vec![(true, input), (false, out)];
        procedure.instructions = vec![
            Instruction::Call { function: "inc".into(), params: vec![input, temp], next: Some(1) },
            Instruction::Destruct { variable: temp, next: Some(2) },
            Instruction::Call { function: "inc".into(), params: vec![input, out], next: Some(3) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        assert!(procedure.validate());
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("inc".into(), unary_int_op(|a| a + 1));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[53, 55]), Storage::Uninitialized];
        executor.call(&[0, 1], &mut params);
        assert_eq!(params[1].ints(), vec![54, 56]);
        assert!(executor.buffers_reused.get() >= 1);
    }
    #[test]
    fn output_buffer_replaced() {
        // Output storage supplied by caller is written in place.
        let mut procedure = Procedure::default();
        let input = procedure.new_variable();
        let input2 = procedure.new_variable();
        let out = procedure.new_variable();
        procedure.params = vec![(true, input), (true, input2), (false, out)];
        procedure.instructions = vec![
            Instruction::Call { function: "add".into(), params: vec![input, input2, out], next: Some(1) },
            Instruction::Return,
        ];
        procedure.entry = Some(0);
        let mut functions: HashMap<String, CallFn> = HashMap::new();
        functions.insert("add".into(), binary_int_op(|a, b| a + b));
        let executor = ProcedureExecutor::new(procedure, functions);
        let mut params = vec![int_storage(&[21]), int_storage(&[21]), int_storage(&[-1])];
        executor.call(&[0], &mut params);
        assert_eq!(params[2].ints(), vec![42]);
    }
}
