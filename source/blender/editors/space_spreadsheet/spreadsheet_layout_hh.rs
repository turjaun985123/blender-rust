//! Spreadsheet layout structures.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_layout.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// One laid-out column: values plus pixel width.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColumnLayout {
    pub name: String,
    pub display_name: String,
    pub width: i32,
    pub cells: Vec<String>,
}

/// Whole-table layout: columns, visible row indices, index column width
/// (default 100 px in the original).
#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetLayout {
    pub columns: Vec<ColumnLayout>,
    pub row_indices: Vec<usize>,
    pub index_column_width: i32,
}
impl Default for SpreadsheetLayout {
    fn default() -> Self {
        Self { columns: Vec::new(), row_indices: Vec::new(), index_column_width: 100 }
    }
}
impl SpreadsheetLayout {
    pub fn tot_rows(&self) -> i32 { self.row_indices.len() as i32 }
    pub fn tot_columns(&self) -> i32 { self.columns.len() as i32 }
    pub fn column_x(&self, index: usize) -> i32 {
        self.index_column_width
            + self.columns.iter().take(index).map(|c| c.width).sum::<i32>()
    }
    pub fn total_width(&self) -> i32 {
        self.index_column_width + self.columns.iter().map(|c| c.width).sum::<i32>()
    }
    pub fn column_index_by_name(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_index_width_and_offsets() {
        let mut l = SpreadsheetLayout::default();
        assert_eq!(l.index_column_width, 100);
        l.columns.push(ColumnLayout { name: "a".into(), width: 80, ..Default::default() });
        l.columns.push(ColumnLayout { name: "b".into(), width: 60, ..Default::default() });
        assert_eq!(l.column_x(1), 180);
        assert_eq!(l.total_width(), 240);
        assert_eq!(l.column_index_by_name("b"), Some(1));
    }
}
