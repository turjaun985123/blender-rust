//! Spreadsheet editor space accessors: the ID currently shown and
//! its active table, resolved through the space's data-source state.
//! ID/table storage is a stand-in registry; resolution is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_spreadsheet.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: geometry-component table storage is a stand-in registry";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpreadsheetDataSource {
    Object, GeometryNode, Modifier, ViewerNode,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetTable {
    pub name: String,
    pub row_count: usize,
    pub column_names: Vec<String>,
}
impl SpreadsheetTable {
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.column_names.iter().position(|c| c == name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpaceSpreadsheet {
    pub data_source: Option<SpreadsheetDataSource>,
    /// ID pinned by the user ("pin" toggle); wins over context ID.
    pub pinned_id: Option<u64>,
    /// ID from the active object / node context.
    pub context_id: Option<u64>,
    pub tables: Vec<SpreadsheetTable>,
    pub active_table_index: usize,
}

pub fn get_current_id(space: &SpaceSpreadsheet) -> Option<u64> {
    space.pinned_id.or(space.context_id)
}

pub fn get_active_table(space: &SpaceSpreadsheet) -> Option<&SpreadsheetTable> {
    if get_current_id(space).is_none() { return None; }
    space.tables.get(space.active_table_index)
        .or_else(|| space.tables.first())
}

pub fn get_active_table_mut(space: &mut SpaceSpreadsheet) -> Option<&mut SpreadsheetTable> {
    if get_current_id(space).is_none() { return None; }
    if space.active_table_index >= space.tables.len() {
        space.active_table_index = 0;
    }
    space.tables.get_mut(space.active_table_index)
}

pub fn set_active_table_by_name(space: &mut SpaceSpreadsheet, name: &str) -> bool {
    match space.tables.iter().position(|t| t.name == name) {
        Some(idx) => { space.active_table_index = idx; true }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_id_wins_and_table_fallback() {
        let mut space = SpaceSpreadsheet {
            data_source: Some(SpreadsheetDataSource::Object),
            pinned_id: Some(5), context_id: Some(9),
            tables: vec![SpreadsheetTable { name: "Points".into(), row_count: 3,
                column_names: vec!["position".into()] }],
            active_table_index: 7,
        };
        assert_eq!(get_current_id(&space), Some(5));
        assert_eq!(get_active_table(&space).map(|t| t.name.as_str()), Some("Points"));
        assert!(get_active_table_mut(&mut space).is_some());
        assert_eq!(space.active_table_index, 0);
        space.pinned_id = None;
        space.context_id = None;
        assert!(get_active_table(&space).is_none());
    }
}
