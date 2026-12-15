//! Conversion of upstream Blender file `source/blender/python/intern/bpy_cli_command.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_cli_command.cc";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE CLI command registry";

pub const CAPSULE_NAME: &str = "bpy_cli_command";
pub const CAPSULE_NAME_INVALID: &str = "bpy_cli_command<invalid>";
pub const REGISTER_KEYWORDS: &[&str] = &["id", "execute"];
pub const EXIT_SUCCESS: i32 = 0;
pub const EXIT_FAILURE: i32 = 1;
/// Identifier check (`str.isidentifier` shape): alpha/underscore start,
/// then alphanumeric/underscore.
pub fn is_identifier(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandHandle { pub id: String, pub capsule_name: &'static str }
#[derive(Clone, Debug, Default)]
pub struct CliCommands { pub ids: Vec<String> }
impl CliCommands {
    /// `register_cli_command`: id must be an identifier, execute callable.
    pub fn register(&mut self, id: &str, callable: bool) -> Result<CommandHandle, String> {
        if !is_identifier(id) {
            return Err("The command id is not a valid identifier".to_string());
        }
        if !callable {
            return Err("The execute argument must be callable".to_string());
        }
        self.ids.push(id.to_string());
        Ok(CommandHandle { id: id.to_string(), capsule_name: CAPSULE_NAME })
    }
    /// `unregister_cli_command`: capsule is invalidated so a second
    /// unregister reports "already been removed".
    pub fn unregister(&mut self, handle: &mut CommandHandle) -> Result<(), String> {
        if handle.capsule_name == CAPSULE_NAME_INVALID {
            return Err("The command has already been removed".to_string());
        }
        if handle.capsule_name != CAPSULE_NAME {
            return Err(format!("Unrecognized capsule ID \"{}\"", handle.capsule_name));
        }
        handle.capsule_name = CAPSULE_NAME_INVALID;
        self.ids.retain(|i| i != &handle.id);
        Ok(())
    }
}
/// Exec result conversion: SystemExit code is unwrapped; non-int results
/// are a TypeError; overflow (-1 with error) yields EXIT_SUCCESS + error;
/// other failures yield EXIT_FAILURE.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecOutcome {
    Int(i32),
    SystemExit(Option<i32>),
    NonInt(String),
    Overflow,
    Error,
}
pub fn exec_exit_code(outcome: ExecOutcome) -> (i32, Option<String>) {
    match outcome {
        ExecOutcome::Int(code) => (code, None),
        ExecOutcome::SystemExit(code) => (code.unwrap_or(EXIT_SUCCESS), None),
        ExecOutcome::NonInt(type_name) => (EXIT_FAILURE,
            Some(format!("Expected an int return value, not a {}", type_name))),
        ExecOutcome::Overflow => (EXIT_SUCCESS, Some("overflow".to_string())),
        ExecOutcome::Error => (EXIT_FAILURE, Some("error".to_string())),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn register_unregister() {
        let mut cmds = CliCommands::default();
        assert!(cmds.register("9bad", true).is_err());
        assert!(cmds.register("ok_cmd", false).is_err());
        let mut handle = cmds.register("ok_cmd", true).unwrap();
        cmds.unregister(&mut handle).unwrap();
        assert!(cmds.unregister(&mut handle).is_err());
        assert_eq!(exec_exit_code(ExecOutcome::SystemExit(Some(3))).0, 3);
        assert_eq!(exec_exit_code(ExecOutcome::Error).0, EXIT_FAILURE);
    }
}
