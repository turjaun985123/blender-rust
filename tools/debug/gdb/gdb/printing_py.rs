//! Stub `gdb.printing` module for type checking: the PrettyPrinter base class.
//!
//! Converted from upstream Blender `tools/debug/gdb/gdb/printing.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/gdb/gdb/printing.py";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";


/// Base class stub: a named printer with optional subprinters,
/// callable on a value. Registration semantics live in real GDB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrettyPrinter {
    pub name: String,
    pub subprinters: Vec<String>,
}

impl PrettyPrinter {
    pub fn new(name: &str, subprinters: Option<Vec<String>>) -> Self {
        Self { name: name.to_string(), subprinters: subprinters.unwrap_or_default() }
    }

    /// The stub call returns nothing; real printers return a printer
    /// object or `None` for values they do not handle.
    pub fn call(&self, _value_type_name: Option<&str>) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stub_printer() {
        let printer = PrettyPrinter::new("blender-pretty-printers", None);
        assert_eq!(printer.name, "blender-pretty-printers");
        assert!(printer.call(Some("int")).is_none());
    }
}
