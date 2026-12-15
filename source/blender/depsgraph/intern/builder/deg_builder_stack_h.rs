//! Builder call-stack tracing: cheap entries pushed while a builder step
//! runs, popped by a scoped guard, printable as a backtrace table.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_stack.h";
pub const ORIGINAL_LINES: usize = 133;
pub const STATUS: &str = "written";

/// What a stack entry points at. Names are captured eagerly here; the
/// upstream entry stores a pointer and formats lazily, which needs the
/// DNA types this self-contained file does not have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind { Id, Constraint, Modifier, PoseChannel }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    /// Type label for IDs (from ID type info), fixed label otherwise.
    pub type_label: String,
    pub name: String,
}
impl Entry {
    pub fn id(type_label: impl Into<String>, name: impl Into<String>) -> Self {
        Self { kind: EntryKind::Id, type_label: type_label.into(), name: name.into() }
    }
    pub fn constraint(name: impl Into<String>) -> Self {
        Self { kind: EntryKind::Constraint, type_label: "Constraint".into(), name: name.into() }
    }
    pub fn modifier(name: impl Into<String>) -> Self {
        Self { kind: EntryKind::Modifier, type_label: "Modifier".into(), name: name.into() }
    }
    pub fn pose_channel(name: impl Into<String>) -> Self {
        Self { kind: EntryKind::PoseChannel, type_label: "Pose Channel".into(),
               name: name.into() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BuilderStack { stack: Vec<Entry> }

/// RAII guard: pops its entry on drop. Not cloneable, mirroring upstream.
pub struct ScopedEntry<'a> { stack: Option<&'a mut Vec<Entry>> }
impl Drop for ScopedEntry<'_> {
    fn drop(&mut self) {
        if let Some(stack) = self.stack.take() {
            debug_assert!(!stack.is_empty());
            stack.pop();
        }
    }
}
impl<'a> ScopedEntry<'a> {
    /// Move semantics: the moved-from guard no longer pops.
    pub fn into_inner(mut self) -> Option<&'a mut Vec<Entry>> { self.stack.take() }
}

impl BuilderStack {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.stack.is_empty() }
    pub fn depth(&self) -> usize { self.stack.len() }
    pub fn entries(&self) -> &[Entry] { &self.stack }

    /// Push an entry; the returned guard pops it when dropped. Because the
    /// guard borrows the stack mutably, nested tracing in Rust code uses
    /// `trace_with` below; this form suits single-level scopes.
    pub fn trace(&mut self, entry: Entry) -> ScopedEntry<'_> {
        self.stack.push(entry);
        ScopedEntry { stack: Some(&mut self.stack) }
    }

    /// Nested tracing: push, run `f` with the stack, pop afterwards.
    pub fn trace_with<R>(&mut self, entry: Entry, f: impl FnOnce(&mut Self) -> R) -> R {
        self.stack.push(entry);
        let result = f(self);
        self.stack.pop();
        result
    }

    pub fn print_backtrace(&self, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        backtrace::write_backtrace(&self.stack, out)
    }
    pub fn backtrace_string(&self) -> String {
        let mut s = String::new();
        let _ = self.print_backtrace(&mut s);
        s
    }
}

pub mod backtrace {
    use super::Entry;
    pub const COLUMN_SPACING: usize = 4;
    pub const PRINT_DEPTH_WIDTH: usize = 5 + COLUMN_SPACING;
    pub const PRINT_TYPE_WIDTH: usize = 21 + COLUMN_SPACING;

    pub fn write_backtrace(entries: &[Entry], out: &mut dyn std::fmt::Write)
        -> std::fmt::Result
    {
        writeln!(out, "{:<width$}{:<type_width$}{}", "Depth", "Type", "Name",
                 width = PRINT_DEPTH_WIDTH, type_width = PRINT_TYPE_WIDTH)?;
        writeln!(out, "{:<width$}{:<type_width$}{}", "-----", "----", "----",
                 width = PRINT_DEPTH_WIDTH, type_width = PRINT_TYPE_WIDTH)?;
        for (i, entry) in entries.iter().enumerate() {
            writeln!(out, "{:<width$}{:<type_width$}{}", i + 1, entry.type_label,
                     entry.name, width = PRINT_DEPTH_WIDTH,
                     type_width = PRINT_TYPE_WIDTH)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_entry_pops() {
        let mut stack = BuilderStack::new();
        {
            let _guard = stack.trace(Entry::id("Object", "Cube"));
        }
        assert!(stack.is_empty());
    }
    #[test]
    fn nested_trace_and_backtrace() {
        let mut stack = BuilderStack::new();
        stack.trace_with(Entry::id("Object", "Cube"), |s| {
            s.trace_with(Entry::pose_channel("root"), |s| {
                assert_eq!(s.depth(), 2);
                let text = s.backtrace_string();
                assert!(text.contains("Depth"));
                assert!(text.contains("Pose Channel"));
                assert!(text.contains("root"));
            });
            assert_eq!(s.depth(), 1);
        });
        assert!(stack.is_empty());
    }
}
