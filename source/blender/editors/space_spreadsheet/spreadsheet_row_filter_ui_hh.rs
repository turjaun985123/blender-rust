//! Row filter panel registration declaration.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_row_filter_ui.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Panel definitions registered by this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTypeDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub flag_no_header: bool,
    pub flag_instanced: bool,
    pub flag_header_expand: bool,
}
pub const ROW_FILTERS_PANEL: PanelTypeDef = PanelTypeDef {
    idname: "SPREADSHEET_PT_row_filters", label: "Filters", category: "Filters",
    flag_no_header: true, flag_instanced: false, flag_header_expand: false,
};
pub const FILTER_PANEL: PanelTypeDef = PanelTypeDef {
    idname: "SPREADSHEET_PT_filter", label: "", category: "Filters",
    flag_no_header: false, flag_instanced: true, flag_header_expand: true,
};
pub fn register_row_filter_panels(paneltypes: &mut Vec<PanelTypeDef>) {
    paneltypes.push(ROW_FILTERS_PANEL);
    paneltypes.push(FILTER_PANEL);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_panels() {
        let mut p = Vec::new();
        register_row_filter_panels(&mut p);
        assert_eq!(p.len(), 2);
        assert!(p[1].flag_instanced && p[1].flag_header_expand);
    }
}
