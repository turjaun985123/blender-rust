// Rust port of upstream Blender file `source/blender/functions/FN_multi_function_procedure_builder.hh`.
// Cursor-based builder for procedures: calls, branches, loops, destructs and parameters.
// Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_procedure_builder.hh";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: index-based IR stand-in shared via Rc<RefCell>; function descriptors by name/signature";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataType { pub category: DataCategory, pub type_name: String }
impl DataType {
    pub fn single(t: &str) -> Self { Self { category: DataCategory::Single, type_name: t.into() } }
    pub fn vector(t: &str) -> Self { Self { category: DataCategory::Vector, type_name: t.into() } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceType { Input, Output, Mutable }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamType { pub interface_type: InterfaceType, pub data_type: DataType }
impl ParamType {
    pub fn new(i: InterfaceType, d: DataType) -> Self { Self { interface_type: i, data_type: d } }
    pub fn single_input(t: &str) -> Self { Self::new(InterfaceType::Input, DataType::single(t)) }
    pub fn single_output(t: &str) -> Self { Self::new(InterfaceType::Output, DataType::single(t)) }
    pub fn single_mutable(t: &str) -> Self { Self::new(InterfaceType::Mutable, DataType::single(t)) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstructionCursor {
    None, Entry, Call(usize), Destruct(usize),
    Branch { instruction: usize, branch_output: bool }, Dummy(usize),
}
impl InstructionCursor { pub fn for_entry() -> Self { Self::Entry } }
#[derive(Clone, Debug)]
pub struct Variable { pub data_type: DataType, pub name: String, pub users: Vec<usize> }
#[derive(Clone, Debug)]
pub enum InstructionKind {
    Call { fn_name: String, param_types: Vec<ParamType>, params: Vec<Option<usize>>, next: Option<usize> },
    Branch { condition: Option<usize>, branch_true: Option<usize>, branch_false: Option<usize> },
    Destruct { variable: Option<usize>, next: Option<usize> },
    Dummy { next: Option<usize> },
    Return,
}
#[derive(Clone, Debug)]
pub struct Instruction { pub kind: InstructionKind, pub prev: Vec<InstructionCursor> }
impl Instruction {
    pub fn next(&self) -> Option<usize> {
        match &self.kind {
            InstructionKind::Call { next, .. } | InstructionKind::Destruct { next, .. }
            | InstructionKind::Dummy { next } => *next,
            _ => None,
        }
    }
    pub fn set_next(&mut self, next: Option<usize>) {
        match &mut self.kind {
            InstructionKind::Call { next: n, .. } | InstructionKind::Destruct { next: n, .. }
            | InstructionKind::Dummy { next: n } => *n = next,
            _ => panic!("no single next"),
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Parameter { pub interface_type: InterfaceType, pub variable: usize }
#[derive(Clone, Debug, Default)]
pub struct Procedure {
    pub variables: Vec<Variable>, pub instructions: Vec<Instruction>,
    pub params: Vec<Parameter>, pub entry: Option<usize>,
}
impl Procedure {
    pub fn new_variable(&mut self, data_type: DataType, name: impl Into<String>) -> usize {
        self.variables.push(Variable { data_type, name: name.into(), users: Vec::new() });
        self.variables.len() - 1
    }
    fn push(&mut self, kind: InstructionKind) -> usize {
        self.instructions.push(Instruction { kind, prev: Vec::new() });
        self.instructions.len() - 1
    }
    pub fn new_call_instruction(&mut self, fn_name: &str, param_types: Vec<ParamType>) -> usize {
        let params = vec![None; param_types.len()];
        self.push(InstructionKind::Call { fn_name: fn_name.into(), param_types, params, next: None })
    }
    pub fn new_branch_instruction(&mut self) -> usize {
        self.push(InstructionKind::Branch { condition: None, branch_true: None, branch_false: None })
    }
    pub fn new_destruct_instruction(&mut self) -> usize {
        self.push(InstructionKind::Destruct { variable: None, next: None })
    }
    pub fn new_dummy_instruction(&mut self) -> usize { self.push(InstructionKind::Dummy { next: None }) }
    pub fn new_return_instruction(&mut self) -> usize { self.push(InstructionKind::Return) }
    pub fn add_parameter(&mut self, interface_type: InterfaceType, variable: usize) {
        self.params.push(Parameter { interface_type, variable });
    }
    pub fn cursor_set_next(&mut self, cursor: InstructionCursor, next: Option<usize>) {
        match cursor {
            InstructionCursor::Entry => self.entry = next,
            InstructionCursor::Call(i) | InstructionCursor::Destruct(i) | InstructionCursor::Dummy(i) => {
                self.instructions[i].set_next(next);
            }
            InstructionCursor::Branch { instruction, branch_output } => {
                if let InstructionKind::Branch { branch_true, branch_false, .. } = &mut self.instructions[instruction].kind {
                    if branch_output { *branch_true = next; } else { *branch_false = next; }
                } else { panic!("not a branch"); }
            }
            InstructionCursor::None => panic!("empty cursor"),
        }
        if let Some(n) = next {
            if !self.instructions[n].prev.contains(&cursor) { self.instructions[n].prev.push(cursor); }
        }
    }
    pub fn cursor_next(&self, cursor: InstructionCursor) -> Option<usize> {
        match cursor {
            InstructionCursor::Entry => self.entry,
            InstructionCursor::Call(i) | InstructionCursor::Destruct(i) | InstructionCursor::Dummy(i) => self.instructions[i].next(),
            InstructionCursor::Branch { instruction, branch_output } => match &self.instructions[instruction].kind {
                InstructionKind::Branch { branch_true, branch_false, .. } =>
                    if branch_output { *branch_true } else { *branch_false },
                _ => None,
            },
            InstructionCursor::None => None,
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;

/// Description of a callable multi-function for building call instructions.
#[derive(Clone, Debug)]
pub struct FunctionDesc { pub name: String, pub params: Vec<ParamType> }
impl FunctionDesc {
    pub fn new(name: &str, params: Vec<ParamType>) -> Self { Self { name: name.into(), params } }
}

pub struct Branch {
    pub branch_true: ProcedureBuilder,
    pub branch_false: ProcedureBuilder,
}
pub struct Loop {
    /// Dummy instruction at the loop head (continue target).
    pub begin: usize,
    /// Dummy instruction after the loop (break target).
    pub end: usize,
}

#[derive(Clone)]
pub struct ProcedureBuilder {
    procedure: Rc<RefCell<Procedure>>,
    cursors: Vec<InstructionCursor>,
}
impl ProcedureBuilder {
    pub fn new(procedure: Rc<RefCell<Procedure>>) -> Self {
        Self::with_cursor(procedure, InstructionCursor::for_entry())
    }
    pub fn with_cursor(procedure: Rc<RefCell<Procedure>>, cursor: InstructionCursor) -> Self {
        Self { procedure, cursors: vec![cursor] }
    }
    /// Builder continuing after several builders (merge point).
    pub fn from_builders(builders: &[ProcedureBuilder]) -> Self {
        let mut builder = Self { procedure: builders[0].procedure.clone(), cursors: Vec::new() };
        builder.set_cursor_from_builders(builders);
        builder
    }
    pub fn after_branch(branch: &Branch) -> Self {
        let mut builder = Self { procedure: branch.branch_true.procedure.clone(), cursors: Vec::new() };
        builder.set_cursor_after_branch(branch);
        builder
    }
    pub fn procedure(&self) -> Rc<RefCell<Procedure>> { self.procedure.clone() }
    pub fn cursors(&self) -> &[InstructionCursor] { &self.cursors }

    pub fn set_cursor(&mut self, cursor: InstructionCursor) { self.cursors = vec![cursor]; }
    pub fn set_cursors(&mut self, cursors: Vec<InstructionCursor>) { self.cursors = cursors; }
    pub fn set_cursor_from_builders(&mut self, builders: &[ProcedureBuilder]) {
        self.cursors.clear();
        for b in builders { self.cursors.extend_from_slice(&b.cursors); }
    }
    pub fn set_cursor_after_branch(&mut self, branch: &Branch) {
        self.set_cursor_from_builders(&[branch.branch_false.clone(), branch.branch_true.clone()]);
    }
    pub fn set_cursor_after_loop(&mut self, loop_: &Loop) {
        self.set_cursor(InstructionCursor::Dummy(loop_.end));
    }

    fn link_to_cursors(&mut self, instruction: usize) {
        let cursors = self.cursors.clone();
        let mut proc = self.procedure.borrow_mut();
        for cursor in cursors { proc.cursor_set_next(cursor, Some(instruction)); }
    }

    pub fn add_destruct(&mut self, variable: usize) {
        let instr = {
            let mut proc = self.procedure.borrow_mut();
            let i = proc.new_destruct_instruction();
            if let InstructionKind::Destruct { variable: v, .. } = &mut proc.instructions[i].kind {
                *v = Some(variable);
            }
            i
        };
        self.link_to_cursors(instr);
        self.set_cursor(InstructionCursor::Destruct(instr));
    }
    pub fn add_destructs(&mut self, variables: &[usize]) {
        for &v in variables { self.add_destruct(v); }
    }
    pub fn add_return(&mut self) -> usize {
        let instr = self.procedure.borrow_mut().new_return_instruction();
        self.link_to_cursors(instr);
        self.cursors.clear();
        instr
    }
    pub fn add_branch(&mut self, condition: usize) -> Branch {
        let instr = {
            let mut proc = self.procedure.borrow_mut();
            let i = proc.new_branch_instruction();
            if let InstructionKind::Branch { condition: c, .. } = &mut proc.instructions[i].kind {
                *c = Some(condition);
            }
            if !proc.variables[condition].users.contains(&i) {
                proc.variables[condition].users.push(i);
            }
            i
        };
        self.link_to_cursors(instr);
        self.cursors.clear();
        Branch {
            branch_true: Self::with_cursor(self.procedure.clone(),
                InstructionCursor::Branch { instruction: instr, branch_output: true }),
            branch_false: Self::with_cursor(self.procedure.clone(),
                InstructionCursor::Branch { instruction: instr, branch_output: false }),
        }
    }
    pub fn add_loop(&mut self) -> Loop {
        let (begin, end) = {
            let mut proc = self.procedure.borrow_mut();
            (proc.new_dummy_instruction(), proc.new_dummy_instruction())
        };
        self.link_to_cursors(begin);
        self.set_cursor(InstructionCursor::Dummy(begin));
        Loop { begin, end }
    }
    pub fn add_loop_continue(&mut self, loop_: &Loop) {
        self.link_to_cursors(loop_.begin);
        self.cursors.clear();
    }
    pub fn add_loop_break(&mut self, loop_: &Loop) {
        self.link_to_cursors(loop_.end);
        self.cursors.clear();
    }

    pub fn add_call_with_no_variables(&mut self, fn_desc: &FunctionDesc) -> usize {
        assert!(fn_desc.params.is_empty());
        let instr = self.procedure.borrow_mut().new_call_instruction(&fn_desc.name, Vec::new());
        self.link_to_cursors(instr);
        self.set_cursor(InstructionCursor::Call(instr));
        instr
    }
    pub fn add_call_with_all_variables(&mut self, fn_desc: &FunctionDesc, param_variables: &[usize]) -> usize {
        assert_eq!(param_variables.len(), fn_desc.params.len());
        let instr = {
            let mut proc = self.procedure.borrow_mut();
            let i = proc.new_call_instruction(&fn_desc.name, fn_desc.params.clone());
            for (index, &var) in param_variables.iter().enumerate() {
                if let InstructionKind::Call { params, .. } = &mut proc.instructions[i].kind {
                    params[index] = Some(var);
                }
                if !proc.variables[var].users.contains(&i) { proc.variables[var].users.push(i); }
            }
            i
        };
        self.link_to_cursors(instr);
        self.set_cursor(InstructionCursor::Call(instr));
        instr
    }
    /// Add a call, creating fresh variables for its outputs. Input and
    /// mutable variables are consumed in signature order; the created
    /// output variables are returned in signature order.
    pub fn add_call(&mut self, fn_desc: &FunctionDesc, input_and_mutable: &[usize]) -> Vec<usize> {
        let mut next_input = 0;
        let mut all_variables: Vec<usize> = Vec::new();
        let mut outputs: Vec<usize> = Vec::new();
        for (index, param) in fn_desc.params.iter().enumerate() {
            if param.interface_type == InterfaceType::Output {
                let var = self.procedure.borrow_mut().new_variable(
                    param.data_type.clone(), format!("{}.{}", fn_desc.name, index));
                outputs.push(var);
                all_variables.push(var);
            } else {
                all_variables.push(input_and_mutable[next_input]);
                next_input += 1;
            }
        }
        assert_eq!(next_input, input_and_mutable.len(), "too many input variables");
        self.add_call_with_all_variables(fn_desc, &all_variables);
        outputs
    }
    pub fn add_call_fixed<const N: usize>(&mut self, fn_desc: &FunctionDesc, input_and_mutable: &[usize]) -> [usize; N] {
        let outputs = self.add_call(fn_desc, input_and_mutable);
        assert_eq!(outputs.len(), N);
        outputs.try_into().unwrap()
    }

    pub fn add_parameter_existing(&mut self, interface_type: InterfaceType, variable: usize) {
        self.procedure.borrow_mut().add_parameter(interface_type, variable);
    }
    pub fn add_parameter(&mut self, param_type: ParamType, name: &str) -> usize {
        let var = self.procedure.borrow_mut().new_variable(param_type.data_type.clone(), name);
        self.add_parameter_existing(param_type.interface_type, var);
        var
    }
    pub fn add_input_parameter(&mut self, data_type: DataType, name: &str) -> usize {
        self.add_parameter(ParamType::new(InterfaceType::Input, data_type), name)
    }
    pub fn add_single_input_parameter(&mut self, type_name: &str, name: &str) -> usize {
        self.add_parameter(ParamType::single_input(type_name), name)
    }
    pub fn add_single_mutable_parameter(&mut self, type_name: &str, name: &str) -> usize {
        self.add_parameter(ParamType::single_mutable(type_name), name)
    }
    pub fn add_output_parameter(&mut self, variable: usize) {
        self.add_parameter_existing(InterfaceType::Output, variable);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_branching_procedure() {
        let proc = Rc::new(RefCell::new(Procedure::default()));
        let mut builder = ProcedureBuilder::new(proc.clone());
        let cond = builder.add_single_input_parameter("bool", "cond");
        let value = builder.add_single_input_parameter("int", "value");
        let inc = FunctionDesc::new("inc", vec![ParamType::single_input("int"), ParamType::single_output("int")]);
        let mut branch = builder.add_branch(cond);
        let out_true = branch.branch_true.add_call(&inc, &[value])[0];
        let out_false = branch.branch_false.add_call(&inc, &[value])[0];
        let mut after = ProcedureBuilder::after_branch(&branch);
        after.add_destruct(out_true);
        after.add_destruct(out_false);
        after.add_return();
        let proc = proc.borrow();
        assert_eq!(proc.params.len(), 2);
        assert!(proc.entry.is_some());
        // Both destructs chain into the single return.
        let returns = proc.instructions.iter().filter(|i| matches!(i.kind, InstructionKind::Return)).count();
        assert_eq!(returns, 1);
    }
    #[test]
    fn loop_cursors() {
        let proc = Rc::new(RefCell::new(Procedure::default()));
        let mut builder = ProcedureBuilder::new(proc.clone());
        let loop_ = builder.add_loop();
        builder.add_loop_break(&loop_);
        // Upstream add_loop_break clears the builder's cursors.
        assert!(builder.cursors().is_empty());
        let mut after = ProcedureBuilder::with_cursor(proc.clone(), InstructionCursor::Entry);
        after.set_cursor_after_loop(&loop_);
        assert_eq!(after.cursors(), &[InstructionCursor::Dummy(loop_.end)]);
        after.add_return();
        // Upstream add_return also clears cursors (cursors_ = {}), so the
        // Dummy(end) cursor must be checked before adding the return.
        assert!(after.cursors().is_empty());
    }
}
