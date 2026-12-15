//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_procedure.cc`.
//! Procedure implementation: instruction/variable management, validation and dot export.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_procedure.cc";
pub const ORIGINAL_LINES: u32 = 882;
pub const STATUS: &str = "written-partial: pointer graph replaced by index-based IR; dot export simplified (no socket ports)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataType { pub category: DataCategory, pub type_name: String }
impl DataType {
    pub fn single(type_name: &str) -> Self { Self { category: DataCategory::Single, type_name: type_name.into() } }
    pub fn vector(type_name: &str) -> Self { Self { category: DataCategory::Vector, type_name: type_name.into() } }
    pub fn is_single(&self) -> bool { self.category == DataCategory::Single }
    pub fn is_vector(&self) -> bool { self.category == DataCategory::Vector }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterfaceType { Input, Output, Mutable }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamType { pub interface_type: InterfaceType, pub data_type: DataType }
impl ParamType {
    pub fn new(interface_type: InterfaceType, data_type: DataType) -> Self { Self { interface_type, data_type } }
}

/// Instruction kinds, in upstream declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstructionType { Call, Branch, Destruct, Dummy, Return }

/// Where a new instruction should be linked in: after an existing
/// instruction (or a branch arm), or at the procedure entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstructionCursor {
    None,
    Entry,
    Call(usize),
    Destruct(usize),
    Branch { instruction: usize, branch_output: bool },
    Dummy(usize),
}
impl InstructionCursor {
    pub fn for_entry() -> Self { Self::Entry }
    pub fn instruction(&self) -> Option<usize> {
        match self {
            Self::None | Self::Entry => None,
            Self::Call(i) | Self::Destruct(i) | Self::Dummy(i) => Some(*i),
            Self::Branch { instruction, .. } => Some(*instruction),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Variable {
    pub data_type: DataType,
    pub name: String,
    pub users: Vec<usize>,
    pub index_in_procedure: usize,
}

#[derive(Clone, Debug)]
pub enum InstructionKind {
    Call { fn_name: String, param_types: Vec<ParamType>, params: Vec<Option<usize>>, next: Option<usize> },
    Branch { condition: Option<usize>, branch_true: Option<usize>, branch_false: Option<usize> },
    Destruct { variable: Option<usize>, next: Option<usize> },
    Dummy { next: Option<usize> },
    Return,
}
#[derive(Clone, Debug)]
pub struct Instruction {
    pub kind: InstructionKind,
    pub prev: Vec<InstructionCursor>,
}
impl Instruction {
    pub fn instruction_type(&self) -> InstructionType {
        match self.kind {
            InstructionKind::Call { .. } => InstructionType::Call,
            InstructionKind::Branch { .. } => InstructionType::Branch,
            InstructionKind::Destruct { .. } => InstructionType::Destruct,
            InstructionKind::Dummy { .. } => InstructionType::Dummy,
            InstructionKind::Return => InstructionType::Return,
        }
    }
    pub fn next(&self) -> Option<usize> {
        match &self.kind {
            InstructionKind::Call { next, .. }
            | InstructionKind::Destruct { next, .. }
            | InstructionKind::Dummy { next } => *next,
            _ => None,
        }
    }
    pub fn set_next(&mut self, next: Option<usize>) {
        match &mut self.kind {
            InstructionKind::Call { next: n, .. }
            | InstructionKind::Destruct { next: n, .. }
            | InstructionKind::Dummy { next: n } => *n = next,
            _ => panic!("instruction has no single next"),
        }
    }
    pub fn used_variables(&self) -> Vec<usize> {
        match &self.kind {
            InstructionKind::Call { params, .. } => params.iter().flatten().copied().collect(),
            InstructionKind::Branch { condition, .. } => condition.iter().copied().collect(),
            InstructionKind::Destruct { variable, .. } => variable.iter().copied().collect(),
            _ => Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter { pub interface_type: InterfaceType, pub variable: usize }

#[derive(Clone, Debug, Default)]
pub struct Procedure {
    pub variables: Vec<Variable>,
    pub instructions: Vec<Instruction>,
    pub params: Vec<Parameter>,
    pub entry: Option<usize>,
    pub owned_functions: Vec<String>,
    pub prepared: bool,
}
impl Procedure {
    pub fn new() -> Self { Self::default() }

    pub fn new_variable(&mut self, data_type: DataType, name: impl Into<String>) -> usize {
        let index = self.variables.len();
        self.variables.push(Variable { data_type, name: name.into(), users: Vec::new(), index_in_procedure: index });
        index
    }
    fn push_instruction(&mut self, kind: InstructionKind) -> usize {
        self.instructions.push(Instruction { kind, prev: Vec::new() });
        self.instructions.len() - 1
    }
    pub fn new_call_instruction(&mut self, fn_name: &str, param_types: Vec<ParamType>) -> usize {
        let params = vec![None; param_types.len()];
        self.push_instruction(InstructionKind::Call { fn_name: fn_name.into(), param_types, params, next: None })
    }
    pub fn new_branch_instruction(&mut self) -> usize {
        self.push_instruction(InstructionKind::Branch { condition: None, branch_true: None, branch_false: None })
    }
    pub fn new_destruct_instruction(&mut self) -> usize {
        self.push_instruction(InstructionKind::Destruct { variable: None, next: None })
    }
    pub fn new_dummy_instruction(&mut self) -> usize {
        self.push_instruction(InstructionKind::Dummy { next: None })
    }
    pub fn new_return_instruction(&mut self) -> usize {
        self.push_instruction(InstructionKind::Return)
    }
    pub fn add_parameter(&mut self, interface_type: InterfaceType, variable: usize) {
        self.params.push(Parameter { interface_type, variable });
    }
    /// Record a function whose lifetime this procedure owns.
    pub fn construct_function(&mut self, fn_name: &str) -> usize {
        self.owned_functions.push(fn_name.into());
        self.owned_functions.len() - 1
    }
    pub fn set_entry(&mut self, entry: usize) { self.entry = Some(entry); }
    pub fn prepare_for_execution(&mut self) { self.prepared = true; }

    /// Link `next` after the position named by `cursor`, maintaining
    /// predecessor lists.
    pub fn cursor_set_next(&mut self, cursor: InstructionCursor, next: Option<usize>) {
        match cursor {
            InstructionCursor::Entry => self.entry = next,
            InstructionCursor::Call(i) | InstructionCursor::Destruct(i) | InstructionCursor::Dummy(i) => {
                self.instructions[i].set_next(next);
            }
            InstructionCursor::Branch { instruction, branch_output } => {
                if let InstructionKind::Branch { branch_true, branch_false, .. } = &mut self.instructions[instruction].kind {
                    if branch_output { *branch_true = next; } else { *branch_false = next; }
                } else { panic!("cursor does not name a branch"); }
            }
            InstructionCursor::None => panic!("empty cursor"),
        }
        if let Some(n) = next {
            if !self.instructions[n].prev.contains(&cursor) {
                self.instructions[n].prev.push(cursor);
            }
        }
    }
    pub fn cursor_next(&self, cursor: InstructionCursor) -> Option<usize> {
        match cursor {
            InstructionCursor::Entry => self.entry,
            InstructionCursor::Call(i) | InstructionCursor::Destruct(i) | InstructionCursor::Dummy(i) => {
                self.instructions[i].next()
            }
            InstructionCursor::Branch { instruction, branch_output } => {
                match &self.instructions[instruction].kind {
                    InstructionKind::Branch { branch_true, branch_false, .. } => {
                        if branch_output { *branch_true } else { *branch_false }
                    }
                    _ => None,
                }
            }
            InstructionCursor::None => None,
        }
    }
    pub fn set_call_param(&mut self, instruction: usize, param_index: usize, variable: Option<usize>) {
        if let InstructionKind::Call { params, .. } = &mut self.instructions[instruction].kind {
            params[param_index] = variable;
        } else { panic!("not a call instruction"); }
        if let Some(v) = variable {
            if !self.variables[v].users.contains(&instruction) {
                self.variables[v].users.push(instruction);
            }
        }
    }
    pub fn set_branch_condition(&mut self, instruction: usize, variable: Option<usize>) {
        if let InstructionKind::Branch { condition, .. } = &mut self.instructions[instruction].kind {
            *condition = variable;
        } else { panic!("not a branch instruction"); }
        if let Some(v) = variable {
            if !self.variables[v].users.contains(&instruction) {
                self.variables[v].users.push(instruction);
            }
        }
    }
    pub fn set_destruct_variable(&mut self, instruction: usize, variable: Option<usize>) {
        if let InstructionKind::Destruct { variable: var, .. } = &mut self.instructions[instruction].kind {
            *var = variable;
        } else { panic!("not a destruct instruction"); }
    }

    pub fn validate(&self) -> bool {
        self.validate_all_instruction_pointers_set()
            && self.validate_all_params_provided()
            && self.validate_same_variables_in_one_call()
            && self.validate_parameters()
            && self.validate_initialization()
    }
    fn validate_all_instruction_pointers_set(&self) -> bool {
        if self.entry.is_none() { return false; }
        self.instructions.iter().all(|instr| match &instr.kind {
            InstructionKind::Call { next, .. }
            | InstructionKind::Destruct { next, .. }
            | InstructionKind::Dummy { next } => next.is_some(),
            InstructionKind::Branch { condition, branch_true, branch_false } => {
                condition.is_some() && branch_true.is_some() && branch_false.is_some()
            }
            InstructionKind::Return => true,
        })
    }
    fn validate_all_params_provided(&self) -> bool {
        self.instructions.iter().all(|instr| match &instr.kind {
            InstructionKind::Call { params, param_types, .. } => {
                params.len() == param_types.len() && params.iter().all(|p| p.is_some())
            }
            InstructionKind::Destruct { variable, .. } => variable.is_some(),
            _ => true,
        })
    }
    /// A variable may not be both written and read by the same call in a
    /// way that aliases two output/mutable slots.
    fn validate_same_variables_in_one_call(&self) -> bool {
        self.instructions.iter().all(|instr| match &instr.kind {
            InstructionKind::Call { params, param_types, .. } => {
                let mut written: Vec<usize> = Vec::new();
                for (param, ty) in params.iter().zip(param_types) {
                    if ty.interface_type != InterfaceType::Input {
                        if let Some(v) = param {
                            if written.contains(v) { return false; }
                            written.push(*v);
                        }
                    }
                }
                true
            }
            _ => true,
        })
    }
    fn validate_parameters(&self) -> bool {
        let mut seen: Vec<usize> = Vec::new();
        for param in &self.params {
            if param.variable >= self.variables.len() || seen.contains(&param.variable) {
                return false;
            }
            seen.push(param.variable);
        }
        true
    }
    /// Every variable read must be initialized on all paths reaching the
    /// read: inputs/mutables start initialized, outputs of a call become
    /// initialized, destruct makes a variable uninitialized again.
    fn validate_initialization(&self) -> bool {
        let Some(entry) = self.entry else { return false };
        let n_vars = self.variables.len();
        // state[instr] = (can_be_initialized, can_be_uninitialized) per var on entry.
        let mut states: Vec<Option<(Vec<bool>, Vec<bool>)>> = vec![None; self.instructions.len()];
        let mut init = vec![false; n_vars];
        for param in &self.params {
            if param.interface_type != InterfaceType::Output { init[param.variable] = true; }
        }
        let uninit: Vec<bool> = init.iter().map(|i| !i).collect();
        let mut work = vec![(entry, init, uninit)];
        while let Some((instr_i, can_init, can_uninit)) = work.pop() {
            let merged = match &mut states[instr_i] {
                None => { states[instr_i] = Some((can_init.clone(), can_uninit.clone())); true }
                Some((ci, cu)) => {
                    let mut changed = false;
                    for v in 0..n_vars {
                        if can_init[v] && !ci[v] { ci[v] = true; changed = true; }
                        if can_uninit[v] && !cu[v] { cu[v] = true; changed = true; }
                    }
                    changed
                }
            };
            if !merged { continue; }
            let (mut ci, mut cu) = states[instr_i].clone().unwrap();
            let instr = &self.instructions[instr_i];
            // Reads of possibly-uninitialized variables are invalid.
            let reads_ok = match &instr.kind {
                InstructionKind::Call { params, param_types, .. } => params.iter().zip(param_types).all(|(p, ty)| {
                    ty.interface_type == InterfaceType::Output
                        || p.map(|v| !cu[v]).unwrap_or(false)
                }),
                InstructionKind::Branch { condition, .. } => {
                    condition.map(|v| !cu[v]).unwrap_or(false)
                }
                _ => true,
            };
            if !reads_ok { return false; }
            match &instr.kind {
                InstructionKind::Call { params, param_types, next, .. } => {
                    for (p, ty) in params.iter().zip(param_types) {
                        if ty.interface_type != InterfaceType::Input {
                            if let Some(v) = p { ci[*v] = true; cu[*v] = false; }
                        }
                    }
                    if let Some(n) = next { work.push((*n, ci, cu)); }
                }
                InstructionKind::Branch { branch_true, branch_false, .. } => {
                    if let Some(n) = branch_true { work.push((*n, ci.clone(), cu.clone())); }
                    if let Some(n) = branch_false { work.push((*n, ci, cu)); }
                }
                InstructionKind::Destruct { variable, next } => {
                    if let Some(v) = variable { ci[*v] = false; cu[*v] = true; }
                    if let Some(n) = next { work.push((*n, ci, cu)); }
                }
                InstructionKind::Dummy { next } => {
                    if let Some(n) = next { work.push((*n, ci, cu)); }
                }
                InstructionKind::Return => {}
            }
        }
        true
    }

    pub fn to_dot(&self) -> String {
        let mut out = String::from("digraph Procedure {\n");
        for (i, instr) in self.instructions.iter().enumerate() {
            let label = match &instr.kind {
                InstructionKind::Call { fn_name, .. } => format!("Call {fn_name}"),
                InstructionKind::Branch { .. } => "Branch".into(),
                InstructionKind::Destruct { variable, .. } => format!("Destruct {:?}", variable),
                InstructionKind::Dummy { .. } => "Dummy".into(),
                InstructionKind::Return => "Return".into(),
            };
            out.push_str(&format!("  instr{i} [label=\"{label}\"];\n"));
            match &instr.kind {
                InstructionKind::Branch { branch_true, branch_false, .. } => {
                    if let Some(t) = branch_true { out.push_str(&format!("  instr{i} -> instr{t} [label=\"true\"];\n")); }
                    if let Some(f) = branch_false { out.push_str(&format!("  instr{i} -> instr{f} [label=\"false\"];\n")); }
                }
                _ => if let Some(n) = instr.next() {
                    out.push_str(&format!("  instr{i} -> instr{n};\n"));
                },
            }
        }
        out.push_str("}\n");
        out
    }
}


/// Dot export with variable annotations (upstream: a dedicated export
/// class walking instructions and variables).
pub struct ProcedureDotExport<'a> {
    procedure: &'a Procedure,
}
impl<'a> ProcedureDotExport<'a> {
    pub fn new(procedure: &'a Procedure) -> Self { Self { procedure } }
    pub fn export(&self) -> String {
        let mut out = self.procedure.to_dot();
        // Insert variable declarations before the closing brace.
        let mut vars = String::new();
        for (i, variable) in self.procedure.variables.iter().enumerate() {
            let kind = if variable.data_type.is_vector() { "Vector" } else { "Single" };
            vars.push_str(&format!(
                "  var{i} [shape=ellipse, label=\"{}: {} {}\"];\n",
                variable.name, variable.data_type.type_name, kind));
            for &user in &variable.users {
                vars.push_str(&format!("  var{i} -> instr{user} [style=dotted];\n"));
            }
        }
        out.insert_str(out.len() - 2, &vars);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_catches_missing_links() {
        let mut p = Procedure::new();
        let v = p.new_variable(DataType::single("int"), "v");
        p.add_parameter(InterfaceType::Input, v);
        let call = p.new_call_instruction("use", vec![
            ParamType::new(InterfaceType::Input, DataType::single("int"))]);
        p.set_call_param(call, 0, Some(v));
        p.cursor_set_next(InstructionCursor::for_entry(), Some(call));
        // No next instruction yet.
        assert!(!p.validate());
        let ret = p.new_return_instruction();
        p.cursor_set_next(InstructionCursor::Call(call), Some(ret));
        assert!(p.validate());
        let dot = ProcedureDotExport::new(&p).export();
        assert!(dot.contains("var0"));
        assert!(dot.contains("Call use"));
    }
    #[test]
    fn duplicate_written_variable_invalid() {
        let mut p = Procedure::new();
        let v = p.new_variable(DataType::single("int"), "v");
        let call = p.new_call_instruction("bad", vec![
            ParamType::new(InterfaceType::Output, DataType::single("int")),
            ParamType::new(InterfaceType::Mutable, DataType::single("int")),
        ]);
        p.set_call_param(call, 0, Some(v));
        p.set_call_param(call, 1, Some(v));
        let ret = p.new_return_instruction();
        p.cursor_set_next(InstructionCursor::for_entry(), Some(call));
        p.cursor_set_next(InstructionCursor::Call(call), Some(ret));
        assert!(!p.validate());
    }
}
