//! Row filter declarations and DNA enums.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_row_filter.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Filter operation (DNA eSpreadsheetFilterOperation).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FilterOperation { #[default] Equal = 0, Greater = 1, Less = 2 }
impl FilterOperation {
    pub fn from_u8(v: u8) -> Self {
        match v { 1 => Self::Greater, 2 => Self::Less, _ => Self::Equal }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Equal => "Equal", Self::Greater => "Greater Than",
            Self::Less => "Less Than",
        }
    }
}

/// Space filter flags (DNA eSpaceSpreadsheet_FilterFlag).
pub const SPREADSHEET_FILTER_SELECTED_ONLY: u8 = 1 << 0;
pub const SPREADSHEET_FILTER_ENABLE: u8 = 1 << 1;

/// Row filter flags (DNA eSpaceSpreadsheet_RowFilterFlag).
pub const SPREADSHEET_ROW_FILTER_UI_EXPAND: u8 = 1 << 0;
pub const SPREADSHEET_ROW_FILTER_BOOL_VALUE: u8 = 1 << 1;
pub const SPREADSHEET_ROW_FILTER_ENABLED: u8 = 1 << 2;

/// Row filter record mirroring the DNA struct fields.
#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetRowFilter {
    pub column_name: String, // DNA: char[64]
    pub operation: FilterOperation,
    pub flag: u8,
    pub value_int: i32,
    pub value_int2: [i32; 2],
    pub value_int3: [i32; 3],
    pub value_string: Option<String>,
    pub value_float: f32,
    pub threshold: f32,
    pub value_float2: [f32; 2],
    pub value_float3: [f32; 3],
    pub value_float4: [f32; 4],
    pub value_color: [f32; 4],
}
impl Default for SpreadsheetRowFilter {
    fn default() -> Self {
        Self {
            column_name: String::new(), operation: FilterOperation::Equal,
            flag: SPREADSHEET_ROW_FILTER_ENABLED | SPREADSHEET_ROW_FILTER_UI_EXPAND,
            value_int: 0, value_int2: [0; 2], value_int3: [0; 3],
            value_string: None, value_float: 0.0, threshold: 0.001,
            value_float2: [0.0; 2], value_float3: [0.0; 3],
            value_float4: [0.0; 4], value_color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}
impl SpreadsheetRowFilter {
    pub fn enabled(&self) -> bool { self.flag & SPREADSHEET_ROW_FILTER_ENABLED != 0 }
    pub fn bool_value(&self) -> bool { self.flag & SPREADSHEET_ROW_FILTER_BOOL_VALUE != 0 }
    pub fn ui_expand(&self) -> bool { self.flag & SPREADSHEET_ROW_FILTER_UI_EXPAND != 0 }
    pub fn set_column_name(&mut self, name: &str) {
        // DNA buffer is 64 bytes including the terminator.
        let mut truncated = String::new();
        for ch in name.chars() {
            if truncated.len() + ch.len_utf8() > 63 { break; }
            truncated.push(ch);
        }
        self.column_name = truncated;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_enabled_and_expanded() {
        let f = SpreadsheetRowFilter::default();
        assert!(f.enabled() && f.ui_expand() && !f.bool_value());
        assert_eq!(FilterOperation::from_u8(2), FilterOperation::Less);
    }
    #[test]
    fn column_name_truncates_to_63_bytes() {
        let mut f = SpreadsheetRowFilter::default();
        f.set_column_name(&"x".repeat(100));
        assert_eq!(f.column_name.len(), 63);
    }
}
