//! Spreadsheet column type mapping, lifecycle and blend serialization.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_column.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written-partial: blend file IO represented as in-memory records, not the DNA blend writer/reader";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CppType { Bool, Int8, Int32, Int64, Int16x2, Int32x2, Int32x3, Float, Float2, Float3, Float4, Color4f, String, MString, InstanceReference, Color4b, Quaternion, Float4x4, BundleItem, Other }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SpreadsheetColumnValueType { Unknown=0, Bool, Int8, Int32, Int64, Int32_2d, Int32_3d, Float, Float2, Float3, Float4, Color, String, Instances, ByteColor, Quaternion, Float4x4, BundleItem }
pub fn cpp_type_to_column_type(t: CppType) -> SpreadsheetColumnValueType {
    use CppType as C; use SpreadsheetColumnValueType as S;
    match t { C::Bool=>S::Bool, C::Int8=>S::Int8, C::Int32=>S::Int32, C::Int64=>S::Int64,
        C::Int16x2|C::Int32x2=>S::Int32_2d, C::Int32x3=>S::Int32_3d, C::Float=>S::Float,
        C::Float2=>S::Float2, C::Float3=>S::Float3, C::Float4=>S::Float4, C::Color4f=>S::Color,
        C::String|C::MString=>S::String, C::InstanceReference=>S::Instances, C::Color4b=>S::ByteColor,
        C::Quaternion=>S::Quaternion, C::Float4x4=>S::Float4x4, C::BundleItem=>S::BundleItem, C::Other=>S::Unknown }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpreadsheetColumnId { pub name: Option<String> }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpreadsheetColumnRuntime { pub left_x: i32, pub right_x: i32 }
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadsheetColumn { pub id: SpreadsheetColumnId, pub display_name: Option<String>, pub data_type: SpreadsheetColumnValueType, pub flag: i32, pub width: f32, pub runtime: SpreadsheetColumnRuntime }
pub fn spreadsheet_column_id_new() -> SpreadsheetColumnId { SpreadsheetColumnId::default() }
pub fn spreadsheet_column_id_copy(src: &SpreadsheetColumnId) -> SpreadsheetColumnId { src.clone() }
pub fn spreadsheet_column_id_free(id: SpreadsheetColumnId) { drop(id); }
#[derive(Debug, Clone, PartialEq)]
pub struct BlendRecord { pub fields: Vec<(String, String)> }
pub fn spreadsheet_column_id_blend_write(id: &SpreadsheetColumnId) -> BlendRecord {
    BlendRecord { fields: vec![("name".into(), id.name.clone().unwrap_or_default())] }
}
pub fn spreadsheet_column_id_blend_read(rec: &BlendRecord, id: &mut SpreadsheetColumnId) {
    id.name = rec.fields.iter().find(|(k,_)| k=="name").map(|(_,v)| v.clone()).filter(|v| !v.is_empty());
}
pub fn spreadsheet_column_new(id: SpreadsheetColumnId) -> SpreadsheetColumn {
    SpreadsheetColumn { id, display_name: None, data_type: SpreadsheetColumnValueType::Unknown, flag: 0, width: 0.0, runtime: SpreadsheetColumnRuntime::default() }
}
pub fn spreadsheet_column_assign_runtime_data(col: &mut SpreadsheetColumn, data_type: SpreadsheetColumnValueType, display_name: &str) {
    col.data_type = data_type; col.display_name = Some(display_name.to_owned());
}
pub fn spreadsheet_column_copy(src: &SpreadsheetColumn) -> SpreadsheetColumn {
    let mut c = spreadsheet_column_new(spreadsheet_column_id_copy(&src.id));
    c.display_name = src.display_name.clone(); c.data_type = src.data_type; c.flag = src.flag; c.width = src.width; c
}
pub fn spreadsheet_column_free(col: SpreadsheetColumn) { drop(col); }
pub fn spreadsheet_column_blend_write(col: &SpreadsheetColumn) -> BlendRecord {
    let mut r = spreadsheet_column_id_blend_write(&col.id);
    r.fields.push(("display_name".into(), col.display_name.clone().unwrap_or_default()));
    r.fields.push(("data_type".into(), format!("{}", col.data_type as i32)));
    r.fields.push(("flag".into(), col.flag.to_string()));
    r.fields.push(("width".into(), col.width.to_string())); r
}
pub fn spreadsheet_column_blend_read(rec: &BlendRecord, col: &mut SpreadsheetColumn) {
    spreadsheet_column_id_blend_read(rec, &mut col.id);
    for (k, v) in &rec.fields { match k.as_str() {
        "display_name" => col.display_name = if v.is_empty() { None } else { Some(v.clone()) },
        "flag" => col.flag = v.parse().unwrap_or(0),
        "width" => col.width = v.parse().unwrap_or(0.0),
        _ => {}
    } }
    col.runtime = SpreadsheetColumnRuntime::default();
}
#[cfg(test)]
mod tests { use super::*; #[test] fn map_and_roundtrip() {
    assert_eq!(cpp_type_to_column_type(CppType::Float3), SpreadsheetColumnValueType::Float3);
    assert_eq!(cpp_type_to_column_type(CppType::Other), SpreadsheetColumnValueType::Unknown);
    let mut c = spreadsheet_column_new(SpreadsheetColumnId{name:Some("pos".into())});
    spreadsheet_column_assign_runtime_data(&mut c, SpreadsheetColumnValueType::Float3, "Position"); c.width = 80.0;
    let rec = spreadsheet_column_blend_write(&c);
    let mut d = spreadsheet_column_new(spreadsheet_column_id_new());
    spreadsheet_column_blend_read(&rec, &mut d);
    assert_eq!(d.id.name.as_deref(), Some("pos")); assert_eq!(d.width, 80.0);
} }
