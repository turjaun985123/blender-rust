//! Row filtering: per-type comparison, selection filter, filter lifecycle.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_row_filter.cc";
pub const ORIGINAL_LINES: u32 = 516;
pub const STATUS: &str = "written-partial: IndexMask/allocator and geometry selection source replaced by Vec<usize> masks over stand-in columns";

use std::collections::BTreeMap;

pub const SPREADSHEET_FILTER_SELECTED_ONLY: u8 = 1 << 0;
pub const SPREADSHEET_FILTER_ENABLE: u8 = 1 << 1;
pub const ROW_FILTER_UI_EXPAND: u8 = 1 << 0;
pub const ROW_FILTER_BOOL_VALUE: u8 = 1 << 1;
pub const ROW_FILTER_ENABLED: u8 = 1 << 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FilterOperation { #[default] Equal = 0, Greater = 1, Less = 2 }

/// Typed column data the filter can compare against.
#[derive(Clone, Debug, PartialEq)]
pub enum ColumnData {
    Bool(Vec<bool>), Int8(Vec<i8>), Int(Vec<i32>), Int64(Vec<i64>),
    Int2(Vec<[i32; 2]>), Int3(Vec<[i32; 3]>), Short2(Vec<[i16; 2]>),
    Float(Vec<f32>), Float2(Vec<[f32; 2]>), Float3(Vec<[f32; 3]>),
    Float4(Vec<[f32; 4]>), Color(Vec<[f32; 4]>), ByteColor(Vec<[u8; 4]>),
    Text(Vec<String>), Quaternion(Vec<[f32; 4]>),
}
impl ColumnData {
    pub fn len(&self) -> usize {
        match self {
            Self::Bool(v) => v.len(), Self::Int8(v) => v.len(),
            Self::Int(v) => v.len(), Self::Int64(v) => v.len(),
            Self::Int2(v) => v.len(), Self::Int3(v) => v.len(),
            Self::Short2(v) => v.len(), Self::Float(v) => v.len(),
            Self::Float2(v) => v.len(), Self::Float3(v) => v.len(),
            Self::Float4(v) => v.len(), Self::Color(v) => v.len(),
            Self::ByteColor(v) => v.len(), Self::Text(v) => v.len(),
            Self::Quaternion(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

/// Row filter record (DNA fields).
#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetRowFilter {
    pub column_name: String,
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
            flag: ROW_FILTER_ENABLED | ROW_FILTER_UI_EXPAND,
            value_int: 0, value_int2: [0; 2], value_int3: [0; 3],
            value_string: None, value_float: 0.0, threshold: 0.001,
            value_float2: [0.0; 2], value_float3: [0.0; 3],
            value_float4: [0.0; 4], value_color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}
pub fn spreadsheet_row_filter_new() -> SpreadsheetRowFilter {
    SpreadsheetRowFilter::default()
}
pub fn spreadsheet_row_filter_copy(src: &SpreadsheetRowFilter) -> SpreadsheetRowFilter {
    src.clone()
}
/// Freeing is a no-op for the owned Rust value; kept for API parity.
pub fn spreadsheet_row_filter_free(_filter: SpreadsheetRowFilter) {}

fn cmp_ord<T: PartialOrd>(cell: T, value: T, op: FilterOperation) -> bool {
    match op {
        FilterOperation::Equal => cell == value,
        FilterOperation::Greater => cell > value,
        FilterOperation::Less => cell < value,
    }
}
fn all_cmp<const N: usize>(
    cell: [f32; N], value: [f32; N], op: FilterOperation, threshold: f32,
) -> bool {
    match op {
        FilterOperation::Equal => {
            let dist_sq: f32 = (0..N).map(|i| (cell[i] - value[i]).powi(2)).sum();
            dist_sq <= threshold * threshold
        }
        FilterOperation::Greater => (0..N).all(|i| cell[i] > value[i]),
        FilterOperation::Less => (0..N).all(|i| cell[i] < value[i]),
    }
}
fn all_cmp_int<const N: usize>(cell: [i32; N], value: [i32; N], op: FilterOperation) -> bool {
    match op {
        FilterOperation::Equal => cell == value,
        FilterOperation::Greater => (0..N).all(|i| cell[i] > value[i]),
        FilterOperation::Less => (0..N).all(|i| cell[i] < value[i]),
    }
}

/// Keep mask entries whose cell passes the predicate.
pub fn apply_filter_operation<T, F: Fn(&T) -> bool>(
    data: &[T], mask: &[usize], check: F,
) -> Vec<usize> {
    mask.iter().copied()
        .filter(|i| data.get(*i).map(|c| check(c)).unwrap_or(false))
        .collect()
}

/// Apply one row filter to the previous mask. Unknown/missing columns
/// leave the mask unchanged (the original only calls this for visible
/// columns; equality for floats/vectors uses the threshold distance).
pub fn apply_row_filter(
    filter: &SpreadsheetRowFilter,
    columns: &BTreeMap<String, ColumnData>,
    prev_mask: &[usize],
) -> Vec<usize> {
    let Some(column) = columns.get(&filter.column_name) else {
        return prev_mask.to_vec();
    };
    let op = filter.operation;
    match column {
        ColumnData::Float(data) => apply_filter_operation(data, prev_mask, |cell| {
            match op {
                FilterOperation::Equal =>
                    (cell - filter.value_float).abs() < filter.threshold,
                FilterOperation::Greater => *cell > filter.value_float,
                FilterOperation::Less => *cell < filter.value_float,
            }
        }),
        ColumnData::Bool(data) => {
            let value = filter.flag & ROW_FILTER_BOOL_VALUE != 0;
            apply_filter_operation(data, prev_mask, |cell| *cell == value)
        }
        ColumnData::Int8(data) => apply_filter_operation(data, prev_mask,
            |cell| cmp_ord(*cell as i32, filter.value_int, op)),
        ColumnData::Int(data) => apply_filter_operation(data, prev_mask,
            |cell| cmp_ord(*cell, filter.value_int, op)),
        ColumnData::Int64(data) => apply_filter_operation(data, prev_mask,
            |cell| cmp_ord(*cell, filter.value_int as i64, op)),
        ColumnData::Int2(data) => apply_filter_operation(data, prev_mask,
            |cell| all_cmp_int(*cell, filter.value_int2, op)),
        ColumnData::Int3(data) => apply_filter_operation(data, prev_mask,
            |cell| all_cmp_int(*cell, filter.value_int3, op)),
        ColumnData::Short2(data) => apply_filter_operation(data, prev_mask, |cell| {
            all_cmp_int([cell[0] as i32, cell[1] as i32], filter.value_int2, op)
        }),
        ColumnData::Float2(data) => apply_filter_operation(data, prev_mask,
            |cell| all_cmp(*cell, filter.value_float2, op, filter.threshold)),
        ColumnData::Float3(data) => apply_filter_operation(data, prev_mask,
            |cell| all_cmp(*cell, filter.value_float3, op, filter.threshold)),
        ColumnData::Float4(data) | ColumnData::Quaternion(data) =>
            apply_filter_operation(data, prev_mask,
                |cell| all_cmp(*cell, filter.value_float4, op, filter.threshold)),
        ColumnData::Color(data) => apply_filter_operation(data, prev_mask,
            |cell| all_cmp(*cell, filter.value_color, op, filter.threshold)),
        ColumnData::ByteColor(data) => apply_filter_operation(data, prev_mask, |cell| {
            let value = [
                (filter.value_color[0] * 255.0) as i32,
                (filter.value_color[1] * 255.0) as i32,
                (filter.value_color[2] * 255.0) as i32,
                (filter.value_color[3] * 255.0) as i32,
            ];
            all_cmp_int(
                [cell[0] as i32, cell[1] as i32, cell[2] as i32, cell[3] as i32],
                value, op)
        }),
        ColumnData::Text(data) => {
            let value = filter.value_string.clone().unwrap_or_default();
            apply_filter_operation(data, prev_mask, |cell| match op {
                FilterOperation::Equal => cell.contains(&value),
                FilterOperation::Greater => cell.as_str() > value.as_str(),
                FilterOperation::Less => cell.as_str() < value.as_str(),
            })
        }
    }
}

pub fn use_row_filters(filter_flag: u8) -> bool {
    filter_flag & SPREADSHEET_FILTER_ENABLE != 0
}
pub fn use_selection_filter(filter_flag: u8, has_selection_filter: bool) -> bool {
    filter_flag & SPREADSHEET_FILTER_SELECTED_ONLY != 0 && has_selection_filter
}

/// Full row filtering: start from all rows (or the selection mask), then
/// apply each enabled filter whose column is visible, in order.
pub fn spreadsheet_filter_rows(
    filter_flag: u8,
    filters: &[SpreadsheetRowFilter],
    columns: &BTreeMap<String, ColumnData>,
    tot_rows: usize,
    selection_mask: Option<Vec<usize>>,
) -> Vec<usize> {
    let mut mask: Vec<usize> = match selection_mask {
        Some(sel) if use_selection_filter(filter_flag, true) => sel,
        _ => (0..tot_rows).collect(),
    };
    if !use_row_filters(filter_flag) {
        return mask;
    }
    for filter in filters {
        if filter.flag & ROW_FILTER_ENABLED == 0 { continue; }
        if !columns.contains_key(&filter.column_name) { continue; }
        mask = apply_row_filter(filter, columns, &mask);
        if mask.is_empty() { break; }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;
    fn columns() -> BTreeMap<String, ColumnData> {
        let mut m = BTreeMap::new();
        m.insert("v".to_string(), ColumnData::Float(vec![0.5, 1.5, 2.5]));
        m.insert("n".to_string(), ColumnData::Int(vec![1, 2, 3]));
        m.insert("s".to_string(), ColumnData::Text(
            vec!["apple".into(), "banana".into(), "cherry".into()]));
        m
    }
    #[test]
    fn float_greater_and_equal_threshold() {
        let cols = columns();
        let mut f = spreadsheet_row_filter_new();
        f.column_name = "v".into();
        f.operation = FilterOperation::Greater;
        f.value_float = 1.0;
        assert_eq!(apply_row_filter(&f, &cols, &[0, 1, 2]), vec![1, 2]);
        f.operation = FilterOperation::Equal;
        f.value_float = 1.5;
        f.threshold = 0.01;
        assert_eq!(apply_row_filter(&f, &cols, &[0, 1, 2]), vec![1]);
    }
    #[test]
    fn combined_filters_and_flags() {
        let cols = columns();
        let mut f1 = spreadsheet_row_filter_new();
        f1.column_name = "n".into();
        f1.operation = FilterOperation::Greater;
        f1.value_int = 1;
        let mut f2 = spreadsheet_row_filter_new();
        f2.column_name = "s".into();
        f2.value_string = Some("an".into());
        let rows = spreadsheet_filter_rows(
            SPREADSHEET_FILTER_ENABLE, &[f1.clone(), f2], &cols, 3, None);
        assert_eq!(rows, vec![1]);
        // Disabled master flag: no filtering.
        assert_eq!(spreadsheet_filter_rows(0, &[f1], &cols, 3, None), vec![0, 1, 2]);
    }
    #[test]
    fn selection_only() {
        let cols = columns();
        let rows = spreadsheet_filter_rows(
            SPREADSHEET_FILTER_SELECTED_ONLY, &[], &cols, 3, Some(vec![0, 2]));
        assert_eq!(rows, vec![0, 2]);
    }
}
