//! Backtrace table printing for the builder stack.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_stack.cc";
pub const ORIGINAL_LINES: usize = 95;
pub const STATUS: &str = "written";

use std::fmt::Write as _;

pub const COLUMN_SPACING: usize = 4;
pub const PRINT_DEPTH_WIDTH: usize = 5 + COLUMN_SPACING;
/// Guessed from the longest common type label plus padding, as upstream.
pub const PRINT_TYPE_WIDTH: usize = 21 + COLUMN_SPACING;

/// One printable entry; ID entries carry their type label and the name
/// without its two-character ID prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Id { type_name: String, name: String },
    Constraint { name: String },
    Modifier { name: String },
    PoseChannel { name: String },
}
impl Entry {
    /// Build from a raw ID name such as "OBCube" plus its type label.
    pub fn from_id(type_name: impl Into<String>, raw_id_name: &str) -> Self {
        let name = raw_id_name.get(2..).unwrap_or(raw_id_name).to_string();
        Entry::Id { type_name: type_name.into(), name }
    }
    fn type_label(&self) -> &str {
        match self {
            Entry::Id { type_name, .. } => type_name,
            Entry::Constraint { .. } => "Constraint",
            Entry::Modifier { .. } => "Modifier",
            Entry::PoseChannel { .. } => "Pose Channel",
        }
    }
    fn name(&self) -> &str {
        match self {
            Entry::Id { name, .. } | Entry::Constraint { name }
            | Entry::Modifier { name } | Entry::PoseChannel { name } => name,
        }
    }
}

fn print_entry(out: &mut String, entry: &Entry) {
    let _ = writeln!(out, "{:<width$}{}", entry.type_label(), entry.name(),
                     width = PRINT_TYPE_WIDTH);
}

#[derive(Clone, Debug, Default)]
pub struct BuilderStack { pub entries: Vec<Entry> }
impl BuilderStack {
    pub fn print_backtrace(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "{:<dw$}{:<tw$}{}", "Depth", "Type", "Name",
                         dw = PRINT_DEPTH_WIDTH, tw = PRINT_TYPE_WIDTH);
        let _ = writeln!(out, "{:<dw$}{:<tw$}{}", "-----", "----", "----",
                         dw = PRINT_DEPTH_WIDTH, tw = PRINT_TYPE_WIDTH);
        for (i, entry) in self.entries.iter().enumerate() {
            let _ = write!(out, "{:<dw$}", i + 1, dw = PRINT_DEPTH_WIDTH);
            print_entry(&mut out, entry);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_layout_and_id_prefix_stripped() {
        let stack = BuilderStack { entries: vec![
            Entry::from_id("Object", "OBCube"),
            Entry::Constraint { name: "IK".into() },
            Entry::Modifier { name: "Subsurf".into() },
            Entry::PoseChannel { name: "root".into() },
        ]};
        let text = stack.print_backtrace();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 6);
        assert!(lines[0].starts_with("Depth"));
        assert!(lines[2].contains("Object") && lines[2].ends_with("Cube"));
        assert!(lines[3].contains("Constraint"));
        assert!(lines[5].contains("Pose Channel"));
        // Depth column is 9 wide, type column 25 wide.
        assert_eq!(&lines[2][..9], "1        ");
    }
}
