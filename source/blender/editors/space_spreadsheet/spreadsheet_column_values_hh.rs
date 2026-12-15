//! A named, typed column of values shown in the spreadsheet.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_column_values.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: generic virtual-array storage and font-measured width fitting replaced by owned formatted cells and character-width estimate";
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ColumnValueDisplayHint { #[default] None, Bytes }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnType { Unknown, Bool, Int8, Int32, Int64, Int32_2d, Int32_3d, Float, Float2, Float3, Float4, Color, String, Instances, ByteColor, Quaternion, Float4x4, BundleItem }
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnValues { name: String, description: String, cells: Vec<String>, column_type: ColumnType, display_hint: ColumnValueDisplayHint }
impl ColumnValues {
    pub fn new(name: impl Into<String>, cells: Vec<String>, column_type: ColumnType) -> Self {
        assert!(!cells.is_empty(), "column array must not be empty");
        Self { name: name.into(), description: String::new(), cells, column_type, display_hint: ColumnValueDisplayHint::None }
    }
    pub fn with_description(mut self, d: impl Into<String>) -> Self { self.description = d.into(); self }
    pub fn with_hint(mut self, h: ColumnValueDisplayHint) -> Self { self.display_hint = h; self }
    pub fn name(&self) -> &str { &self.name }
    pub fn description(&self) -> &str { &self.description }
    pub fn size(&self) -> usize { self.cells.len() }
    pub fn data(&self) -> &[String] { &self.cells }
    pub fn column_type(&self) -> ColumnType { self.column_type }
    pub fn display_hint(&self) -> ColumnValueDisplayHint { self.display_hint }
    fn sampled_max_chars(&self, max_sample_size: Option<i64>) -> usize {
        let n = match max_sample_size { Some(m) if m > 0 => (m as usize).min(self.cells.len()), _ => self.cells.len() };
        let step = if n == 0 { 1 } else { (self.cells.len() / n).max(1) };
        self.cells.iter().step_by(step).take(n.max(1)).map(|c| c.chars().count()).max().unwrap_or(0)
    }
    pub fn fit_column_values_width_px(&self, max_sample_size: Option<i64>) -> f32 {
        let w = self.sampled_max_chars(max_sample_size) as f32 * 7.0 + 12.0;
        if max_sample_size.is_some() { w.max(40.0) } else { w }
    }
    pub fn fit_column_width_px(&self, max_sample_size: Option<i64>) -> f32 {
        self.fit_column_values_width_px(max_sample_size).max(self.name.chars().count() as f32 * 7.0 + 12.0)
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn width() { let c = ColumnValues::new("very_long_name", vec!["1".into()], ColumnType::Int32); assert!(c.fit_column_width_px(None) > c.fit_column_values_width_px(None)); } }
