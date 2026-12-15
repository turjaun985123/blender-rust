//! Data-set region panel registration.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_panels.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// Panel type definition (stand-in for PanelType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTypeDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub translation_context: &'static str,
    pub flag_no_header: bool,
    pub flag_instanced: bool,
    pub flag_header_expand: bool,
    pub draw: &'static str,
    pub draw_header: &'static str,
}
pub const PANEL_TYPE_NO_HEADER: u32 = 1 << 0;

/// The single panel this file registers.
pub const DATA_SET_PANEL: PanelTypeDef = PanelTypeDef {
    idname: "SPREADSHEET_PT_data_set",
    label: "Data Set",
    category: "",
    translation_context: "bpyrna",
    flag_no_header: true,
    flag_instanced: false,
    flag_header_expand: false,
    draw: "spreadsheet_data_set_panel_draw",
    draw_header: "",
};

/// Register the panel into a region type's panel list.
pub fn spreadsheet_data_set_region_panels_register(
    paneltypes: &mut Vec<PanelTypeDef>,
) {
    paneltypes.push(DATA_SET_PANEL);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registers_one_no_header_panel() {
        let mut panels = Vec::new();
        spreadsheet_data_set_region_panels_register(&mut panels);
        assert_eq!(panels.len(), 1);
        assert_eq!(panels[0].idname, "SPREADSHEET_PT_data_set");
        assert_eq!(panels[0].label, "Data Set");
        assert!(panels[0].flag_no_header);
    }
}
