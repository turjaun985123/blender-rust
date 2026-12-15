//! Script operators: run a Python file, reload scripts.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_script/script_edit.cc";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written-partial: Python interpreter execution and script reloading omitted";

/// Operator property definition (stand-in for an RNA operator property).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str, pub label: &'static str }
pub const fn prop(identifier: &'static str, kind: &'static str, label: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, label }
}
/// Operator type definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub flags: &'static [&'static str], pub properties: &'static [PropertyDef],
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef{idname:"SCRIPT_OT_python_file_run",name:"Run Python File",description:"Run Python file",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO","OPTYPE_INTERNAL"],
        properties:&[prop("filepath","filepath","File Path")]},
    OperatorDef{idname:"SCRIPT_OT_reload",name:"Reload Scripts",description:"Reload scripts",flags:&[],properties:&[]},
];
/// Outcome of validating a run request (execution itself needs the interpreter).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOutcome { Ready, EmptyPath, NotPythonFile }
pub fn validate_python_file(filepath: &str) -> RunOutcome {
    if filepath.is_empty() { return RunOutcome::EmptyPath; }
    if filepath.ends_with(".py") { RunOutcome::Ready } else { RunOutcome::NotPythonFile }
}
/// Reload always succeeds at the operator level; it re-registers script types.
pub fn reload_scripts(registered: &mut Vec<String>, script_types: &[&str]) -> usize {
    registered.clear();
    registered.extend(script_types.iter().map(|s| s.to_string()));
    registered.len()
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn validate_and_reload(){
   assert_eq!(validate_python_file("/tmp/a.py"), RunOutcome::Ready);
   assert_eq!(validate_python_file(""), RunOutcome::EmptyPath);
   assert_eq!(validate_python_file("/tmp/a.txt"), RunOutcome::NotPythonFile);
   let mut reg = vec!["old".to_string()];
   assert_eq!(reload_scripts(&mut reg, &["A","B"]), 2);
 }
}
