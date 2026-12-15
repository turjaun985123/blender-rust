//! Spreadsheet drawer interface.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_draw.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

/// Parameters handed to a cell draw callback (pixels, region space).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellDrawParams {
    pub xmin: i32,
    pub ymin: i32,
    pub width: i32,
    pub height: i32,
}
impl CellDrawParams {
    pub fn xmax(&self) -> i32 { self.xmin + self.width }
    pub fn ymax(&self) -> i32 { self.ymin + self.height }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x < self.xmax() && y >= self.ymin && y < self.ymax()
    }
}

/// Drawer interface: concrete drawers supply cell contents and widths;
/// the region draw routine (in the .cc equivalent) supplies the chrome.
pub trait SpreadsheetDrawer {
    fn left_column_width(&self) -> i32;
    fn top_row_height(&self) -> i32;
    fn row_height(&self) -> i32;
    fn tot_rows(&self) -> i32 { 0 }
    fn tot_columns(&self) -> i32 { 0 }
    fn column_width(&self, _column_index: i32) -> i32 { 0 }
    /// Text drawn in a header cell (empty for the base drawer).
    fn draw_top_row_cell(&self, _column_index: i32, _params: &CellDrawParams) -> String {
        String::new()
    }
    fn draw_left_column_cell(&self, _row_index: i32, _params: &CellDrawParams) -> String {
        String::new()
    }
    fn draw_content_cell(
        &self, _row_index: i32, _column_index: i32, _params: &CellDrawParams,
    ) -> String {
        String::new()
    }
    /// Total content width including the index column.
    fn total_width(&self) -> i32 {
        self.left_column_width()
            + (0..self.tot_columns()).map(|i| self.column_width(i)).sum::<i32>()
    }
    /// Total content height including the header row.
    fn total_height(&self) -> i32 {
        self.top_row_height() + self.tot_rows() * self.row_height()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct D;
    impl SpreadsheetDrawer for D {
        fn left_column_width(&self) -> i32 { 50 }
        fn top_row_height(&self) -> i32 { 20 }
        fn row_height(&self) -> i32 { 18 }
        fn tot_rows(&self) -> i32 { 3 }
        fn tot_columns(&self) -> i32 { 2 }
        fn column_width(&self, _i: i32) -> i32 { 100 }
    }
    #[test]
    fn totals() {
        assert_eq!(D.total_width(), 250);
        assert_eq!(D.total_height(), 74);
        let p = CellDrawParams { xmin: 0, ymin: 0, width: 10, height: 10 };
        assert!(p.contains(9, 9) && !p.contains(10, 5));
    }
}
