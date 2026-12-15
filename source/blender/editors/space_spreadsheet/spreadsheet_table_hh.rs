//! Spreadsheet table declarations and DNA id types.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_table.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

/// Table id type (DNA eSpreadsheetTableIDType: geometry only).
pub const SPREADSHEET_TABLE_ID_TYPE_GEOMETRY: i32 = 0;
/// Table flag: manually edited tables survive garbage collection.
pub const SPREADSHEET_TABLE_FLAG_MANUALLY_EDITED: u32 = 1 << 0;
/// Column flag: no data currently, kept for position/width memory.
pub const SPREADSHEET_COLUMN_FLAG_UNAVAILABLE: u32 = 1 << 0;

/// Closure selector in a bundle tree-view path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ClosureInputOutput { #[default] None = 0, Input = 1, Output = 2 }

/// Bundle path: sequence of keys plus optional closure side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BundleTreeViewPath {
    pub bundle_path: Vec<String>,
    pub closure_input_output: ClosureInputOutput,
}

/// Geometry table id (DNA SpreadsheetTableIDGeometry fields).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableIdGeometry {
    pub viewer_path: Vec<String>,
    pub instance_ids: Vec<i32>,
    pub component_type: u8,
    pub attribute_domain: u8,
    pub object_eval_state: u8,
    pub geometry_item_type: u8, // 0 = domain, 1 = bundle
    pub bundle_path: BundleTreeViewPath,
    pub layer_index: i32,
}

/// Column record (DNA SpreadsheetColumn essentials).
#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetColumn {
    pub name: String,
    pub data_type: u8,
    pub flag: u32,
    pub width: f32,
    pub last_used: u32,
    pub display_name: Option<String>,
}
impl SpreadsheetColumn {
    pub fn is_available(&self) -> bool {
        self.flag & SPREADSHEET_COLUMN_FLAG_UNAVAILABLE == 0
    }
}

/// Table record (DNA SpreadsheetTable essentials).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetTable {
    pub id: TableIdGeometry,
    pub columns: Vec<SpreadsheetColumn>,
    pub flag: u32,
    pub last_used: u32,
    pub column_use_clock: u32,
}
impl SpreadsheetTable {
    pub fn manually_edited(&self) -> bool {
        self.flag & SPREADSHEET_TABLE_FLAG_MANUALLY_EDITED != 0
    }
}

/// Declared entry points of the table module.
pub const TABLE_FUNCTIONS: &[&str] = &[
    "spreadsheet_table_id_new_geometry", "spreadsheet_table_id_copy",
    "spreadsheet_table_id_free", "spreadsheet_table_id_blend_write",
    "spreadsheet_table_id_blend_read", "spreadsheet_table_id_remap_id",
    "spreadsheet_table_id_foreach_id", "spreadsheet_bundle_path_clear",
    "spreadsheet_bundle_path_init_from", "spreadsheet_table_id_match",
    "spreadsheet_table_new", "spreadsheet_table_copy", "spreadsheet_table_free",
    "spreadsheet_table_blend_write", "spreadsheet_table_blend_read",
    "spreadsheet_table_remap_id", "spreadsheet_table_foreach_id",
    "spreadsheet_table_find", "spreadsheet_table_add",
    "spreadsheet_table_remove_unused", "spreadsheet_table_remove_unused_columns",
    "spreadsheet_table_move_to_front",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags() {
        let col = SpreadsheetColumn {
            name: "a".into(), data_type: 3, flag: 0, width: 4.0,
            last_used: 0, display_name: None,
        };
        assert!(col.is_available());
        let mut table = SpreadsheetTable::default();
        assert!(!table.manually_edited());
        table.flag |= SPREADSHEET_TABLE_FLAG_MANUALLY_EDITED;
        assert!(table.manually_edited());
        assert_eq!(TABLE_FUNCTIONS.len(), 22);
    }
}
