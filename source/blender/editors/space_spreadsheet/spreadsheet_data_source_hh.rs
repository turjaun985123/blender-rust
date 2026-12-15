//! Spreadsheet data-source interface.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_data_source.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

/// Identifier of a spreadsheet column (attribute name or special id).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpreadsheetColumnId {
    pub name: String,
}
impl SpreadsheetColumnId {
    pub fn new(name: impl Into<String>) -> Self { Self { name: name.into() } }
    pub fn is_empty(&self) -> bool { self.name.is_empty() }
}

/// A typed column of cell values, as text-ready variants.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Bool(bool), Int(i64), Float(f32), Float2([f32; 2]), Float3([f32; 3]),
    Float4([f32; 4]), Text(String), ByteColor([u8; 4]), Unknown,
}
impl CellValue {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Bool(_) => "bool", Self::Int(_) => "int", Self::Float(_) => "float",
            Self::Float2(_) => "float2", Self::Float3(_) => "float3",
            Self::Float4(_) => "float4", Self::Text(_) => "string",
            Self::ByteColor(_) => "byte_color", Self::Unknown => "unknown",
        }
    }
}

/// Values for one column plus its display metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColumnValues {
    pub id: SpreadsheetColumnId,
    pub display_name: String,
    pub values: Vec<CellValue>,
}
impl ColumnValues {
    pub fn new(id: SpreadsheetColumnId, values: Vec<CellValue>) -> Self {
        let display_name = id.name.clone();
        Self { id, display_name, values }
    }
    pub fn len(&self) -> usize { self.values.len() }
    pub fn is_empty(&self) -> bool { self.values.is_empty() }
}

/// Interface implemented by every spreadsheet data source. Defaults match
/// the original: no default columns, no values, no selection filter, 0 rows.
pub trait DataSource {
    fn foreach_default_column_ids(&self, _f: &mut dyn FnMut(&SpreadsheetColumnId, bool)) {}
    fn get_column_values(&self, _id: &SpreadsheetColumnId) -> Option<ColumnValues> { None }
    fn has_selection_filter(&self) -> bool { false }
    fn tot_rows(&self) -> i32 { 0 }
    /// Convenience: collect default column ids with their extra flag.
    fn default_column_ids(&self) -> Vec<(SpreadsheetColumnId, bool)> {
        let mut out = Vec::new();
        self.foreach_default_column_ids(&mut |id, extra| out.push((id.clone(), extra)));
        out
    }
}

/// Trivial empty source (the base-class behaviour).
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyDataSource;
impl DataSource for EmptyDataSource {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_empty() {
        let s = EmptyDataSource;
        assert_eq!(s.tot_rows(), 0);
        assert!(!s.has_selection_filter());
        assert!(s.default_column_ids().is_empty());
        assert!(s.get_column_values(&SpreadsheetColumnId::new("position")).is_none());
    }
    #[test]
    fn cell_type_names() {
        assert_eq!(CellValue::Float3([0.0; 3]).type_name(), "float3");
        assert_eq!(CellValue::Text("x".into()).type_name(), "string");
    }
}
