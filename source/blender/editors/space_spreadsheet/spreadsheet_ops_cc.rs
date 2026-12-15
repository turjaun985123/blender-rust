//! Spreadsheet operators: row filters, data source switch, resize/fit/reorder columns.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_ops.cc";
pub const ORIGINAL_LINES: u32 = 485;
pub const STATUS: &str = "written-partial: wmOperator/modal event handling and context access replaced by pure state transitions; operator table verified against original";

/// Operator property definition (RNA stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorProperty {
    pub identifier: &'static str,
    pub label: &'static str,
    pub min: i32,
    pub max: i32,
}
/// Operator type definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorTypeDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flag_register: bool,
    pub flag_undo: bool,
    pub flag_internal: bool,
    pub flag_blocking: bool,
    pub properties: &'static [OperatorProperty],
}
const INDEX_PROP: &[OperatorProperty] = &[OperatorProperty {
    identifier: "index", label: "Index", min: 0, max: i32::MAX,
}];
const COMPONENT_PROPS: &[OperatorProperty] = &[
    OperatorProperty { identifier: "component_type", label: "Component Type",
                       min: 0, max: i16::MAX as i32 },
    OperatorProperty { identifier: "attribute_domain_type",
                       label: "Attribute Domain Type", min: 0, max: i16::MAX as i32 },
];
const NO_PROPS: &[OperatorProperty] = &[];

/// All spreadsheet operators, in registration order.
pub const OPERATOR_TYPES: &[OperatorTypeDef] = &[
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_add_row_filter_rule", name: "Add Row Filter",
        description: "Add a filter to remove rows from the displayed data",
        poll: "ED_operator_spreadsheet_active",
        flag_register: true, flag_undo: true, flag_internal: false,
        flag_blocking: false, properties: NO_PROPS,
    },
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_remove_row_filter_rule", name: "Remove Row Filter",
        description: "Remove a row filter from the rules",
        poll: "ED_operator_spreadsheet_active",
        flag_register: true, flag_undo: true, flag_internal: false,
        flag_blocking: false, properties: INDEX_PROP,
    },
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_change_spreadsheet_data_source",
        name: "Change Visible Data Source",
        description: "Change visible data source in the spreadsheet",
        poll: "ED_operator_spreadsheet_active",
        flag_register: false, flag_undo: false, flag_internal: true,
        flag_blocking: false, properties: COMPONENT_PROPS,
    },
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_resize_column", name: "Resize Column",
        description: "Resize a spreadsheet column",
        poll: "ED_operator_spreadsheet_active",
        flag_register: false, flag_undo: false, flag_internal: true,
        flag_blocking: false, properties: NO_PROPS,
    },
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_fit_column", name: "Fit Column",
        description: "Resize a spreadsheet column to the width of the data",
        poll: "ED_operator_spreadsheet_active",
        flag_register: false, flag_undo: false, flag_internal: true,
        flag_blocking: false, properties: NO_PROPS,
    },
    OperatorTypeDef {
        idname: "SPREADSHEET_OT_reorder_columns", name: "Reorder Columns",
        description: "Change the order of columns",
        poll: "ED_operator_spreadsheet_active",
        flag_register: false, flag_undo: false, flag_internal: true,
        flag_blocking: false, properties: NO_PROPS,
    },
];
pub fn spreadsheet_operatortypes() -> &'static [OperatorTypeDef] { OPERATOR_TYPES }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal, PassThrough }

/// Column state manipulated by the column operators.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColumnState {
    pub name: String,
    /// Width in SPREADSHEET_WIDTH_UNIT units.
    pub width: f32,
    pub unavailable: bool,
    pub left_x: i32,
    pub right_x: i32,
}
/// Table state: columns plus the manually-edited flag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableState {
    pub columns: Vec<ColumnState>,
    pub manually_edited: bool,
}

/// Add-row-filter exec: appends a default (enabled, expanded) filter.
pub fn row_filter_add_exec(filters: &mut Vec<String>) -> OperatorStatus {
    filters.push(String::new());
    OperatorStatus::Finished
}
/// Remove-row-filter exec: removes by index when in range.
pub fn row_filter_remove_exec(filters: &mut Vec<String>, index: i32) -> OperatorStatus {
    if index >= 0 && (index as usize) < filters.len() {
        filters.remove(index as usize);
        OperatorStatus::Finished
    } else {
        OperatorStatus::Cancelled
    }
}

/// Change-data-source invoke: sets component/domain on the geometry id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryIdState {
    pub component_type: u8,
    pub attribute_domain: u8,
}
pub fn select_component_domain_invoke(
    id: &mut GeometryIdState, component_type: i32, domain: i32,
) -> OperatorStatus {
    id.component_type = component_type as u8;
    id.attribute_domain = domain as u8;
    OperatorStatus::Finished
}

/// Resize-column modal state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResizeColumnData {
    pub column_index: usize,
    pub initial_cursor_x: i32,
    pub initial_width_px: i32,
}
/// Modal step: Esc/right-click cancels and restores the initial width;
/// mouse move sets width clamped to at least one width unit; left-click
/// confirms and marks the table manually edited.
pub fn resize_column_modal(
    table: &mut TableState, data: &ResizeColumnData,
    event: ResizeEvent, width_unit_px: f32,
) -> OperatorStatus {
    match event {
        ResizeEvent::Cancel => {
            if let Some(col) = table.columns.get_mut(data.column_index) {
                col.width = data.initial_width_px as f32 / width_unit_px;
            }
            OperatorStatus::Cancelled
        }
        ResizeEvent::Confirm => {
            table.manually_edited = true;
            OperatorStatus::Finished
        }
        ResizeEvent::MouseMove { cursor_x } => {
            let delta = cursor_x - data.initial_cursor_x;
            let new_px = (data.initial_width_px + delta) as f32;
            let clamped = new_px.max(width_unit_px);
            if let Some(col) = table.columns.get_mut(data.column_index) {
                col.width = clamped / width_unit_px;
            }
            OperatorStatus::RunningModal
        }
        ResizeEvent::Other => OperatorStatus::PassThrough,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEvent { Cancel, Confirm, MouseMove { cursor_x: i32 }, Other }

/// Fit-column invoke: set width from the fitted pixel width.
pub fn fit_column_invoke(
    table: &mut TableState, column_index: usize, fitted_px: i32, width_unit_px: f32,
) -> OperatorStatus {
    match table.columns.get_mut(column_index) {
        Some(col) => {
            col.width = (fitted_px as f32 / width_unit_px).max(1.0);
            table.manually_edited = true;
            OperatorStatus::Finished
        }
        None => OperatorStatus::Cancelled,
    }
}

pub fn find_first_available_column_index(columns: &[ColumnState]) -> Option<usize> {
    columns.iter().position(|c| !c.unavailable)
}
pub fn find_last_available_column_index(columns: &[ColumnState]) -> Option<usize> {
    columns.iter().rposition(|c| !c.unavailable)
}

/// Reorder modal state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReorderColumnData {
    pub old_index: usize,
    pub new_index: usize,
    pub initial_cursor_x: i32,
    pub current_offset_x_px: i32,
}
/// Compute the target index from cursor x: the available column whose
/// span contains the cursor, clamped to first/last available.
pub fn reorder_target_index(columns: &[ColumnState], cursor_x: i32) -> Option<usize> {
    let first = find_first_available_column_index(columns)?;
    let last = find_last_available_column_index(columns)?;
    if cursor_x < columns[first].left_x { return Some(first); }
    if cursor_x >= columns[last].right_x { return Some(last); }
    columns.iter().position(|c| {
        !c.unavailable && cursor_x >= c.left_x && cursor_x < c.right_x
    }).or(Some(last))
}
/// Confirm reorder: move the column, mark table manually edited.
pub fn reorder_columns_confirm(
    table: &mut TableState, data: &ReorderColumnData,
) -> OperatorStatus {
    if data.old_index >= table.columns.len() || data.new_index >= table.columns.len() {
        return OperatorStatus::Cancelled;
    }
    if data.old_index != data.new_index {
        let col = table.columns.remove(data.old_index);
        table.columns.insert(data.new_index, col);
        table.manually_edited = true;
    }
    OperatorStatus::Finished
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table() -> TableState {
        TableState {
            columns: vec![
                ColumnState { name: "a".into(), width: 4.0, left_x: 50, right_x: 130,
                              unavailable: false },
                ColumnState { name: "b".into(), width: 4.0, left_x: 130, right_x: 210,
                              unavailable: false },
            ],
            manually_edited: false,
        }
    }
    #[test]
    fn operator_table() {
        assert_eq!(OPERATOR_TYPES.len(), 6);
        assert_eq!(OPERATOR_TYPES[0].idname, "SPREADSHEET_OT_add_row_filter_rule");
        assert!(OPERATOR_TYPES[0].flag_undo);
        assert_eq!(OPERATOR_TYPES[1].properties[0].identifier, "index");
        assert_eq!(OPERATOR_TYPES[2].properties.len(), 2);
        assert!(OPERATOR_TYPES[5].flag_internal);
    }
    #[test]
    fn resize_cancel_restores_and_confirm_marks() {
        let mut t = table();
        let data = ResizeColumnData { column_index: 0, initial_cursor_x: 130,
                                      initial_width_px: 80 };
        assert_eq!(resize_column_modal(&mut t, &data,
            ResizeEvent::MouseMove { cursor_x: 170 }, 20.0),
            OperatorStatus::RunningModal);
        assert_eq!(t.columns[0].width, 6.0);
        resize_column_modal(&mut t, &data, ResizeEvent::Cancel, 20.0);
        assert_eq!(t.columns[0].width, 4.0);
        resize_column_modal(&mut t, &data, ResizeEvent::Confirm, 20.0);
        assert!(t.manually_edited);
    }
    #[test]
    fn reorder_moves_column() {
        let mut t = table();
        let data = ReorderColumnData { old_index: 0, new_index: 1,
                                       initial_cursor_x: 0, current_offset_x_px: 0 };
        reorder_columns_confirm(&mut t, &data);
        assert_eq!(t.columns[0].name, "b");
        assert_eq!(reorder_target_index(&t.columns, 500), Some(1));
    }
    #[test]
    fn filter_add_remove() {
        let mut f = Vec::new();
        row_filter_add_exec(&mut f);
        assert_eq!(f.len(), 1);
        assert_eq!(row_filter_remove_exec(&mut f, 5), OperatorStatus::Cancelled);
        assert_eq!(row_filter_remove_exec(&mut f, 0), OperatorStatus::Finished);
    }
}
