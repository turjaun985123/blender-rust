//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_procedure_optimization.hh`.
//! Procedure optimization passes; currently moving destructs up to last use.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_procedure_optimization.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: index-based IR stand-in; single linear chain only, as upstream";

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

/// Move destruct instructions in the linear chain ending at
/// `block_end_instr` up so each variable is destructed right after its
/// last use in the chain. Destructs are not moved across branches: the
/// chain is followed backwards through single predecessors only.
/// Returns how many destructs changed position.
pub fn move_destructs_up(procedure: &mut Procedure, block_end_instr: usize) -> usize {
    // Reconstruct the linear chain ending at block_end_instr.
    let mut chain: Vec<usize> = vec![block_end_instr];
    loop {
        let current = *chain.first().unwrap();
        let prev = &procedure.instructions[current].prev;
        if prev.len() != 1 { break; }
        match prev[0] {
            InstructionCursor::Call(i) | InstructionCursor::Destruct(i) | InstructionCursor::Dummy(i) => {
                if chain.contains(&i) { break; }
                chain.insert(0, i);
            }
            _ => break,
        }
    }
    // For each destruct, find the last use of its variable before it.
    let mut reordered: Vec<usize> = Vec::new();
    let mut pending: Vec<(usize, usize)> = Vec::new(); // (destruct instr, variable)
    for &instr in &chain {
        match &procedure.instructions[instr].kind {
            InstructionKind::Destruct { variable: Some(var), .. } => pending.push((instr, *var)),
            _ => reordered.push(instr),
        }
    }
    let mut moved = 0;
    for (destruct_instr, var) in pending {
        let last_use = reordered.iter().rposition(|&i| {
            match &procedure.instructions[i].kind {
                InstructionKind::Call { params, .. } => params.contains(&Some(var)),
                InstructionKind::Branch { condition, .. } => *condition == Some(var),
                _ => false,
            }
        });
        let insert_at = last_use.map(|p| p + 1).unwrap_or(0);
        if chain.iter().position(|&i| i == destruct_instr) != Some(insert_at) { moved += 1; }
        reordered.insert(insert_at, destruct_instr);
    }
    // Relink the chain, preserving what followed the block end.
    let after = procedure.instructions[block_end_instr].next();
    for (index, &instr) in reordered.iter().enumerate() {
        let next = reordered.get(index + 1).copied().or(after);
        if !matches!(procedure.instructions[instr].kind, InstructionKind::Branch { .. } | InstructionKind::Return) {
            procedure.instructions[instr].set_next(next);
        }
        procedure.instructions[instr].prev.clear();
    }
    for (index, &instr) in reordered.iter().enumerate().skip(1) {
        let prev_instr = reordered[index - 1];
        let cursor = match &procedure.instructions[prev_instr].kind {
            InstructionKind::Call { .. } => InstructionCursor::Call(prev_instr),
            InstructionKind::Destruct { .. } => InstructionCursor::Destruct(prev_instr),
            _ => InstructionCursor::Dummy(prev_instr),
        };
        procedure.instructions[instr].prev.push(cursor);
    }
    if let Some(first) = reordered.first() {
        if procedure.entry.map(|e| chain.contains(&e)).unwrap_or(false) {
            procedure.entry = Some(*first);
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destruct_moves_after_last_use() {
        let mut p = Procedure::default();
        let a = p.new_variable(DataType::single("int"), "a");
        let b = p.new_variable(DataType::single("int"), "b");
        let use_a = p.new_call_instruction("use", vec![ParamType::single_input("int")]);
        let use_b = p.new_call_instruction("use", vec![ParamType::single_input("int")]);
        for (instr, var) in [(use_a, a), (use_b, b)] {
            if let InstructionKind::Call { params, .. } = &mut p.instructions[instr].kind {
                params[0] = Some(var);
            }
        }
        let destruct_a = p.new_destruct_instruction();
        let destruct_b = p.new_destruct_instruction();
        for (instr, var) in [(destruct_a, a), (destruct_b, b)] {
            if let InstructionKind::Destruct { variable, .. } = &mut p.instructions[instr].kind {
                *variable = Some(var);
            }
        }
        let ret = p.new_return_instruction();
        p.cursor_set_next(InstructionCursor::Entry, Some(use_a));
        p.cursor_set_next(InstructionCursor::Call(use_a), Some(use_b));
        p.cursor_set_next(InstructionCursor::Call(use_b), Some(destruct_a));
        p.cursor_set_next(InstructionCursor::Destruct(destruct_a), Some(destruct_b));
        p.cursor_set_next(InstructionCursor::Destruct(destruct_b), Some(ret));
        let moved = move_destructs_up(&mut p, destruct_b);
        assert!(moved >= 1);
        // Chain is now use_a -> destruct_a -> use_b -> destruct_b -> ret.
        assert_eq!(p.instructions[use_a].next(), Some(destruct_a));
        assert_eq!(p.instructions[destruct_a].next(), Some(use_b));
        assert_eq!(p.instructions[use_b].next(), Some(destruct_b));
        assert_eq!(p.instructions[destruct_b].next(), Some(ret));
    }
}
