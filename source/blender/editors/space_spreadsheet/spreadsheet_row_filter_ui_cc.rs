//! Row filter UI: header/value strings, layout rows, reorder and expand flags.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_row_filter_ui.cc";
pub const ORIGINAL_LINES: u32 = 409;
pub const STATUS: &str = "written-partial: ui layout/RNA property widgets replaced by a described row model; panel table verified against original";

pub const ROW_FILTER_UI_EXPAND: u8 = 1 << 0;
pub const ROW_FILTER_BOOL_VALUE: u8 = 1 << 1;
pub const ROW_FILTER_ENABLED: u8 = 1 << 2;
pub const FILTER_ENABLE: u8 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FilterOperation { #[default] Equal = 0, Greater = 1, Less = 2 }

/// Column value types (DNA spreadsheet value-type ids).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueType {
    Unknown = 0, Bool = 1, Int32 = 2, Float = 3, Float2 = 4, Float3 = 5,
    Instances = 6, String = 7, ByteColor = 8, Int8 = 9, Int32_2d = 10,
    Quaternion = 11, Float4x4 = 12, BundleItem = 13, Int64 = 14,
    Int32_3d = 15, Float4 = 16, Color = 17,
}

/// Filter record (DNA fields used by the UI).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowFilter {
    pub column_name: String,
    pub operation: FilterOperation,
    pub flag: u8,
    pub value_int: i32,
    pub value_string: Option<String>,
    pub value_float: f32,
    pub threshold: f32,
    pub value_float2: [f32; 2],
    pub value_float3: [f32; 3],
    pub value_float4: [f32; 4],
    pub value_color: [f32; 4],
    pub value_int2: [i32; 2],
    pub value_int3: [i32; 3],
}

/// Panel instance id: index-based, like the original custom-data id.
pub fn filter_panel_id_fn(index: usize) -> String { format!("filter_{index}") }

pub fn operation_string(op: FilterOperation) -> &'static str {
    match op {
        FilterOperation::Equal => "=",
        FilterOperation::Greater => ">",
        FilterOperation::Less => "<",
    }
}

/// Human-readable filter value for the panel header, by column type.
pub fn value_string(filter: &RowFilter, value_type: ValueType) -> String {
    match value_type {
        ValueType::Bool => {
            if filter.flag & ROW_FILTER_BOOL_VALUE != 0 { "True" } else { "False" }
                .to_string()
        }
        ValueType::Int8 | ValueType::Int32 | ValueType::Int64 =>
            filter.value_int.to_string(),
        ValueType::Int32_2d =>
            format!("({}, {})", filter.value_int2[0], filter.value_int2[1]),
        ValueType::Int32_3d => format!(
            "({}, {}, {})",
            filter.value_int3[0], filter.value_int3[1], filter.value_int3[2]),
        ValueType::Float => format!("{:.3}", filter.value_float),
        ValueType::Float2 =>
            format!("({:.3}, {:.3})", filter.value_float2[0], filter.value_float2[1]),
        ValueType::Float3 => format!(
            "({:.3}, {:.3}, {:.3})",
            filter.value_float3[0], filter.value_float3[1], filter.value_float3[2]),
        ValueType::Float4 | ValueType::Quaternion => format!(
            "({:.3}, {:.3}, {:.3}, {:.3})",
            filter.value_float4[0], filter.value_float4[1],
            filter.value_float4[2], filter.value_float4[3]),
        ValueType::Color | ValueType::ByteColor => format!(
            "({:.3}, {:.3}, {:.3}, {:.3})",
            filter.value_color[0], filter.value_color[1],
            filter.value_color[2], filter.value_color[3]),
        ValueType::String => filter.value_string.clone().unwrap_or_default(),
        _ => "Unsupported column type".to_string(),
    }
}

/// Header text: "column op value", or just "Filter" without a column.
pub fn filter_header_text(filter: &RowFilter, value_type: Option<ValueType>) -> String {
    if filter.column_name.is_empty() {
        return "Filter".to_string();
    }
    match value_type {
        Some(t) => format!(
            "{} {} {}", filter.column_name,
            operation_string(filter.operation), value_string(filter, t)),
        None => filter.column_name.clone(),
    }
}

/// RNA property name edited for a given column type in the panel body.
pub fn value_property_name(value_type: ValueType) -> Option<&'static str> {
    Some(match value_type {
        ValueType::Bool => "value_boolean",
        ValueType::Int8 => "value_int8",
        ValueType::Int32 | ValueType::Int64 => "value_int",
        ValueType::Int32_2d => "value_int2",
        ValueType::Int32_3d => "value_int3",
        ValueType::Float => "value_float",
        ValueType::Float2 => "value_float2",
        ValueType::Float3 => "value_float3",
        ValueType::Float4 | ValueType::Quaternion => "value_float4",
        ValueType::Color | ValueType::ByteColor => "value_color",
        ValueType::String => "value_string",
        _ => return None,
    })
}

/// Whether the threshold property is shown (equality on float-ish types).
pub fn shows_threshold(filter: &RowFilter, value_type: ValueType) -> bool {
    filter.operation == FilterOperation::Equal
        && matches!(value_type,
            ValueType::Float | ValueType::Float2 | ValueType::Float3
            | ValueType::Float4 | ValueType::Color | ValueType::Quaternion)
}

/// Look up the visible column type for a filter by name.
pub fn lookup_visible_column_for_filter(
    filter: &RowFilter, visible: &[(String, ValueType)],
) -> Option<ValueType> {
    visible.iter().find(|(n, _)| n == &filter.column_name).map(|(_, t)| *t)
}

/// One described UI row of the filters layout.
#[derive(Clone, Debug, PartialEq)]
pub enum FilterUiRow {
    EnableToggle { enabled: bool },
    AddButton { operator: &'static str },
    FilterHeader { index: usize, text: String, enabled: bool, expanded: bool },
    RemoveButton { index: usize, operator: &'static str },
    ColumnField { index: usize },
    OperationField { index: usize },
    ValueField { index: usize, property: &'static str },
    ThresholdField { index: usize },
    ErrorIcon { index: usize },
}

/// Build the filters panel layout description.
pub fn spreadsheet_row_filters_layout(
    filter_flag: u8,
    filters: &[RowFilter],
    visible: &[(String, ValueType)],
) -> Vec<FilterUiRow> {
    let mut rows = vec![
        FilterUiRow::EnableToggle { enabled: filter_flag & FILTER_ENABLE != 0 },
        FilterUiRow::AddButton { operator: "SPREADSHEET_OT_add_row_filter_rule" },
    ];
    for (index, filter) in filters.iter().enumerate() {
        let value_type = lookup_visible_column_for_filter(filter, visible);
        rows.push(FilterUiRow::FilterHeader {
            index,
            text: filter_header_text(filter, value_type),
            enabled: filter.flag & ROW_FILTER_ENABLED != 0,
            expanded: get_filter_expand_flag(filter),
        });
        rows.push(FilterUiRow::RemoveButton {
            index, operator: "SPREADSHEET_OT_remove_row_filter_rule",
        });
        if !get_filter_expand_flag(filter) { continue; }
        rows.push(FilterUiRow::ColumnField { index });
        match value_type {
            None => rows.push(FilterUiRow::ErrorIcon { index }),
            Some(t) => {
                if t != ValueType::Bool {
                    rows.push(FilterUiRow::OperationField { index });
                }
                if let Some(prop) = value_property_name(t) {
                    rows.push(FilterUiRow::ValueField { index, property: prop });
                }
                if shows_threshold(filter, t) {
                    rows.push(FilterUiRow::ThresholdField { index });
                }
            }
        }
    }
    rows
}

pub fn get_filter_expand_flag(filter: &RowFilter) -> bool {
    filter.flag & ROW_FILTER_UI_EXPAND != 0
}
pub fn set_filter_expand_flag(filter: &mut RowFilter, expand: bool) {
    if expand {
        filter.flag |= ROW_FILTER_UI_EXPAND;
    } else {
        filter.flag &= !ROW_FILTER_UI_EXPAND;
    }
}

/// Panel drag-reorder: move filter from old to new index.
pub fn filter_reorder(filters: &mut Vec<RowFilter>, old_index: usize, new_index: usize) {
    if old_index >= filters.len() || new_index >= filters.len() { return; }
    let f = filters.remove(old_index);
    filters.insert(new_index, f);
}

/// Panel registration table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTypeDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub flag_no_header: bool,
    pub flag_instanced: bool,
    pub flag_header_expand: bool,
    pub draw: &'static str,
    pub draw_header: &'static str,
}
pub const PANEL_TYPES: &[PanelTypeDef] = &[
    PanelTypeDef {
        idname: "SPREADSHEET_PT_row_filters", label: "Filters",
        category: "Filters", flag_no_header: true, flag_instanced: false,
        flag_header_expand: false, draw: "spreadsheet_row_filters_layout",
        draw_header: "",
    },
    PanelTypeDef {
        idname: "SPREADSHEET_PT_filter", label: "", category: "Filters",
        flag_no_header: false, flag_instanced: true, flag_header_expand: true,
        draw: "spreadsheet_filter_panel_draw",
        draw_header: "spreadsheet_filter_panel_draw_header",
    },
];
pub fn register_row_filter_panels(paneltypes: &mut Vec<PanelTypeDef>) {
    paneltypes.extend_from_slice(PANEL_TYPES);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_and_value_strings() {
        let mut f = RowFilter {
            column_name: "position".into(),
            flag: ROW_FILTER_ENABLED | ROW_FILTER_UI_EXPAND,
            value_float: 1.5, ..Default::default()
        };
        assert_eq!(filter_header_text(&f, Some(ValueType::Float)), "position = 1.500");
        f.column_name.clear();
        assert_eq!(filter_header_text(&f, None), "Filter");
        assert_eq!(value_string(&f, ValueType::Bool), "False");
        assert_eq!(value_string(&f, ValueType::Instances), "Unsupported column type");
    }
    #[test]
    fn layout_rows() {
        let f = RowFilter {
            column_name: "v".into(),
            flag: ROW_FILTER_ENABLED | ROW_FILTER_UI_EXPAND,
            ..Default::default()
        };
        let rows = spreadsheet_row_filters_layout(
            FILTER_ENABLE, &[f], &[("v".into(), ValueType::Float)]);
        assert!(rows.iter().any(|r| matches!(r, FilterUiRow::ThresholdField { .. })));
        assert!(rows.iter().any(|r| matches!(r,
            FilterUiRow::ValueField { property: "value_float", .. })));
    }
    #[test]
    fn expand_and_reorder() {
        let mut filters = vec![
            RowFilter { column_name: "a".into(), ..Default::default() },
            RowFilter { column_name: "b".into(), ..Default::default() },
        ];
        set_filter_expand_flag(&mut filters[0], true);
        assert!(get_filter_expand_flag(&filters[0]));
        filter_reorder(&mut filters, 0, 1);
        assert_eq!(filters[0].column_name, "b");
        let mut panels = Vec::new();
        register_row_filter_panels(&mut panels);
        assert_eq!(panels[1].idname, "SPREADSHEET_PT_filter");
    }
}
