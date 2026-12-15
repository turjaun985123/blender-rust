//! Spreadsheet editor internal declarations.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_intern.hh";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written";

/// Width of the hover zone around a column edge: 0.3 * UI_UNIT_X.
pub fn spreadsheet_edge_action_zone(ui_unit_x: f32) -> f32 { ui_unit_x * 0.3 }

/// Column reorder visualisation state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReorderColumnVisualizationData {
    pub old_index: i32,
    pub new_index: i32,
    pub current_offset_x_px: i32,
}

/// Runtime (non-saved) spreadsheet space state. Copying keeps only the
/// row/column counts, matching the original copy constructor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceSpreadsheetRuntime {
    pub visible_rows: i32,
    pub tot_rows: i32,
    pub tot_columns: i32,
    pub top_row_height: i32,
    pub left_column_width: i32,
    pub reorder_column_visualization_data: Option<ReorderColumnVisualizationData>,
}
impl SpaceSpreadsheetRuntime {
    pub fn duplicate(&self) -> Self {
        Self {
            visible_rows: self.visible_rows,
            tot_rows: self.tot_rows,
            tot_columns: self.tot_columns,
            top_row_height: 0,
            left_column_width: 0,
            reorder_column_visualization_data: None,
        }
    }
}

/// Column geometry needed for hover queries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColumnGeometry {
    pub left_x: i32,
    pub right_x: i32,
    pub unavailable: bool,
}

/// Find the available column whose right edge is within the edge zone of
/// the cursor x (view coordinates). Header-only variant additionally
/// requires the cursor to be in the header row.
pub fn find_hovered_column_edge(
    columns: &[ColumnGeometry], cursor_x_view: f32, edge_zone: f32,
) -> Option<usize> {
    columns.iter().position(|c| {
        !c.unavailable && (cursor_x_view - c.right_x as f32).abs() < edge_zone
    })
}
pub fn find_hovered_column(columns: &[ColumnGeometry], cursor_x_view: f32) -> Option<usize> {
    columns.iter().position(|c| {
        !c.unavailable
            && cursor_x_view >= c.left_x as f32
            && cursor_x_view < c.right_x as f32
    })
}
pub fn is_hovering_header_row(cursor_y_view: f32, top_row_height: i32) -> bool {
    cursor_y_view <= 0.0 && cursor_y_view > -(top_row_height as f32)
}
pub fn find_hovered_column_header_edge(
    columns: &[ColumnGeometry], cursor: (f32, f32), top_row_height: i32, edge_zone: f32,
) -> Option<usize> {
    if !is_hovering_header_row(cursor.1, top_row_height) { return None; }
    find_hovered_column_edge(columns, cursor.0, edge_zone)
}
pub fn find_hovered_column_header(
    columns: &[ColumnGeometry], cursor: (f32, f32), top_row_height: i32,
) -> Option<usize> {
    if !is_hovering_header_row(cursor.1, top_row_height) { return None; }
    find_hovered_column(columns, cursor.0)
}

/// Names of the internal entry points declared by the header.
pub const INTERNAL_FUNCTIONS: &[&str] = &[
    "spreadsheet_operatortypes",
    "spreadsheet_get_object_eval",
    "viewer_node_log_lookup",
    "root_display_data_get",
    "root_geometry_set_get",
    "spreadsheet_data_set_region_panels_register",
    "find_hovered_column_header_edge",
    "find_hovered_column_header",
    "find_hovered_column_edge",
    "find_hovered_column",
    "get_data_source",
    "get_active_table_id",
];

#[cfg(test)]
mod tests {
    use super::*;
    fn cols() -> Vec<ColumnGeometry> {
        vec![
            ColumnGeometry { left_x: 50, right_x: 130, unavailable: false },
            ColumnGeometry { left_x: 130, right_x: 210, unavailable: true },
            ColumnGeometry { left_x: 210, right_x: 290, unavailable: false },
        ]
    }
    #[test]
    fn hover_queries_skip_unavailable() {
        let c = cols();
        assert_eq!(find_hovered_column(&c, 100.0), Some(0));
        assert_eq!(find_hovered_column(&c, 150.0), None);
        assert_eq!(find_hovered_column_edge(&c, 132.0, 6.0), Some(0));
        assert_eq!(find_hovered_column_header(&c, (100.0, -5.0), 20), Some(0));
        assert_eq!(find_hovered_column_header(&c, (100.0, -25.0), 20), None);
    }
    #[test]
    fn runtime_duplicate_resets_layout() {
        let r = SpaceSpreadsheetRuntime {
            visible_rows: 10, tot_rows: 99, tot_columns: 4,
            top_row_height: 20, left_column_width: 50,
            reorder_column_visualization_data: Some(Default::default()),
        };
        let d = r.duplicate();
        assert_eq!(d.tot_rows, 99);
        assert_eq!(d.top_row_height, 0);
        assert!(d.reorder_column_visualization_data.is_none());
    }
}
