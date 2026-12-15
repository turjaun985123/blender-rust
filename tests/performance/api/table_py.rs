//! Markdown table printing for benchmark status.
//! Rust conversion of upstream Blender `tests/performance/api/table.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/table.py";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment { Left, Right }
#[derive(Clone, Debug)]
pub struct MarkdownColumn {
    pub name: String, pub width: usize, pub is_visible: bool,
    pub alignment: Alignment, pub key: Option<String>,
}
impl MarkdownColumn {
    pub fn new(name: &str, width: usize, is_visible: bool, alignment: Alignment, key: Option<String>) -> Self {
        Self { name: name.into(), width: width.max(name.len()), is_visible, alignment, key }
    }
    pub fn simple(name: &str) -> Self { Self::new(name, 10, true, Alignment::Left, None) }
}
#[derive(Clone, Debug, Default)]
pub struct MarkdownTable { pub columns: Vec<MarkdownColumn>, pub show_header: bool }
impl MarkdownTable {
    pub fn new() -> Self { Self { columns: Vec::new(), show_header: true } }
    pub fn add_column(&mut self, column: MarkdownColumn) { self.columns.push(column); }
    pub fn header_lines(&self) -> Vec<String> {
        if !self.show_header { return Vec::new(); }
        let mut values = Vec::new(); let mut lines = Vec::new();
        for c in self.columns.iter().filter(|c| c.is_visible) {
            values.push(format!("{:<width$}", c.name, width = c.width));
            let ch = if c.alignment == Alignment::Right { ':' } else { '-' };
            lines.push(format!("{}{}", "-".repeat(c.width.saturating_sub(1)), ch));
        }
        vec![format!("| {} |", values.join(" | ")), format!("| {} |", lines.join(" | "))]
    }
    pub fn print_header(&self) { for l in self.header_lines() { println!("{l}"); } }
    pub fn row_line(&mut self, row_values: &[String]) -> String {
        let mut values = Vec::new();
        for (c, v) in self.columns.iter_mut().zip(row_values) {
            if !c.is_visible { continue; }
            if v.len() > c.width { c.width = v.len(); }
            values.push(match c.alignment {
                Alignment::Left => format!("{:<width$}", v, width = c.width),
                Alignment::Right => format!("{:>width$}", v, width = c.width),
            });
        }
        format!("| {} |", values.join(" | "))
    }
    pub fn print_row(&mut self, row_values: &[String]) { println!("{}", self.row_line(row_values)); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn header_and_row() {
        let mut t = MarkdownTable::new();
        t.add_column(MarkdownColumn::new("test", 4, true, Alignment::Left, None));
        t.add_column(MarkdownColumn::new("time", 4, true, Alignment::Right, None));
        t.add_column(MarkdownColumn::new("hidden", 6, false, Alignment::Left, None));
        assert_eq!(t.header_lines()[0], "| test | time |");
        assert_eq!(t.header_lines()[1], "| ---- | ---: |");
        assert_eq!(t.row_line(&["a".into(), "1.5".into(), "x".into()]), "| a    |  1.5 |");
    }
    #[test] fn width_grows() {
        let mut t = MarkdownTable::new(); t.add_column(MarkdownColumn::simple("x"));
        let _ = t.row_line(&["a-very-long-value".into()]);
        assert_eq!(t.columns[0].width, 17);
    }
}
