//! Panel registration for the preferences space: currently the single
//! asset-libraries panel in the main region.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/userpref_panels.cc";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

// DNA values: SPACE_USERPREF, RGN_TYPE_WINDOW.
pub const SPACE_USERPREF: i32 = 19;
pub const RGN_TYPE_WINDOW: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelType {
    pub idname: &'static str,
    pub label: &'static str,
    pub translation_context: &'static str,
    pub context: &'static str,
    pub space_type: i32,
    pub region_type: i32,
    /// Name of the draw callback.
    pub draw: &'static str,
}

/// The asset-libraries panel. The idname keeps its historical
/// `file_paths` segment for compatibility, although the panel no
/// longer lives in the file-paths section.
pub const ASSET_LIBRARIES_PANEL: PanelType = PanelType {
    idname: "USERPREF_PT_file_paths_asset_libraries",
    label: "Asset Libraries",
    translation_context: "*",
    context: "assets",
    space_type: SPACE_USERPREF,
    region_type: RGN_TYPE_WINDOW,
    draw: "userpref_asset_libraries_panel_draw",
};

/// Append the panel type to a region type's panel list.
pub fn userpref_panels_register(paneltypes: &mut Vec<PanelType>) {
    paneltypes.push(ASSET_LIBRARIES_PANEL);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registers_one_panel() {
        let mut panels = Vec::new();
        userpref_panels_register(&mut panels);
        assert_eq!(panels.len(), 1);
        assert_eq!(panels[0].context, "assets");
        assert_eq!(panels[0].space_type, SPACE_USERPREF);
    }
}
