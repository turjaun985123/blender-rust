//! Data-set panel draw declaration.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_dataset_draw.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Panel type registration data for the data-set panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTypeDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub flag_no_header: bool,
}
pub const DATA_SET_PANEL: PanelTypeDef = PanelTypeDef {
    idname: "SPREADSHEET_PT_data_set",
    label: "Data Set",
    category: "",
    flag_no_header: true,
};

/// What the data-set panel draw needs from context (stand-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataSetPanelContext {
    pub has_active_context: bool,
    pub context_label: String,
    pub pinned: bool,
}

/// Header line shown above the tree ("No Active Context" when empty).
pub fn data_set_panel_header(ctx: &DataSetPanelContext) -> String {
    if ctx.has_active_context {
        format!("Context: {}", ctx.context_label)
    } else {
        "No Active Context".to_string()
    }
}

/// Pin toggle operator id used by the panel header.
pub const TOGGLE_PIN_OPERATOR: &str = "spreadsheet.toggle_pin";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_def() {
        assert_eq!(DATA_SET_PANEL.idname, "SPREADSHEET_PT_data_set");
        assert!(DATA_SET_PANEL.flag_no_header);
        assert_eq!(data_set_panel_header(&DataSetPanelContext::default()),
                   "No Active Context");
    }
}
