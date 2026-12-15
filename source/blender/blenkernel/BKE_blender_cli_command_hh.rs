//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_cli_command.hh` (commit 7d892b4e).
//! Registered `--command` CLI handlers.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_cli_command.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: registry is thread-local; context is an opaque stand-in";

use std::cell::RefCell;
/// Context stand-in passed to command execution.
#[derive(Clone, Debug, Default)]
pub struct BContext { pub filepath: String }
/// A registered CLI command. Non-copyable/non-movable upstream; boxed
/// trait objects here.
pub trait CommandHandler {
    /// Matched against `--command {id}`.
    fn id(&self) -> &str;
    /// Main execution function; return value is the exit code.
    fn exec(&mut self, context: &mut BContext, args: &[String]) -> i32;
    /// True when one or more registered commands share an ID.
    fn is_duplicate(&self) -> bool { false }
    fn set_duplicate(&mut self, _value: bool) {}
}
struct Entry { handler: Box<dyn CommandHandler>, duplicate: bool }
thread_local! {
    static COMMANDS: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}
pub fn bke_blender_cli_command_register(mut cmd: Box<dyn CommandHandler>) {
    COMMANDS.with(|c| {
        let mut c = c.borrow_mut();
        let duplicate = c.iter().any(|e| e.handler.id() == cmd.id());
        if duplicate {
            for e in c.iter_mut().filter(|e| e.handler.id() == cmd.id()) {
                e.duplicate = true;
                e.handler.set_duplicate(true);
            }
            cmd.set_duplicate(true);
        }
        c.push(Entry { handler: cmd, duplicate });
    });
}
/// Unregister the command with `id`; returns whether one was removed.
pub fn bke_blender_cli_command_unregister(id: &str) -> bool {
    COMMANDS.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(i) = c.iter().position(|e| e.handler.id() == id) {
            c.remove(i); true
        } else { false }
    })
}
/// Execute the command registered as `id`; returns its exit code, or
/// 1 when no such command exists.
pub fn bke_blender_cli_command_exec(context: &mut BContext, id: &str, args: &[String]) -> i32 {
    COMMANDS.with(|c| {
        let mut c = c.borrow_mut();
        match c.iter_mut().find(|e| e.handler.id() == id) {
            Some(entry) => entry.handler.exec(context, args),
            None => 1,
        }
    })
}
pub fn bke_blender_cli_command_print_help() -> String {
    COMMANDS.with(|c| {
        let mut out = String::from("Available commands:\n");
        for e in c.borrow().iter() {
            out.push_str(&format!("  --command {}{}\n", e.handler.id(),
                if e.duplicate { " (duplicate)" } else { "" }));
        }
        out
    })
}
pub fn bke_blender_cli_command_free_all() {
    COMMANDS.with(|c| c.borrow_mut().clear());
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Echo { duplicate: bool }
    impl CommandHandler for Echo {
        fn id(&self) -> &str { "echo" }
        fn exec(&mut self, _c: &mut BContext, args: &[String]) -> i32 { args.len() as i32 }
        fn is_duplicate(&self) -> bool { self.duplicate }
        fn set_duplicate(&mut self, v: bool) { self.duplicate = v; }
    }
    #[test]
    fn register_exec_unregister() {
        bke_blender_cli_command_free_all();
        bke_blender_cli_command_register(Box::new(Echo { duplicate: false }));
        let mut ctx = BContext::default();
        assert_eq!(bke_blender_cli_command_exec(&mut ctx, "echo", &["a".into(), "b".into()]), 2);
        assert_eq!(bke_blender_cli_command_exec(&mut ctx, "missing", &[]), 1);
        assert!(bke_blender_cli_command_print_help().contains("echo"));
        assert!(bke_blender_cli_command_unregister("echo"));
        bke_blender_cli_command_free_all();
    }
}
