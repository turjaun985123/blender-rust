//! Column value formatting, width fitting and layout-to-drawer conversion.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_layout.cc";
pub const ORIGINAL_LINES: u32 = 862;
pub const STATUS: &str = "written-partial: ui::Block button creation, icons/tooltips and font measurement replaced by text formatting and width estimation";

/// Cell padding: 0.15 * SPREADSHEET_WIDTH_UNIT.
pub fn cell_padding_x(width_unit: f32) -> f32 { 0.15 * width_unit }

/// Value kinds with their DNA spreadsheet value-type ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueType {
    Unknown = 0, Bool = 1, Int32 = 2, Float = 3, Float2 = 4, Float3 = 5,
    Instances = 6, String = 7, ByteColor = 8, Int8 = 9, Int32_2d = 10,
    Quaternion = 11, Float4x4 = 12, BundleItem = 13, Int64 = 14,
    Int32_3d = 15, Float4 = 16, Color = 17,
}

/// A cell value ready for formatting.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Bool(bool), Int(i64), Float(f32), Float2([f32; 2]), Float3([f32; 3]),
    Float4([f32; 4]), Text(String), ByteColor([u8; 4]),
    Matrix([[f32; 4]; 4]), Instances(usize), Unknown,
}

/// Format a float the way the spreadsheet does: 3 decimals, trailing
/// zeros kept for column alignment.
pub fn format_float(v: f32) -> String { format!("{v:.3}") }

/// Grouped integer formatting (thousands separators).
pub fn format_int_grouped(v: i64) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    format!("{sign}{out}")
}

/// Byte-size formatting for instance/reference sizes.
pub fn format_byte_size(bytes: i64) -> String {
    const UNITS: [&str; 4] = ["bytes", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value.abs() >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} bytes") } else { format!("{value:.1} {}", UNITS[unit]) }
}

/// 4x4 matrix as a 4-row grid of formatted floats.
pub fn format_matrix_to_grid(m: &[[f32; 4]; 4]) -> String {
    m.iter()
        .map(|row| row.iter().map(|v| format_float(*v)).collect::<Vec<_>>().join("  "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Main cell text for a value.
pub fn format_cell_value(value: &CellValue) -> String {
    match value {
        CellValue::Bool(true) => "True".into(),
        CellValue::Bool(false) => "False".into(),
        CellValue::Int(v) => format_int_grouped(*v),
        CellValue::Float(v) => format_float(*v),
        CellValue::Float2(v) => format!("{}  {}", format_float(v[0]), format_float(v[1])),
        CellValue::Float3(v) => format!(
            "{}  {}  {}", format_float(v[0]), format_float(v[1]), format_float(v[2])),
        CellValue::Float4(v) => v.iter().map(|x| format_float(*x))
            .collect::<Vec<_>>().join("  "),
        CellValue::Text(s) => s.clone(),
        CellValue::ByteColor(c) => format!("{}  {}  {}  {}", c[0], c[1], c[2], c[3]),
        CellValue::Matrix(m) => format_matrix_to_grid(m),
        CellValue::Instances(n) => format!("{n} (Geometry)"),
        CellValue::Unknown => "...".into(),
    }
}

/// Tooltip text (more precision / expanded forms).
pub fn format_cell_tooltip(value: &CellValue) -> String {
    match value {
        CellValue::Float(v) => format!("{v:.6}"),
        CellValue::ByteColor(c) => format!(
            "Byte Color (sRGB encoded):\n{}  {}  {}  {}", c[0], c[1], c[2], c[3]),
        CellValue::Matrix(m) => format_matrix_to_grid(m),
        other => format_cell_value(other),
    }
}

/// Whether the cell is right-aligned (numeric) or left-aligned (text/bool).
pub fn cell_right_aligned(value: &CellValue) -> bool {
    matches!(value, CellValue::Int(_) | CellValue::Float(_)
        | CellValue::Float2(_) | CellValue::Float3(_) | CellValue::Float4(_))
}

/// Checkbox icon name for boolean cells.
pub fn bool_icon(value: bool) -> &'static str {
    if value { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" }
}

/// Estimate the pixel width needed for a column: widest formatted cell or
/// header, using a per-character width, plus padding on both sides.
/// Sampling caps the scan like the original width estimation.
pub fn estimate_max_column_width(
    header: &str, values: &[CellValue], char_width_px: f32, width_unit: f32,
) -> i32 {
    const MAX_SAMPLES: usize = 1000;
    let mut max_chars = header.chars().count();
    for value in values.iter().take(MAX_SAMPLES) {
        let text = format_cell_value(value);
        for line in text.lines() {
            max_chars = max_chars.max(line.chars().count());
        }
    }
    let text_px = max_chars as f32 * char_width_px;
    (text_px + 2.0 * cell_padding_x(width_unit)).ceil() as i32
}

/// Fit a column width in width-units from its values.
pub fn fit_column_width_units(
    header: &str, values: &[CellValue], char_width_px: f32, width_unit: f32,
) -> f32 {
    let px = estimate_max_column_width(header, values, char_width_px, width_unit) as f32;
    (px / width_unit).max(1.0)
}

/// Drawer built from a layout (stand-in for SpreadsheetLayoutDrawer).
#[derive(Clone, Debug, Default)]
pub struct LayoutDrawer {
    pub header_texts: Vec<String>,
    pub column_widths: Vec<i32>,
    pub row_labels: Vec<String>,
    pub cell_texts: Vec<Vec<String>>,
    pub index_column_width: i32,
}
pub fn spreadsheet_drawer_from_layout(
    columns: &[(String, i32, Vec<CellValue>)],
    row_indices: &[usize],
    index_column_width: i32,
) -> LayoutDrawer {
    let header_texts = columns.iter().map(|c| c.0.clone()).collect();
    let column_widths = columns.iter().map(|c| c.1).collect();
    let row_labels = row_indices.iter().map(|i| i.to_string()).collect();
    let cell_texts = row_indices.iter().map(|row| {
        columns.iter().map(|c| {
            c.2.get(*row).map(format_cell_value).unwrap_or_default()
        }).collect()
    }).collect();
    LayoutDrawer {
        header_texts, column_widths, row_labels, cell_texts, index_column_width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formatting() {
        assert_eq!(format_float(1.5), "1.500");
        assert_eq!(format_int_grouped(1234567), "1,234,567");
        assert_eq!(format_int_grouped(-42), "-42");
        assert_eq!(format_cell_value(&CellValue::Bool(true)), "True");
        assert_eq!(format_cell_value(&CellValue::Float2([1.0, 2.0])), "1.000  2.000");
        assert_eq!(format_byte_size(2048), "2.0 KB");
    }
    #[test]
    fn matrix_grid_has_four_rows() {
        let m = [[1.0; 4]; 4];
        assert_eq!(format_matrix_to_grid(&m).lines().count(), 4);
    }
    #[test]
    fn width_estimation_and_drawer() {
        let values = vec![CellValue::Float(123.456), CellValue::Float(1.0)];
        let w = estimate_max_column_width("x", &values, 7.0, 20.0);
        assert!(w >= 7 * 7);
        let d = spreadsheet_drawer_from_layout(
            &[("v".into(), w, values)], &[1, 0], 100);
        assert_eq!(d.row_labels, vec!["1", "0"]);
        assert_eq!(d.cell_texts[0][0], "1.000");
    }
}
