//! Internal declarations for the script space operators and registration.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_script/script_intern.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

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
/// Registration entry points declared here, defined in script_ops / script_edit.
pub const REGISTRATION_FUNCTIONS: &[&str] = &["script_operatortypes", "script_keymap"];
#[cfg(test)] mod tests { use super::*;
 #[test] fn two_operators_declared(){ assert_eq!(OPERATORS.len(),2); }
}
