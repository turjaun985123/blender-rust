//! Spreadsheet column identity, runtime geometry and lifecycle declarations.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_column.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SpreadsheetColumnId { pub name: String }
impl SpreadsheetColumnId {
    pub fn new(name: impl Into<String>) -> Self { Self { name: name.into() } }
    pub fn hash64(&self) -> u64 { let mut h = DefaultHasher::new(); self.name.hash(&mut h); h.finish() }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpreadsheetColumnRuntime { pub left_x: i32, pub right_x: i32 }
impl SpreadsheetColumnRuntime {
    pub fn width(&self) -> i32 { (self.right_x - self.left_x).max(0) }
    pub fn contains_x(&self, x: i32) -> bool { x >= self.left_x && x < self.right_x }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SpreadsheetColumnValueType { Unknown = 0, Bool, Int8, Int32, Int64, Int32_2d, Int32_3d, Float, Float2, Float3, Float4, Color, String, Instances, ByteColor, Quaternion, Float4x4, BundleItem }
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadsheetColumn { pub id: SpreadsheetColumnId, pub display_name: Option<String>, pub data_type: SpreadsheetColumnValueType, pub flag: i32, pub width: f32, pub runtime: SpreadsheetColumnRuntime }
impl SpreadsheetColumn {
    pub fn new(id: SpreadsheetColumnId) -> Self { Self { id, display_name: None, data_type: SpreadsheetColumnValueType::Unknown, flag: 0, width: 0.0, runtime: SpreadsheetColumnRuntime::default() } }
    pub fn assign_runtime_data(&mut self, data_type: SpreadsheetColumnValueType, display_name: &str) { self.data_type = data_type; self.display_name = Some(display_name.to_owned()); }
}
pub fn spreadsheet_column_id_new() -> SpreadsheetColumnId { SpreadsheetColumnId::default() }
pub fn spreadsheet_column_id_copy(src: &SpreadsheetColumnId) -> SpreadsheetColumnId { src.clone() }
pub fn spreadsheet_column_new(id: SpreadsheetColumnId) -> SpreadsheetColumn { SpreadsheetColumn::new(id) }
pub fn spreadsheet_column_copy(src: &SpreadsheetColumn) -> SpreadsheetColumn { src.clone() }
#[cfg(test)]
mod tests { use super::*; #[test] fn identity() { let a = SpreadsheetColumnId::new("pos"); assert_eq!(a.hash64(), SpreadsheetColumnId::new("pos").hash64()); assert_eq!(SpreadsheetColumnRuntime{left_x:10,right_x:40}.width(),30); } }
