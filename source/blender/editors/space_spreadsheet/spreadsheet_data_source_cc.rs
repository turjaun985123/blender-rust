//! Spreadsheet data-source base type; original unit anchors its destructor.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_data_source.cc";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableId { pub kind: String, pub name: String }
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDescriptor { pub name: String, pub type_name: String, pub description: String }
pub trait DataSource {
    fn table_ids(&self) -> Vec<TableId> { Vec::new() }
    fn columns(&self, _table: &TableId) -> Vec<ColumnDescriptor> { Vec::new() }
    fn row_count(&self, _table: &TableId) -> usize { 0 }
    fn is_available(&self) -> bool { true }
}
#[derive(Debug, Default)] pub struct EmptyDataSource;
impl DataSource for EmptyDataSource { fn is_available(&self) -> bool { false } }
pub fn data_source_destroy<T: DataSource>(source: T) { drop(source); }
#[cfg(test)]
mod tests { use super::*; #[test] fn empty() { let s = EmptyDataSource; assert!(!s.is_available()); data_source_destroy(s); } }
